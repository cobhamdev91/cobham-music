import SwiftUI

/// Mobile Settings tab: audio quality, language (EN/VI), wireless SideStore updates, optional cookie, and privacy policy.
struct SettingsView: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.openURL) private var openURL
    @StateObject private var updater = UpdateChecker()

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Form {
                Section {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Cobham Music v\(updater.currentVersion) (build \(updater.currentBuild))")
                                .font(.subheadline.weight(.semibold))
                            if updater.hasUpdate, let latest = updater.latest {
                                Text("\(l10n.updateAvailableTitle): v\(latest.version) (build \(latest.buildVersion ?? "?"))")
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.accent)
                            } else if updater.latest != nil {
                                Text(l10n.upToDate)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.textSecondary)
                            } else if let err = updater.errorMessage {
                                Text(err)
                                    .font(.caption)
                                    .foregroundStyle(AppTheme.accent)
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
                            .foregroundStyle(updater.hasUpdate ? AppTheme.accent : AppTheme.textPrimary)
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

                Section {
                    Picker(l10n.settingsQuality, selection: $player.quality) {
                        ForEach(AudioQualityOption.allCases) { q in
                            Text(l10n.qualityLabel(q)).tag(q)
                        }
                    }
                } header: {
                    Text(l10n.settingsAudioSection)
                } footer: {
                    Text(l10n.settingsQualityHint)
                }

                Section(l10n.settingsLanguageSection) {
                    Picker(l10n.settingsLanguageSection, selection: $player.language) {
                        Text(l10n.langAuto).tag(AppLanguage.auto)
                        Text(l10n.langEn).tag(AppLanguage.en)
                        Text(l10n.langVi).tag(AppLanguage.vi)
                    }
                    .pickerStyle(.segmented)
                }

                Section {
                    SecureField(l10n.settingsCookiePlaceholder, text: $player.cookie)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    if !player.cookie.isEmpty {
                        Button(role: .destructive) {
                            player.cookie = ""
                        } label: {
                            Text(l10n.clearCookie)
                        }
                    }
                } header: {
                    Text(l10n.settingsAccountSection)
                } footer: {
                    Text(l10n.settingsCookieHint)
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
            .task {
                if updater.latest == nil {
                    await updater.check()
                }
            }
        }
    }
}
