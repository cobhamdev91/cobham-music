package com.cobham.music

import android.app.Application
import com.cobham.music.core.CrashLogger
import com.cobham.music.player.PlayerController

class CobhamMusicApp : Application() {
    override fun onCreate() {
        super.onCreate()
        CrashLogger.install(this)
        PlayerController.getInstance(this)
    }
}
