import SwiftUI

/// Mobile Settings tab: audio quality, language (EN/VI), optional cookie, and privacy policy.
struct SettingsView: View {
    @EnvironmentObject private var player: AudioPlayerManager

    var body: some View {
        let l10n = player.l10n
        NavigationStack {
            Form {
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
                    HStack {
                        Text("Version")
                        Spacer()
                        Text("0.1.0")
                            .foregroundStyle(AppTheme.textSecondary)
                    }
                }
            }
            .scrollContentBackground(.hidden)
            .background(AppTheme.obsidian.ignoresSafeArea())
            .navigationTitle(l10n.tabSettings)
        }
    }
}
