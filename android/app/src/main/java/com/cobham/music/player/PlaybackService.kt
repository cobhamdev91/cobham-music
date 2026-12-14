package com.cobham.music.player

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import android.os.Build
import androidx.annotation.OptIn
import androidx.media3.common.ForwardingPlayer
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.session.DefaultMediaNotificationProvider
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import com.cobham.music.MainActivity

/**
 * Foreground Media3 MediaSessionService hosting the single shared ExoPlayer instance for
 * continuous background playback, lockscreen controls, and Bluetooth AVRCP commands.
 */
@OptIn(UnstableApi::class)
class PlaybackService : MediaSessionService() {

    private var mediaSession: MediaSession? = null

    override fun onCreate() {
        super.onCreate()
        ensureNotificationChannel()

        val notificationProvider = DefaultMediaNotificationProvider.Builder(this)
            .setChannelId(CHANNEL_ID)
            .build()
        setMediaNotificationProvider(notificationProvider)

        val controller = PlayerController.getInstance(applicationContext)

        // Wrap ExoPlayer so lockscreen, notification, and Bluetooth Next/Prev invoke PlayerController's queue
        val sessionPlayer = object : ForwardingPlayer(controller.player) {
            override fun getAvailableCommands(): Player.Commands {
                return super.getAvailableCommands().buildUpon()
                    .add(Player.COMMAND_SEEK_TO_NEXT)
                    .add(Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM)
                    .add(Player.COMMAND_SEEK_TO_PREVIOUS)
                    .add(Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM)
                    .build()
            }

            override fun isCommandAvailable(command: Int): Boolean {
                return when (command) {
                    Player.COMMAND_SEEK_TO_NEXT,
                    Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM,
                    Player.COMMAND_SEEK_TO_PREVIOUS,
                    Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
                    -> controller.queue.value.isNotEmpty()
                    else -> super.isCommandAvailable(command)
                }
            }

            override fun hasNextMediaItem(): Boolean = controller.queue.value.isNotEmpty()
            override fun hasPreviousMediaItem(): Boolean = controller.queue.value.isNotEmpty()

            override fun seekToNext() {
                controller.next()
            }

            override fun seekToNextMediaItem() {
                controller.next()
            }

            override fun seekToPrevious() {
                controller.previous()
            }

            override fun seekToPreviousMediaItem() {
                controller.previous()
            }
        }

        val launchIntent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val sessionActivity = PendingIntent.getActivity(
            this,
            0,
            launchIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        mediaSession = MediaSession.Builder(this, sessionPlayer)
            .setSessionActivity(sessionActivity)
            .build()
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? {
        return mediaSession
    }

    override fun onUpdateNotification(session: MediaSession, startInForegroundRequired: Boolean) {
        val controller = PlayerController.getInstance(applicationContext)
        val keepAlive = startInForegroundRequired || controller.shouldKeepForegroundAlive()
        try {
            super.onUpdateNotification(session, keepAlive)
        } catch (_: Throwable) {
            // Guard against Android 12–15 ForegroundServiceStartNotAllowedException during rapid transitions
            try {
                super.onUpdateNotification(session, false)
            } catch (_: Throwable) {
                // ignore
            }
        }
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        val controller = PlayerController.getInstance(applicationContext)
        val player = controller.player
        val active = player.playWhenReady &&
            (player.playbackState == Player.STATE_READY ||
                player.playbackState == Player.STATE_BUFFERING ||
                controller.isTransitioningTrack)
        if (!active) {
            stopSelf()
        }
    }

    override fun onDestroy() {
        runCatching {
            mediaSession?.release()
        }
        mediaSession = null
        super.onDestroy()
    }

    private fun ensureNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val nm = getSystemService(NotificationManager::class.java) ?: return
            if (nm.getNotificationChannel(CHANNEL_ID) == null) {
                val channel = NotificationChannel(
                    CHANNEL_ID,
                    "Cobham Music Playback",
                    NotificationManager.IMPORTANCE_LOW,
                ).apply {
                    description = "Background audio playback controls"
                    setShowBadge(false)
                    setSound(null, null)
                }
                nm.createNotificationChannel(channel)
            }
        }
    }

    companion object {
        const val CHANNEL_ID = "cobham_music_playback"
    }
}
