import AVFoundation
import Foundation

/// Native `AVAudioEngine` studio DSP playback pipeline:
/// `AVAudioPlayerNode -> AVAudioUnitTimePitch -> AVAudioUnitEQ(10 bands) -> AVAudioUnitReverb -> AVAudioUnitDelay -> mainMixerNode`.
///
/// Supports both:
/// - **Offline local files** via `AVAudioFile` (`load(fileURL:...)`), and
/// - **Live HLS online streams** via the Rust gapless AAC PCM decoder (`loadStream(hlsURL:...)`),
///   so Equalizer, Acoustic Spaces (Studio, Hall, Cathedral, Arena, Karaoke), Echo, and Pitch
///   take effect immediately on 100% of tracks without waiting to download the entire file.
@MainActor
final class ProAudioController {
    private enum Source {
        case none
        case file(AVAudioFile)
        case stream(handle: UInt64, format: AVAudioFormat)
    }

    private let engine = AVAudioEngine()
    private let playerNode = AVAudioPlayerNode()
    private let timePitch = AVAudioUnitTimePitch()
    private let eqNode = AVAudioUnitEQ(numberOfBands: 10)
    private let reverbNode = AVAudioUnitReverb()
    private let delayNode = AVAudioUnitDelay()

    private let streamQueue = DispatchQueue(label: "com.cobham.music.proaudio.stream", qos: .userInitiated)
    private let targetBufferedChunks = 4
    private let framesPerChunk: Int = 16_384

    private var source: Source = .none
    private var currentFormat: AVAudioFormat?
    private var sampleRate: Double = 44_100
    private var totalFrames: AVAudioFramePosition = 0
    private var baseSeekFrame: AVAudioFramePosition = 0
    private var generation: UInt64 = 0
    private var playingState = false

    private var activeReverbPreset: AVAudioUnitReverbPreset?
    private var inFlightBuffers = 0
    private var pendingReads = 0
    private var streamEof = false

    private(set) var durationSecs: Double = 0
    var onEnded: (() -> Void)?

    var isStreaming: Bool {
        if case .stream = source { return true }
        return false
    }

    var hasActiveSource: Bool {
        if case .none = source { return false }
        return true
    }

    init() {
        engine.attach(playerNode)
        engine.attach(timePitch)
        engine.attach(eqNode)
        engine.attach(reverbNode)
        engine.attach(delayNode)
        configureEqBands()
        reverbNode.wetDryMix = 0
        reverbNode.bypass = true
        delayNode.wetDryMix = 0
        delayNode.bypass = true
    }

    private func configureEqBands() {
        let freqs = EqConfig.fallbackFreqs
        for idx in 0..<min(eqNode.bands.count, freqs.count) {
            let band = eqNode.bands[idx]
            band.frequency = freqs[idx]
            band.gain = 0
            band.bypass = false
            if idx == 0 {
                band.filterType = .lowShelf
            } else if idx == freqs.count - 1 {
                band.filterType = .highShelf
            } else {
                band.filterType = .parametric
                band.bandwidth = 1.0
            }
        }
        eqNode.globalGain = 0
        eqNode.bypass = true
    }

    private func connectNodes(for format: AVAudioFormat) {
        if currentFormat == format { return }
        engine.disconnectNodeOutput(playerNode)
        engine.disconnectNodeOutput(timePitch)
        engine.disconnectNodeOutput(eqNode)
        engine.disconnectNodeOutput(reverbNode)
        engine.disconnectNodeOutput(delayNode)
        engine.connect(playerNode, to: timePitch, format: format)
        engine.connect(timePitch, to: eqNode, format: format)
        engine.connect(eqNode, to: reverbNode, format: format)
        engine.connect(reverbNode, to: delayNode, format: format)
        engine.connect(delayNode, to: engine.mainMixerNode, format: format)
        currentFormat = format
    }

    // MARK: - Offline File Loading

    func load(
        fileURL: URL,
        startAt: Double = 0,
        autoPlay: Bool = true,
        rate: Float,
        pitchSemitones: Int,
        eq: EqConfig,
        space: AcousticSpaceConfig,
        volume: Float
    ) throws -> Double {
        stop()
        let file = try AVAudioFile(forReading: fileURL)
        source = .file(file)
        let format = file.processingFormat
        sampleRate = max(1, format.sampleRate)
        totalFrames = file.length
        durationSecs = Double(totalFrames) / sampleRate

        connectNodes(for: format)
        applyDSP(rate: rate, pitchSemitones: pitchSemitones, eq: eq, space: space, volume: volume)

        if !engine.isRunning {
            engine.prepare()
            try engine.start()
        }
        seek(to: startAt, autoPlay: autoPlay)
        return durationSecs
    }

