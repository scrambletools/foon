package run.foon

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.util.Log

/** Android stops the camera and microphone of an app out of sight, unless a service like this shows a notification. */
class CallService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, id: Int): Int {
        val notification = notification(intent?.getStringExtra(NAME), intent?.getStringExtra(SAYS))
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                startForeground(CALL, notification, types(this))
            } else {
                startForeground(CALL, notification)
            }
        } catch (error: RuntimeException) {
            Log.w("foon", "the call stops behind other apps", error)
            stopSelf()
        }
        return START_NOT_STICKY
    }

    override fun onTaskRemoved(root: Intent?) = removed()

    private fun notification(name: String?, says: String?): Notification {
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, says, NotificationManager.IMPORTANCE_LOW)
        )
        val open = packageManager.getLaunchIntentForPackage(packageName)
        return Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_call)
            .setContentTitle(name)
            .setContentText(says)
            .setCategory(Notification.CATEGORY_CALL)
            .setOngoing(true)
            .setUsesChronometer(true)
            .setContentIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE))
            .build()
    }

    private external fun removed()

    companion object {
        private const val CALL = 1
        private const val CHANNEL = "call"
        private const val NAME = "name"
        private const val SAYS = "says"

        private fun types(context: Context): Int {
            var types = 0
            if (allowed(context, Manifest.permission.CAMERA)) {
                types = types or ServiceInfo.FOREGROUND_SERVICE_TYPE_CAMERA
            }
            if (allowed(context, Manifest.permission.RECORD_AUDIO)) {
                types = types or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
            }
            return types
        }

        private fun allowed(context: Context, permission: String) =
            context.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

        @JvmStatic
        fun show(context: Context, name: String, says: String) {
            // Android refuses a service that may use neither.
            if (Build.VERSION.SDK_INT >= 30 && types(context) == 0) return
            val intent = Intent(context, CallService::class.java).putExtra(NAME, name).putExtra(SAYS, says)
            try {
                context.startForegroundService(intent)
            } catch (error: RuntimeException) {
                Log.w("foon", "the call stops behind other apps", error)
            }
        }

        @JvmStatic
        fun hide(context: Context) {
            context.stopService(Intent(context, CallService::class.java))
        }
    }
}
