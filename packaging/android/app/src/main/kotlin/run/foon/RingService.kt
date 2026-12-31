package run.foon

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Person
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.drawable.Icon
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.os.Build
import android.os.IBinder
import android.util.Log

/** Keeps a woken phone awake while foon hears who calls and rings; Android allows it a few minutes. */
class RingService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, id: Int): Int {
        System.loadLibrary("foon_android")
        val words = words(applicationContext)
        channel(this, WAKING_CHANNEL, words, NotificationManager.IMPORTANCE_LOW)
        val waking = Notification.Builder(this, WAKING_CHANNEL)
            .setSmallIcon(R.drawable.ic_call)
            .setContentTitle(words)
            .build()
        if (show(WAKING, waking)) {
            now = this
            woken()
        } else {
            stopSelf()
        }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        now = null
        super.onDestroy()
    }

    override fun onTimeout(id: Int) = stopSelf()

    private fun show(id: Int, notification: Notification): Boolean {
        try {
            if (Build.VERSION.SDK_INT >= 34) {
                startForeground(id, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SHORT_SERVICE)
            } else {
                startForeground(id, notification)
            }
            return true
        } catch (error: RuntimeException) {
            Log.w("foon", "the phone sleeps through a ring", error)
            return false
        }
    }

    private external fun words(context: Context): String
    private external fun woken()

    companion object {
        private const val WAKING = 2
        private const val RINGING = 3
        private const val WAKING_CHANNEL = "waking"
        private const val RINGING_CHANNEL = "ringing"

        @Volatile
        private var now: RingService? = null

        fun wake(context: Context) {
            try {
                context.startForegroundService(Intent(context, RingService::class.java))
            } catch (error: RuntimeException) {
                Log.w("foon", "the phone sleeps through a ring", error)
            }
        }

        /** Rings for the call that `texts` tell of: its caller, what the caller does, Accept and Decline. */
        @JvmStatic
        fun ring(context: Context, texts: Array<String>) {
            val notification = ringing(context, texts)
            val service = now
            if (service == null || !service.show(RINGING, notification)) {
                manager(context).notify(RINGING, notification)
            }
        }

        @JvmStatic
        fun quiet(context: Context) {
            now?.stopForeground(STOP_FOREGROUND_REMOVE)
            manager(context).cancel(RINGING)
        }

        @JvmStatic
        fun rest(context: Context) {
            context.stopService(Intent(context, RingService::class.java))
        }

        private fun manager(context: Context) = context.getSystemService(NotificationManager::class.java)

        private fun channel(context: Context, id: String, name: String, importance: Int) {
            val channel = NotificationChannel(id, name, importance)
            if (importance == NotificationManager.IMPORTANCE_HIGH) {
                val rings = AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build()
                channel.setSound(RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE), rings)
                channel.enableVibration(true)
                channel.vibrationPattern = longArrayOf(0, 1000, 1000)
                channel.lockscreenVisibility = Notification.VISIBILITY_PUBLIC
            }
            manager(context).createNotificationChannel(channel)
        }

        private fun ringing(context: Context, texts: Array<String>): Notification {
            channel(context, RINGING_CHANNEL, texts[1], NotificationManager.IMPORTANCE_HIGH)
            val shown = open(context, 1, false)
            val accept = open(context, 2, true)
            val decline = PendingIntent.getBroadcast(
                context,
                3,
                Intent(context, PushReceiver::class.java).setAction(PushReceiver.DECLINE),
                PendingIntent.FLAG_IMMUTABLE,
            )
            val builder = Notification.Builder(context, RINGING_CHANNEL)
                .setSmallIcon(R.drawable.ic_call)
                .setContentTitle(texts[0])
                .setContentText(texts[1])
                .setCategory(Notification.CATEGORY_CALL)
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .setOngoing(true)
                .setContentIntent(shown)
                .setFullScreenIntent(shown, true)
            if (Build.VERSION.SDK_INT >= 31) {
                val caller = Person.Builder().setName(texts[0]).setImportant(true).build()
                builder.setStyle(Notification.CallStyle.forIncomingCall(caller, decline, accept))
            } else {
                val icon = Icon.createWithResource(context, R.drawable.ic_call)
                builder.addAction(Notification.Action.Builder(icon, texts[3], decline).build())
                builder.addAction(Notification.Action.Builder(icon, texts[2], accept).build())
            }
            val notification = builder.build()
            notification.flags = notification.flags or Notification.FLAG_INSISTENT
            return notification
        }

        private fun open(context: Context, request: Int, accept: Boolean): PendingIntent {
            val intent = Intent(context, FoonActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                .putExtra(FoonActivity.RUNG, FoonActivity.OURS)
                .putExtra(FoonActivity.ACCEPT, accept)
            return PendingIntent.getActivity(
                context,
                request,
                intent,
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        }
    }
}