    // MARK: - Live HLS Streaming Loading

    /// Pre-opens the Rust HLS AAC decoder and decodes the first PCM buffer off the main thread
    /// so `AudioPlayerManager` can stop `AVPlayer` only once real PCM audio is ready to emit.
    struct PreparedStream: @unchecked Sendable {
        let handle: UInt64
        let format: AVAudioFormat
        let durationSecs: Double
        let actualStartSecs: Double
        let firstBuffer: AVAudioPCMBuffer
    }

    nonisolated static func prepareStream(
        hlsURL: String,
        userAgent: String,
        startAt: Double
    ) async throws -> PreparedStream {
        let info = try await CoreBridge.openAudioStream(hlsURL: hlsURL, userAgent: userAgent, startSecs: startAt)
        do {
            try Task.checkCancellation()
            guard let format = AVAudioFormat(
                standardFormatWithSampleRate: Double(info.sampleRate),
                channels: AVAudioChannelCount(info.channels)
            ) else {
                CoreBridge.closeAudioStream(handle: info.handle)
                throw NSError(domain: "ProAudio", code: -1, userInfo: [NSLocalizedDescriptionKey: "Unsupported audio format"])
            }
            let firstBuffer = try await decodeChunkAsync(handle: info.handle, format: format, framesPerChunk: 16_384)
            guard let firstBuffer else {
                CoreBridge.closeAudioStream(handle: info.handle)
                throw NSError(domain: "ProAudio", code: -2, userInfo: [NSLocalizedDescriptionKey: "Empty HLS audio stream"])
            }
            try Task.checkCancellation()
            return PreparedStream(
                handle: info.handle,
                format: format,
                durationSecs: info.durationSecs,
                actualStartSecs: info.actualStartSecs,
                firstBuffer: firstBuffer
            )
        } catch {
            CoreBridge.closeAudioStream(handle: info.handle)
            throw error
        }
    }

    func attachPreparedStream(
        _ prepared: PreparedStream,
        autoPlay: Bool,
        rate: Float,
        pitchSemitones: Int,
        eq: EqConfig,
        space: AcousticSpaceConfig,
        volume: Float
    ) throws -> Double {
        stop()
        source = .stream(handle: prepared.handle, format: prepared.format)
        sampleRate = max(1, prepared.format.sampleRate)
        durationSecs = prepared.durationSecs
        totalFrames = AVAudioFramePosition(max(0, durationSecs * sampleRate))
        baseSeekFrame = AVAudioFramePosition(max(0, prepared.actualStartSecs * sampleRate))
        streamEof = false
        inFlightBuffers = 0
        pendingReads = 0

        connectNodes(for: prepared.format)
        applyDSP(rate: rate, pitchSemitones: pitchSemitones, eq: eq, space: space, volume: volume)

        if !engine.isRunning {
            engine.prepare()
            try engine.start()
        }

        generation &+= 1
        let expectedGen = generation
        scheduleStreamBuffer(prepared.firstBuffer, expectedGen: expectedGen)
        pumpStreamBuffers(expectedGen: expectedGen)

        if autoPlay {
            play()
        } else {
            playingState = false
        }
        return durationSecs
    }

    // MARK: - Live DSP Parameter Updates (Zero Restart)

