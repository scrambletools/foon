package run.foon

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.os.Bundle
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.Message
import android.os.Messenger
import android.os.RemoteException
import android.util.Log
import java.util.UUID

/** Asks Google Play services for the address that wakes this phone, as browsers do for Web Push. */
class PushAddress private constructor(private val context: Context, private val request: Bundle) :
    Handler(Looper.getMainLooper()), ServiceConnection {
    private var bound = false

    private fun ask() {
        val service = Intent("com.google.android.c2dm.intent.REGISTER").setPackage("com.google.android.gms")
        try {
            bound = true
            if (context.bindService(service, this, Context.BIND_AUTO_CREATE)) {
                sendEmptyMessageDelayed(LATE, 30_000)
            } else {
                done("no push service")
            }
        } catch (error: SecurityException) {
            Log.w("foon", "foon won't ring while closed", error)
            done("no push service")
        }
    }

    override fun onServiceConnected(name: ComponentName, binder: IBinder) {
        val question = Message.obtain()
        question.what = 1
        question.arg1 = 1
        question.replyTo = Messenger(this)
        val said = Bundle()
        said.putBoolean("oneWay", false)
        said.putString("pkg", context.packageName)
        said.putBundle("data", request)
        question.data = said
        try {
            Messenger(binder).send(question)
        } catch (error: RemoteException) {
            done("the push service left")
        }
    }

    override fun onServiceDisconnected(name: ComponentName) = done("the push service left")

    override fun onNullBinding(name: ComponentName) = done("the push service is not for foon")

    override fun handleMessage(message: Message) {
        if (message.what == LATE) {
            done("no answer")
            return
        }
        val answer = message.data.getBundle("data")
        done(answer?.getString("registration_id") ?: answer?.getString("error"))
    }

    private fun done(answer: String?) {
        if (!bound) return
        bound = false
        removeMessages(LATE)
        context.unbindService(this)
        came(answer)
    }

    companion object {
        private const val LATE = -1

        @JvmStatic
        fun ask(context: Context, key: String, kid: String) {
            val name = "wp:" + name(context, key)
            val request = Bundle()
            request.putString("scope", "GCM")
            request.putString("sender", key)
            request.putString("subscription", key)
            request.putString("X-subscription", key)
            request.putString("subtype", name)
            request.putString("X-subtype", name)
            request.putString("kid", kid)
            PushAddress(context.applicationContext, request).ask()
        }

        @JvmStatic
        fun forget(context: Context) {
            context.getSharedPreferences("push", Context.MODE_PRIVATE).edit().clear().commit()
        }

        /** A random name, as Google keeps one address for each name, even across phones. */
        private fun name(context: Context, key: String): String {
            val kept = context.getSharedPreferences("push", Context.MODE_PRIVATE)
            val name = kept.getString(key, null)
            if (name != null) return name
            val made = UUID.randomUUID().toString()
            kept.edit().clear().putString(key, made).apply()
            return made
        }

        @JvmStatic
        private external fun came(answer: String?)
    }
}
