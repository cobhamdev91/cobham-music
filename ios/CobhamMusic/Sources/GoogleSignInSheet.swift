import SwiftUI
import WebKit

/// Native in-app YouTube Music sign-in sheet powered by `WKWebView`.
///
/// Automatically inspects `WKHTTPCookieStore` after navigation to capture YouTube Music
/// session cookies (`SAPISID` / `__Secure-3PAPISID`) without asking the user to copy raw headers.
struct GoogleSignInSheet: View {
    @EnvironmentObject private var player: AudioPlayerManager
    @Environment(\.dismiss) private var dismiss

    var freshSession: Bool = false

    @State private var statusMessage: String = ""
    @State private var captured = false
    @State private var webViewRef: WKWebView?

    var body: some View {
        let l10n = player.l10n
        NavigationView {
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    Image(systemName: "lock.shield.fill")
                        .foregroundStyle(AppTheme.accent)
                    Text(statusMessage.isEmpty ? l10n.signInWebHint : statusMessage)
                        .font(.caption)
                        .foregroundStyle(AppTheme.textSecondary)
                        .lineLimit(2)
                    Spacer()
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(AppTheme.surface)

                YouTubeSignInWebView(
                    freshSession: freshSession,
                    onWebViewReady: { webViewRef = $0 },
                    onSessionCaptured: { cookie in
                        guard !captured else { return }
                        captured = true
                        player.applySignedInCookie(cookie)
                        dismiss()
                    }
                )
            }
            .background(AppTheme.obsidian)
            .navigationTitle(freshSession ? l10n.addAccountLabel : l10n.signInGoogleTitle)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(l10n.cancel) { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button(l10n.signInDoneBtn) {
                        extractNow()
                    }
                    .font(.body.weight(.semibold))
                }
            }
        }
        .navigationViewStyle(.stack)
    }

    private func extractNow() {
        guard let webView = webViewRef else { return }
        YouTubeSignInWebView.extractYoutubeCookie(from: webView) { cookie in
            if let cookie {
                captured = true
                player.applySignedInCookie(cookie)
                dismiss()
            } else {
                statusMessage = player.l10n.signInNotReadyYet
            }
        }
    }
}

private struct YouTubeSignInWebView: UIViewRepresentable {
    let freshSession: Bool
    let onWebViewReady: (WKWebView) -> Void
    let onSessionCaptured: (String) -> Void

    func makeCoordinator() -> Coordinator {
        Coordinator(onSessionCaptured: onSessionCaptured)
    }

    func makeUIView(context: Context) -> WKWebView {
        let config = WKWebViewConfiguration()
        // Use an isolated ephemeral data store when adding another account so the
        // previous account's WebKit cookies are never auto-recaptured or disturbed.
        config.websiteDataStore = freshSession ? .nonPersistent() : .default()
        let webView = WKWebView(frame: .zero, configuration: config)
        webView.navigationDelegate = context.coordinator
        webView.customUserAgent =
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.6 Mobile/15E148 Safari/604.1"
        let startURL = freshSession
            ? "https://accounts.google.com/ServiceLogin?service=youtube&continue=https%3A%2F%2Fmusic.youtube.com%2F"
            : "https://music.youtube.com"
        if let url = URL(string: startURL) {
            webView.load(URLRequest(url: url))
        }
        DispatchQueue.main.async {
            onWebViewReady(webView)
        }
        return webView
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {}

    static func extractYoutubeCookie(from webView: WKWebView, completion: @escaping (String?) -> Void) {
        webView.configuration.websiteDataStore.httpCookieStore.getAllCookies { cookies in
            let now = Date()
            var byName: [String: (priority: Int, value: String)] = [:]
            for c in cookies {
                if let exp = c.expiresDate, exp < now { continue }
                let domain = c.domain.lowercased()
                let prio: Int
                if domain == "music.youtube.com" || domain == ".music.youtube.com" {
                    prio = 2
                } else if domain == ".youtube.com" || domain == "youtube.com" {
                    prio = 1
                } else {
                    continue
                }
                guard !c.name.isEmpty, !c.value.isEmpty else { continue }
                if let prev = byName[c.name], prev.priority > prio { continue }
                byName[c.name] = (prio, c.value)
            }
            let header = byName
                .sorted { $0.key < $1.key }
                .map { "\($0.key)=\($0.value.value)" }
                .joined(separator: "; ")
            if KeychainStore.hasValidYoutubeSession(header) {
                completion(header)
            } else {
                completion(nil)
            }
        }
    }

    final class Coordinator: NSObject, WKNavigationDelegate {
        let onSessionCaptured: (String) -> Void

        init(onSessionCaptured: @escaping (String) -> Void) {
            self.onSessionCaptured = onSessionCaptured
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            guard let host = webView.url?.host?.lowercased(), host.contains("music.youtube.com") else {
                return
            }
            YouTubeSignInWebView.extractYoutubeCookie(from: webView) { [weak self] cookie in
                if let cookie {
                    DispatchQueue.main.async {
                        self?.onSessionCaptured(cookie)
                    }
                }
            }
        }
    }
}
