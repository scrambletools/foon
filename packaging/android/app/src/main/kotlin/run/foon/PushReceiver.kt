package run.foon

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/** Hears from Google's push service, which Google Play services speak for, and the notification's Decline. */
class PushReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        // Google's own library answers so.
        if (isOrderedBroadcast) resultCode = Activity.RESULT_OK
        when {
            action.equals(PUSHED) && FoonActivity.shown -> {
                System.loadLibrary("foon_android")
                heard()
            }
            action.equals(PUSHED) -> RingService.wake(context)
            action.equals(DECLINE) -> {
                System.loadLibrary("foon_android")
                declined()
            }
        }
    }

    private external fun heard()
    private external fun declined()

    companion object {
        const val DECLINE = "run.foon.DECLINE"
        private const val PUSHED = "com.google.android.c2dm.intent.RECEIVE"
    }
}
