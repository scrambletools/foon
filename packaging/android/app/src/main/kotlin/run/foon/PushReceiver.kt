package run.foon

import android.app.Activity
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

/** Hears from Google's push service, which Google Play services speak for, and the notification's Decline. */
class PushReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        // Google takes a push that nobody says was heard as a sign that the app is gone.
        if (isOrderedBroadcast) resultCode = Activity.RESULT_OK
        when {
            action.equals(PUSHED) -> RingService.wake(context)
            action.equals(REGISTERED) -> {
                System.loadLibrary("foon_android")
                registered(intent.getStringExtra("registration_id") ?: intent.getStringExtra("error"))
            }
            action.equals(DECLINE) -> {
                System.loadLibrary("foon_android")
                declined()
            }
        }
    }

    private external fun registered(answer: String?)
    private external fun declined()

    companion object {
        const val DECLINE = "run.foon.DECLINE"
        private const val PUSHED = "com.google.android.c2dm.intent.RECEIVE"
        private const val REGISTERED = "com.google.android.c2dm.intent.REGISTRATION"

        /** As browsers register for Web Push. */
        @JvmStatic
        fun register(context: Context, key: String, kid: String) {
            val app = PendingIntent.getBroadcast(context, 0, Intent(), PendingIntent.FLAG_IMMUTABLE)
            val request = Intent("com.google.iid.TOKEN_REQUEST")
                .setPackage("com.google.android.gms")
                .putExtra("scope", "GCM")
                .putExtra("sender", key)
                .putExtra("subscription", key)
                .putExtra("X-subscription", key)
                .putExtra("subtype", "wp:foon")
                .putExtra("X-subtype", "wp:foon")
                .putExtra("kid", kid)
                .putExtra("app", app)
            try {
                context.sendBroadcast(request)
            } catch (error: RuntimeException) {
                Log.w("foon", "foon won't ring while closed", error)
            }
        }
    }
}
