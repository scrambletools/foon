package run.foon

import android.content.Intent
import android.os.Bundle
import java.security.SecureRandom
import tools.scramble.ui.ScrambleActivity

/** Shows over the lock screen for a call that rings, and takes the notification's Accept. */
class FoonActivity : ScrambleActivity() {
    override fun onCreate(state: Bundle?) {
        rung(intent)
        super.onCreate(state)
        if (state == null) answer(intent)
    }

    override fun onNewIntent(intent: Intent) {
        rung(intent)
        super.onNewIntent(intent)
        answer(intent)
    }

    override fun onStart() {
        super.onStart()
        shown = true
        shows(true)
    }

    override fun onStop() {
        shown = false
        shows(false)
        super.onStop()
    }

    private fun rung(intent: Intent) {
        if (intent.getLongExtra(RUNG, 0) == OURS) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        }
    }

    private fun answer(intent: Intent) {
        if (intent.getLongExtra(RUNG, 0) == OURS && intent.getBooleanExtra(ACCEPT, false)) accepted()
    }

    private external fun shows(now: Boolean)
    private external fun accepted()

    companion object {
        @Volatile
        var shown = false
            private set

        const val RUNG = "rung"
        const val ACCEPT = "accept"

        /** Tells the notification's own intents from those of other apps, which may start this activity too. */
        val OURS = SecureRandom().nextLong()
    }
}
