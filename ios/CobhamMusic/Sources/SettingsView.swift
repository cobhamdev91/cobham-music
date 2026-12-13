import SwiftUI

/// Mobile Settings tab: Google WebView Sign-In, Audio & DSP (EQ, Pitch, SponsorBlock, Speed),
/// 4-locale UI + searchable Content Country + Accent Theme, SideStore updates, and Privacy.
struct SettingsView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.openURL) private var openURL
    @StateObject private var updater = UpdateChecker()
    @State private var showGoogleSignIn = false
    @State private var showManualCookie = false
    @State private var showEQSheet = false
    @State private var showCountrySheet = false

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Form {
                Section {
                    if player.isSignedIn {
                        HStack(spacing: 12) {
                            if let avatar = player.account?.avatar, !avatar.isEmpty {
                                CoverArtwork(urlString: avatar, size: 36, cornerRadius: 18, isCircle: true)
                            } else {
                                Image(systemName: "person.crop.circle.fill")
                                    .font(.title2)
                                    .foregroundStyle(player.accent)
                            }
                            VStack(alignment: .leading, spacing: 2) {
                                Text(player.account?.name ?? l10n.signedInAs)
                                    .font(.subheadline.weight(.semibold))
                                if let handle = player.account?.handle, !handle.isEmpty {
                                    Text(handle)
                                        .font(.caption)
                                        .foregroundStyle(AppTheme.textSecondary)
                                }
                            }
                        }

                        Button(role: .destructive) {
                            player.signOut()
                        } label: {
                            Label(l10n.signOut, systemImage: "rectangle.portrait.and.arrow.right")
                        }
                    } else {
                        Button {
                            showGoogleSignIn = true
                        } label: {
                            Label(l10n.signInWithGoogle, systemImage: "person.crop.circle.badge.plus")
                                .foregroundStyle(player.accent)
                                .fontWeight(.semibold)
                        }
                    }

                    DisclosureGroup(l10n.manualCookieLabel, isExpanded: $showManualCookie) {
                        SecureField(l10n.settingsCookiePlaceholder, text: $player.cookie)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                        if !player.cookie.isEmpty {
                            Button(role: .destructive) {
                                player.signOut()
                            } label: {
                                Text(l10n.clearCookie)
                            }
                        }
                    }
                } header: {
                    Text(l10n.settingsAccountSection)
                } footer: {
                    Text(l10n.settingsCookieHint)
                }

                Section {
                    Picker(l10n.settingsQuality, selection: $player.quality) {
                        ForEach(AudioQualityOption.allCases) { q in
                            Text(l10n.qualityLabel(q)).tag(q)
                        }
                    }

                    Button {
                        showEQSheet = true
                    } label: {
                        HStack {
                            Label(l10n.equalizerLabel, systemImage: "slider.horizontal.3")
                                .foregroundStyle(.white)
                            Spacer()
                            let summary = player.eqConfig.enabled
                                ? l10n.eqPresetName(player.eqConfig.presetId)
                                : (player.pitchSemitones != 0 ? String(format: "%+d st", player.pitchSemitones) : l10n.sleepOff)
                            Text(summary)
                                .font(.caption)
                                .foregroundStyle((player.eqConfig.enabled || player.pitchSemitones != 0) ? player.accent : AppTheme.textSecondary)
                            Image(systemName: "chevron.right")
                                .font(.caption2)
                                .foregroundStyle(AppTheme.textMuted)
                        }
                    }

                    Toggle(l10n.normalizeVolumeLabel, isOn: $player.normalizeVolume)
                        .tint(player.accent)

                    Toggle(l10n.sponsorBlockLabel, isOn: $player.sponsorBlockEnabled)
                        .tint(player.accent)

                    Picker(l10n.playbackSpeedTitle, selection: $player.playbackSpeed) {
                        Text("0.75×").tag(Float(0.75))
                        Text("1×").tag(Float(1.0))
                        Text("1.25×").tag(Float(1.25))
                        Text("1.5×").tag(Float(1.5))
                        Text("2×").tag(Float(2.0))
                    }
                } header: {
                    Text(l10n.settingsAudioSection)
                } footer: {
                    Text("\(l10n.settingsQualityHint) \(l10n.normalizeVolumeHint)")
                }

                Section(l10n.settingsLanguageSection) {
                    Picker(l10n.uiLanguageLabel, selection: $player.language) {
                        ForEach(AppLanguage.allCases) { lang in
                            Text(lang.displayName).tag(lang)
                        }
                    }

                    Button {
                        showCountrySheet = true
                    } label: {
                        HStack {
                            Text(l10n.contentCountryLabel)
                                .foregroundStyle(.white)
                            Spacer()
                            Text(player.contentCountry.displayName)
                                .font(.caption)
                                .foregroundStyle(AppTheme.textSecondary)
                            Image(systemName: "chevron.right")
                                .font(.caption2)
                                .foregroundStyle(AppTheme.textMuted)
                        }
                    }

                    HStack {
                        Text(l10n.accentColorLabel)
                        Spacer()
                        HStack(spacing: 10) {
                            ForEach(AccentPreset.allCases) { preset in
                                Button {
                                    player.accentPreset = preset
                                } label: {
                                    Circle()
                                        .fill(preset.color)
                                        .frame(width: 22, height: 22)
                                        .overlay(
                                            Circle()
                                                .stroke(Color.white, lineWidth: player.accentPreset == preset ? 2 : 0)
                                        )
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                }

                Section {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Cobham Music v\(updater.currentVersion) (build \(updater.currentBuild))")
                                .font(.subheadline.weight(.semibold))
                            if updater.hasUpdate, let latest = updater.latest {
                                Text("\(l10n.updateAvailableTitle): v\(latest.version) (build \(latest.buildVersion ?? "?"))")
                                    .font(.caption)
                                    .foregroundStyle(player.accent)
                            } else if updater.latest != nil {
                                Text(l10n.upToDate)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                            } else if let err = updater.errorMessage {
                                Text(err)
                                    .font(.caption)
                                    .foregroundStyle(player.accent)
                            }
                        }
                        Spacer()
                        if updater.checking {
                            ProgressView()
                        }
                    }

                    Button {
                        Task { await updater.check() }
                    } label: {
                        Label(
                            updater.checking ? l10n.checkingUpdates : l10n.checkForUpdates,
                            systemImage: "arrow.triangle.2.circlepath"
                        )
                    }
                    .disabled(updater.checking)

                    if let sideStoreURL = UpdateChecker.sideStoreAddSourceURL {
                        Button {
                            openURL(sideStoreURL)
                        } label: {
                            Label(
                                updater.hasUpdate ? l10n.updateViaSideStore : l10n.addSourceToSideStore,
                                systemImage: "square.and.arrow.down.on.square"
                            )
                            .foregroundStyle(updater.hasUpdate ? player.accent : AppTheme.textPrimary)
                        }
                    }

                    if let dlStr = updater.latest?.downloadURL, let dlURL = URL(string: dlStr) {
                        Button {
                            openURL(dlURL)
                        } label: {
                            Label(l10n.downloadIpaDirectly, systemImage: "safari")
                        }
                    }
                } header: {
                    Text(l10n.settingsUpdatesSection)
                } footer: {
                    Text(l10n.updatesHint)
                }

                Section(l10n.settingsPrivacySection) {
                    Text(l10n.privacySummary)
                        .font(.footnote)
                        .foregroundStyle(AppTheme.textSecondary)
                }
            }
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSettings)
            .sheet(isPresented: $showGoogleSignIn) {
                GoogleSignInSheet()
                    .environmentObject(player)
            }
            .sheet(isPresented: $showEQSheet) {
                EqualizerAndToneSheet()
                    .environmentObject(player)
            }
            .sheet(isPresented: $showCountrySheet) {
                CountryPickerSheet()
                    .environmentObject(player)
            }
            .task {
                if updater.latest == nil {
                    await updater.check()
                }
            }
        }
    }
}