    func applyDSP(
        rate: Float,
        pitchSemitones: Int,
        eq: EqConfig,
        space: AcousticSpaceConfig,
        volume: Float
    ) {
        let clampedRate = min(max(rate, 0.5), 2.0)
        let clampedSemi = min(max(pitchSemitones, -12), 12)
        timePitch.rate = clampedRate
        timePitch.pitch = Float(clampedSemi * 100)

        // 10-band EQ + anti-clipping headroom attenuation
        eqNode.bypass = !eq.enabled
        let normalized = EqConfig.normalizedBands(eq.bands)
        var maxPositive: Float = 0
        for idx in 0..<min(eqNode.bands.count, normalized.count) {
            let g = min(max(normalized[idx], -12), 12)
            eqNode.bands[idx].gain = g
            if g > maxPositive { maxPositive = g }
        }
        eqNode.globalGain = (eq.enabled && eq.preventClipping) ? -min(maxPositive * 0.82, 12.0) : 0

        // Acoustic Space Reverb (`AVAudioUnitReverb`)
        let reverbMix = min(max(space.reverbMix, 0), 100)
        if let factoryPreset = appleReverbPreset(for: space.spaceId), reverbMix >= 0.5 {
            if activeReverbPreset != factoryPreset {
                reverbNode.loadFactoryPreset(factoryPreset)
                activeReverbPreset = factoryPreset
            }
            reverbNode.wetDryMix = reverbMix
            reverbNode.bypass = false
        } else {
            reverbNode.wetDryMix = 0
            reverbNode.bypass = true
        }

        // Vocal / Live Stage Echo (`AVAudioUnitDelay`)
        let echoMix = min(max(space.echoMix, 0), 100)
        if echoMix >= 0.5 {
            delayNode.delayTime = TimeInterval(min(max(space.echoDelaySecs, 0.04), 0.5))
            delayNode.feedback = min(max(space.echoFeedback, 0), 60)
            delayNode.lowPassCutoff = 6_500
            delayNode.wetDryMix = echoMix
            delayNode.bypass = false
        } else {
            delayNode.wetDryMix = 0
            delayNode.bypass = true
        }

        engine.mainMixerNode.outputVolume = min(max(volume, 0.05), 1.0)
    }

    private func appleReverbPreset(for spaceId: String) -> AVAudioUnitReverbPreset? {
        switch spaceId {
        case "studio": return .smallRoom
        case "room": return .mediumRoom
        case "lounge": return .mediumChamber
        case "plate": return .plate
        case "hall": return .mediumHall
        case "grand_hall": return .largeHall2
        case "cathedral": return .cathedral
        case "arena": return .largeRoom2
        case "karaoke": return .mediumHall2
        default: return nil
        }
    }

    // MARK: - Transport & Seeking

    func seek(to seconds: Double, autoPlay: Bool) {
        switch source {
        case .none:
            return
        case .file(let file):
            guard totalFrames > 0 else { return }
            let clampedSecs = min(max(0, seconds), max(0, durationSecs - 0.05))
            let startFrame = AVAudioFramePosition(clampedSecs * sampleRate)
            let remaining = AVAudioFrameCount(max(0, totalFrames - startFrame))
            generation &+= 1
            let expectedGen = generation
            playerNode.stop()
            baseSeekFrame = startFrame

            guard remaining > 0 else {
                playingState = false
                return
            }

            playerNode.scheduleSegment(
                file,
                startingFrame: startFrame,
                frameCount: remaining,
                at: nil,
                completionCallbackType: .dataPlayedBack
            ) { [weak self] _ in
                Task { @MainActor [weak self] in
                    guard let self, self.generation == expectedGen, self.playingState else { return }
                    self.playingState = false
                    self.onEnded?()
                }
            }

            if autoPlay {
                play()
            } else {
                playingState = false
            }

        case .stream(let handle, let format):
            let clampedSecs = min(max(0, seconds), max(0, durationSecs - 0.05))
            generation &+= 1
            let expectedGen = generation
            playerNode.stop()
            inFlightBuffers = 0
            pendingReads = 0
            streamEof = false
            baseSeekFrame = AVAudioFramePosition(clampedSecs * sampleRate)
            playingState = autoPlay

            let chunkFrames = framesPerChunk
            streamQueue.async { [weak self] in
                let landed = CoreBridge.seekAudioStream(handle: handle, targetSecs: clampedSecs)
                let firstBuffer: AVAudioPCMBuffer? = (landed >= 0)
                    ? Self.decodeChunkSync(handle: handle, format: format, framesPerChunk: chunkFrames)
                    : nil
                Task { @MainActor [weak self] in
                    guard let self, self.generation == expectedGen else { return }
                    guard landed >= 0 else { return }
                    self.baseSeekFrame = AVAudioFramePosition(max(0, landed * self.sampleRate))
                    if let firstBuffer {
                        self.scheduleStreamBuffer(firstBuffer, expectedGen: expectedGen)
                        self.pumpStreamBuffers(expectedGen: expectedGen)
                        if autoPlay {
                            self.play()
                        }
                    } else {
                        self.streamEof = true
                        if autoPlay {
                            self.playingState = false
                            self.onEnded?()
                        }
                    }
                }
            }
        }
    }

