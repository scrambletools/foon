package run.foon

import android.content.Intent
import android.os.Bundle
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
        shows(true)
    }

    override fun onStop() {
        shows(false)
        super.onStop()
    }

    private fun rung(intent: Intent) {
        if (intent.getBooleanExtra(RUNG, false)) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        }
    }

    private fun answer(intent: Intent) {
        if (intent.getBooleanExtra(ACCEPT, false)) accepted()
    }

    private external fun shows(now: Boolean)
    private external fun accepted()

    companion object {
        const val RUNG = "rung"
        const val ACCEPT = "accept"
    }
}
