package com.cobham.music.core

import android.annotation.SuppressLint
import android.content.Context
import android.os.Handler
import android.os.Looper
import android.webkit.JavascriptInterface
import android.webkit.WebView
import kotlinx.coroutines.CancellableContinuation
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.Serializable
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException

/**
 * Native Android hidden `WebView` Proof-of-Origin (PO-Token) coordinator.
 *
 * Mirrors Desktop (`src/pot.rs`) and iOS (`PoTokenManager.swift`) by running the
 * shared `BgUtils` BotGuard WebPO bridge inside an ephemeral system `WebView` and
 * forwarding minted tokens directly into `cobham-core`'s `PoTokenStore` via `CoreBridge`.
 */
object PoTokenManager {
    @Serializable
    private data class BridgePayload(
        val poToken: String = "",
        val visitorData: String = "",
        val ttlSecs: Long = 21_600L,
    )

    @Serializable
    private data class BridgeEnvelope(
        val ok: BridgePayload? = null,
        val error: String? = null,
    )

    private val mainHandler = Handler(Looper.getMainLooper())

    suspend fun ingest(
        poToken: String,
        visitorData: String = "",
        ttlSecs: Long = 21_600L,
    ): Result<PoTokenStatus> = CoreBridge.setPoToken(poToken, visitorData, ttlSecs)

    @SuppressLint("SetJavaScriptEnabled")
    suspend fun mintInHiddenWebView(
        context: Context,
        bridgeHtml: String,
        configJson: String,
    ): PoTokenStatus = suspendCancellableCoroutine { cont ->
        mainHandler.post {
            val webView = WebView(context.applicationContext)
            webView.settings.javaScriptEnabled = true
            webView.settings.domStorageEnabled = true

            val cleanup: () -> Unit = {
                mainHandler.post {
                    runCatching {
                        webView.removeJavascriptInterface("CobhamPot")
                        webView.stopLoading()
                        webView.destroy()
                    }
                }
            }

            cont.invokeOnCancellation { cleanup() }

            val jsBridge = object {
                @JavascriptInterface
                fun onToken(rawJson: String) {
                    handleBridgeResult(rawJson, cont, cleanup)
                }
            }
            webView.addJavascriptInterface(jsBridge, "CobhamPot")

            val injectedHtml = bridgeHtml.replace(
                "<script>",
                "<script>window.__COBHAM_POT_CONFIG = $configJson;</script><script>",
            )
            webView.loadDataWithBaseURL(
                "https://www.youtube.com",
                injectedHtml,
                "text/html",
                "utf-8",
                null,
            )
        }
    }

    private fun handleBridgeResult(
        rawJson: String,
        cont: CancellableContinuation<PoTokenStatus>,
        cleanup: () -> Unit,
    ) {
        CoroutineScope(Dispatchers.IO).launch {
            try {
                val env = CoreBridge.json.decodeFromString(BridgeEnvelope.serializer(), rawJson)
                val ok = env.ok
                if (ok != null && ok.poToken.isNotBlank()) {
                    val status = CoreBridge.setPoToken(
                        poToken = ok.poToken,
                        visitorData = ok.visitorData,
                        ttlSecs = ok.ttlSecs,
                    ).getOrThrow()
                    if (cont.isActive) cont.resume(status)
                } else {
                    val msg = env.error ?: "PO-Token mint failed"
                    if (cont.isActive) cont.resumeWithException(IllegalStateException(msg))
                }
            } catch (t: Throwable) {
                if (cont.isActive) cont.resumeWithException(t)
            } finally {
                cleanup()
            }
        }
    }
}
