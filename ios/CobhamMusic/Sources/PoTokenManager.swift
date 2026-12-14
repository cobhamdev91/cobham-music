import Foundation
import WebKit

/// Native iOS `WKWebView` Proof-of-Origin (PO-Token) coordinator.
///
/// Mirrors Desktop (`src/pot.rs`) and Android (`PoTokenManager.kt`) by hosting the
/// shared `BgUtils` BotGuard WebPO handshake inside an ephemeral hidden `WKWebView`
/// and forwarding minted tokens into `cobham-core`'s shared `PoTokenStore` via `CoreBridge`.
@MainActor
final class PoTokenManager: NSObject, WKScriptMessageHandler {
    static let shared = PoTokenManager()

    private struct BridgeMessage: Decodable {
        struct Payload: Decodable {
            let poToken: String
            let visitorData: String?
            let ttlSecs: UInt64?
        }
        let ok: Payload?
        let error: String?
    }

    private var webView: WKWebView?
    private var continuation: CheckedContinuation<PoTokenStatus, Error>?

    private override init() {
        super.init()
    }

    /// Directly ingests a PO-Token (e.g. from BotGuard WebView or local provider) into Rust core.
    @discardableResult
    func ingest(poToken: String, visitorData: String = "", ttlSecs: UInt64 = 21_600) async throws -> PoTokenStatus {
        try await CoreBridge.setPoToken(poToken: poToken, visitorData: visitorData, ttlSecs: ttlSecs)
    }

    /// Executes `bridgeHTML` (the shared `assets/pot/pot-bridge.html` contract) inside a
    /// temporary off-screen `WKWebView` using `configJSON`, caches the result in `cobham-core`,
    /// and tears down the WebView immediately afterwards.
    func mintInHiddenWebView(bridgeHTML: String, configJSON: String) async throws -> PoTokenStatus {
        cleanupWebView()
        let config = WKWebViewConfiguration()
        config.websiteDataStore = .nonPersistent()
        let controller = WKUserContentController()
        controller.add(self, name: "cobhamPot")
        let bootstrap = WKUserScript(
            source: "window.__COBHAM_POT_CONFIG = \(configJSON);",
            injectionTime: .atDocumentStart,
            forMainFrameOnly: true
        )
        controller.addUserScript(bootstrap)
        config.userContentController = controller

        let wv = WKWebView(frame: .zero, configuration: config)
        self.webView = wv

        return try await withCheckedThrowingContinuation { cont in
            self.continuation = cont
            wv.loadHTMLString(bridgeHTML, baseURL: URL(string: "https://www.youtube.com"))
        }
    }

    nonisolated func userContentController(
        _ userContentController: WKUserContentController,
        didReceive message: WKScriptMessage
    ) {
        guard message.name == "cobhamPot", let raw = message.body as? String else { return }
        Task { @MainActor in
            await self.handleBridgePayload(raw)
        }
    }

    private func handleBridgePayload(_ raw: String) async {
        defer { cleanupWebView() }
        guard let cont = continuation else { return }
        continuation = nil

        do {
            let decoded = try JSONDecoder().decode(BridgeMessage.self, from: Data(raw.utf8))
            if let ok = decoded.ok {
                let status = try await CoreBridge.setPoToken(
                    poToken: ok.poToken,
                    visitorData: ok.visitorData ?? "",
                    ttlSecs: ok.ttlSecs ?? 21_600
                )
                cont.resume(returning: status)
            } else {
                cont.resume(throwing: CoreBridgeError.rust(decoded.error ?? "PO-Token mint failed"))
            }
        } catch {
            cont.resume(throwing: error)
        }
    }

    private func cleanupWebView() {
        webView?.configuration.userContentController.removeScriptMessageHandler(forName: "cobhamPot")
        webView?.stopLoading()
        webView = nil
    }
}
