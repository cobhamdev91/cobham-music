package com.cobham.music.core

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import com.cobham.music.BuildConfig
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest

@Serializable
data class RemoteAndroidVersion(
    @SerialName("version_name") val versionName: String = "",
    @SerialName("version_code") val versionCode: Int = 0,
    @SerialName("apk_url") val apkUrl: String = "",
    val sha256: String = "",
    val notes: String = "",
)

sealed class UpdateState {
    data object Idle : UpdateState()
    data object Checking : UpdateState()
    data object UpToDate : UpdateState()
    data class Available(val info: RemoteAndroidVersion) : UpdateState()
    data class Downloading(val info: RemoteAndroidVersion, val progress: Float) : UpdateState()
    data class ReadyToInstall(val info: RemoteAndroidVersion, val apkFile: File) : UpdateState()
    data class Error(val message: String) : UpdateState()
}

object AppUpdater {
    private const val MANIFEST_URL =
        "https://github.com/cobhamdev91/cobham-music/releases/download/android-latest/android-version.json"

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private val _state = MutableStateFlow<UpdateState>(UpdateState.Idle)
    val state: StateFlow<UpdateState> = _state.asStateFlow()

    fun dismissBanner() {
        if (_state.value is UpdateState.Available) {
            _state.value = UpdateState.Idle
        }
    }

    fun checkForUpdate(silent: Boolean = false) {
        if (_state.value is UpdateState.Checking || _state.value is UpdateState.Downloading) return
        if (!silent) {
            _state.value = UpdateState.Checking
        }
        scope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching {
                    val manifestUrl = "$MANIFEST_URL?t=${System.currentTimeMillis()}"
                    val conn = (URL(manifestUrl).openConnection() as HttpURLConnection).apply {
                        instanceFollowRedirects = true
                        useCaches = false
                        connectTimeout = 12_000
                        readTimeout = 15_000
                        setRequestProperty("Cache-Control", "no-cache")
                        setRequestProperty("User-Agent", "CobhamMusic-Android/${BuildConfig.VERSION_NAME}")
                    }
                    try {
                        val code = conn.responseCode
                        if (code !in 200..299) {
                            throw IllegalStateException("HTTP $code")
                        }
                        val body = conn.inputStream.bufferedReader().use { it.readText() }
                        CoreBridge.json.decodeFromString(RemoteAndroidVersion.serializer(), body)
                    } finally {
                        conn.disconnect()
                    }
                }
            }
            result.onSuccess { remote ->
                if (remote.versionCode > BuildConfig.VERSION_CODE && remote.apkUrl.isNotBlank()) {
                    _state.value = UpdateState.Available(remote)
                } else if (!silent) {
                    _state.value = UpdateState.UpToDate
                }
            }.onFailure { err ->
                if (!silent) {
                    _state.value = UpdateState.Error(err.message ?: "Update check failed")
                }
            }
        }
    }

    fun downloadAndInstall(context: Context, info: RemoteAndroidVersion) {
        if (_state.value is UpdateState.Downloading) return
        val appCtx = context.applicationContext

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !appCtx.packageManager.canRequestPackageInstalls()) {
            val intent = Intent(
                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:${appCtx.packageName}"),
            ).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            runCatching { appCtx.startActivity(intent) }
            return
        }

        _state.value = UpdateState.Downloading(info, 0f)
        scope.launch {
            val result = withContext(Dispatchers.IO) {
                runCatching {
                    val updatesDir = File(appCtx.cacheDir, "updates").apply { mkdirs() }
                    val tmpFile = File(updatesDir, "CobhamMusic-Update.apk.tmp")
                    val outFile = File(updatesDir, "CobhamMusic-Update.apk")

                    val downloadUrl = if (info.apkUrl.contains("?")) {
                        "${info.apkUrl}&t=${System.currentTimeMillis()}"
                    } else {
                        "${info.apkUrl}?t=${System.currentTimeMillis()}"
                    }
                    val conn = (URL(downloadUrl).openConnection() as HttpURLConnection).apply {
                        instanceFollowRedirects = true
                        useCaches = false
                        connectTimeout = 15_000
                        readTimeout = 60_000
                        setRequestProperty("Cache-Control", "no-cache")
                        setRequestProperty("User-Agent", "CobhamMusic-Android/${BuildConfig.VERSION_NAME}")
                    }
                    try {
                        if (conn.responseCode !in 200..299) {
                            throw IllegalStateException("Download HTTP ${conn.responseCode}")
                        }
                        val total = conn.contentLengthLong
                        val digest = MessageDigest.getInstance("SHA-256")
                        var received = 0L
                        var lastEmit = 0L
                        conn.inputStream.use { input ->
                            FileOutputStream(tmpFile).use { out ->
                                val buf = ByteArray(16 * 1024)
                                while (true) {
                                    val n = input.read(buf)
                                    if (n <= 0) break
                                    out.write(buf, 0, n)
                                    digest.update(buf, 0, n)
                                    received += n
                                    val now = System.currentTimeMillis()
                                    if (now - lastEmit > 150L) {
                                        lastEmit = now
                                        val frac = if (total > 0L) (received.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                                        _state.value = UpdateState.Downloading(info, frac)
                                    }
                                }
                            }
                        }

                        if (info.sha256.isNotBlank()) {
                            val actual = digest.digest().joinToString("") { "%02x".format(it) }
                            if (!actual.equals(info.sha256.trim(), ignoreCase = true)) {
                                tmpFile.delete()
                                throw IllegalStateException("SHA-256 checksum mismatch")
                            }
                        }
                        if (outFile.exists()) outFile.delete()
                        tmpFile.renameTo(outFile)
                        outFile
                    } finally {
                        conn.disconnect()
                    }
                }
            }

            result.onSuccess { apkFile ->
                _state.value = UpdateState.ReadyToInstall(info, apkFile)
                launchInstaller(appCtx, apkFile)
            }.onFailure { err ->
                _state.value = UpdateState.Error(err.message ?: "Download failed")
            }
        }
    }

    fun launchInstaller(context: Context, apkFile: File) {
        val appCtx = context.applicationContext
        val uri = FileProvider.getUriForFile(
            appCtx,
            "${BuildConfig.APPLICATION_ID}.fileprovider",
            apkFile,
        )
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        runCatching { appCtx.startActivity(intent) }
    }
}