    func play() {
        guard hasActiveSource else { return }
        if !engine.isRunning {
            engine.prepare()
            try? engine.start()
        }
        playerNode.play()
        playingState = true
    }

    func pause() {
        playerNode.pause()
        playingState = false
    }

    func stop() {
        generation &+= 1
        if case .stream(let handle, _) = source {
            CoreBridge.closeAudioStream(handle: handle)
        }
        source = .none
        streamEof = false
        inFlightBuffers = 0
        pendingReads = 0
        playerNode.stop()
        playerNode.reset()
        reverbNode.reset()
        delayNode.reset()
        activeReverbPreset = nil
        if engine.isRunning {
            engine.stop()
        }
        playingState = false
        baseSeekFrame = 0
        durationSecs = 0
    }

    func currentPosition() -> Double {
        let baseSecs = Double(baseSeekFrame) / sampleRate
        guard let nodeTime = playerNode.lastRenderTime,
              let playerTime = playerNode.playerTime(forNodeTime: nodeTime) else {
            return baseSecs
        }
        let elapsed = Double(playerTime.sampleTime) / sampleRate
        return min(max(durationSecs, baseSecs), max(0, baseSecs + elapsed))
    }

    // MARK: - Streaming Buffer Pump

    private func scheduleStreamBuffer(_ buffer: AVAudioPCMBuffer, expectedGen: UInt64) {
        inFlightBuffers += 1
        playerNode.scheduleBuffer(buffer, completionCallbackType: .dataPlayedBack) { [weak self] _ in
            Task { @MainActor [weak self] in
                guard let self, self.generation == expectedGen else { return }
                self.inFlightBuffers = max(0, self.inFlightBuffers - 1)
                if self.streamEof && self.inFlightBuffers == 0 && self.pendingReads == 0 {
                    if self.playingState {
                        self.playingState = false
                        self.onEnded?()
                    }
                } else {
                    self.pumpStreamBuffers(expectedGen: expectedGen)
                }
            }
        }
    }

    private func pumpStreamBuffers(expectedGen: UInt64) {
        guard case .stream(let handle, let format) = source,
              !streamEof,
              generation == expectedGen else { return }

        while (inFlightBuffers + pendingReads) < targetBufferedChunks {
            pendingReads += 1
            let chunkFrames = framesPerChunk
            streamQueue.async { [weak self] in
                let buffer = Self.decodeChunkSync(handle: handle, format: format, framesPerChunk: chunkFrames)
                Task { @MainActor [weak self] in
                    guard let self, self.generation == expectedGen else { return }
                    self.pendingReads = max(0, self.pendingReads - 1)
                    if let buffer {
                        self.scheduleStreamBuffer(buffer, expectedGen: expectedGen)
                    } else {
                        self.streamEof = true
                        if self.inFlightBuffers == 0 && self.pendingReads == 0 && self.playingState {
                            self.playingState = false
                            self.onEnded?()
                        }
                    }
                }
            }
        }
    }

    private nonisolated static func decodeChunkAsync(
        handle: UInt64,
        format: AVAudioFormat,
        framesPerChunk: Int
    ) async throws -> AVAudioPCMBuffer? {
        try await Task.detached(priority: .userInitiated) {
            try Task.checkCancellation()
            return decodeChunkSync(handle: handle, format: format, framesPerChunk: framesPerChunk)
        }.value
    }

    private nonisolated static func decodeChunkSync(
        handle: UInt64,
        format: AVAudioFormat,
        framesPerChunk: Int
    ) -> AVAudioPCMBuffer? {
        let channels = Int(format.channelCount)
        guard channels > 0, framesPerChunk > 0 else { return nil }
        var interleaved = [Float](repeating: 0, count: framesPerChunk * channels)
        let frames = Int(CoreBridge.readAudioStream(handle: handle, buffer: &interleaved))
        guard frames > 0,
              let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frames)),
              let channelData = buffer.floatChannelData else {
            return nil
        }
        buffer.frameLength = AVAudioFrameCount(frames)
        if channels == 1 {
            interleaved.withUnsafeBufferPointer { src in
                guard let base = src.baseAddress else { return }
                channelData[0].update(from: base, count: frames)
            }
        } else {
            for ch in 0..<channels {
                let dst = channelData[ch]
                for f in 0..<frames {
                    dst[f] = interleaved[f * channels + ch]
                }
            }
        }
        return buffer
    }
}
