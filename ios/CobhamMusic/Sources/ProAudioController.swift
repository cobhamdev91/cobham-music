import AVFoundation
import Foundation

/// Native `AVAudioEngine` DSP playback pipeline:
/// `AVAudioPlayerNode -> AVAudioUnitTimePitch -> AVAudioUnitEQ(6 bands) -> mainMixerNode`.
///
/// Used for offline tracks and locally cached streams whenever Equalizer or semitone
/// transposition is active, providing glitch-free live parameter adjustments.
@MainActor
final class ProAudioController {
    private let engine = AVAudioEngine()
    private let playerNode = AVAudioPlayerNode()
    private let timePitch = AVAudioUnitTimePitch()
    private let eqNode = AVAudioUnitEQ(numberOfBands: 6)

    private var currentFile: AVAudioFile?
    private var currentFormat: AVAudioFormat?
    private var sampleRate: Double = 44_100
    private var totalFrames: AVAudioFramePosition = 0
    private var baseSeekFrame: AVAudioFramePosition = 0
    private var generation: UInt64 = 0
    private var playingState = false

    private(set) var durationSecs: Double = 0
    var onEnded: (() -> Void)?

    init() {
        engine.attach(playerNode)
        engine.attach(timePitch)
        engine.attach(eqNode)
        configureEqBands()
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
        eqNode.bypass = true
    }

    private func connectNodes(for format: AVAudioFormat) {
        if currentFormat == format { return }
        engine.disconnectNodeOutput(playerNode)
        engine.disconnectNodeOutput(timePitch)
        engine.disconnectNodeOutput(eqNode)
        engine.connect(playerNode, to: timePitch, format: format)
        engine.connect(timePitch, to: eqNode, format: format)
        engine.connect(eqNode, to: engine.mainMixerNode, format: format)
        currentFormat = format
    }

    func load(
        fileURL: URL,
        startAt: Double = 0,
        autoPlay: Bool = true,
        rate: Float,
        pitchSemitones: Int,
        eq: EqConfig,
        volume: Float
    ) throws -> Double {
        stop()
        let file = try AVAudioFile(forReading: fileURL)
        currentFile = file
        let format = file.processingFormat
        sampleRate = max(1, format.sampleRate)
        totalFrames = file.length
        durationSecs = Double(totalFrames) / sampleRate

        connectNodes(for: format)
        applyDSP(rate: rate, pitchSemitones: pitchSemitones, eq: eq, volume: volume)

        if !engine.isRunning {
            engine.prepare()
            try engine.start()
        }
        seek(to: startAt, autoPlay: autoPlay)
        return durationSecs
    }

    func applyDSP(rate: Float, pitchSemitones: Int, eq: EqConfig, volume: Float) {
        let clampedRate = min(max(rate, 0.5), 2.0)
        let clampedSemi = min(max(pitchSemitones, -12), 12)
        timePitch.rate = clampedRate
        timePitch.pitch = Float(clampedSemi * 100)
        eqNode.bypass = !eq.enabled
        for idx in 0..<min(eqNode.bands.count, eq.bands.count) {
            eqNode.bands[idx].gain = min(max(eq.bands[idx], -12), 12)
        }
        engine.mainMixerNode.outputVolume = min(max(volume, 0.05), 1.0)
    }

    func seek(to seconds: Double, autoPlay: Bool) {
        guard let file = currentFile, totalFrames > 0 else { return }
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
    }

    func play() {
        guard currentFile != nil else { return }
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
        playerNode.stop()
        playerNode.reset()
        if engine.isRunning {
            engine.stop()
        }
        playingState = false
        currentFile = nil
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
        return min(durationSecs, max(0, baseSecs + elapsed))
    }
}
