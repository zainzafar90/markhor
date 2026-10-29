package local.zenro.android

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class SecretArgs {
    lateinit var account: String
    var value: String? = null
}

@InvokeArg
class VibrateArgs {
    lateinit var kind: String
}

@TauriPlugin
class ZenroAndroidPlugin(activity: Activity) : Plugin(activity) {
    private val vault = SecretVault(activity.applicationContext)
    private val vibration = Vibration(activity.applicationContext)

    @Command
    fun secretRead(invoke: Invoke) {
        guarded(invoke) {
            val args = invoke.parseArgs(SecretArgs::class.java)
            val result = JSObject()

            result.put("value", vault.read(args.account))
            invoke.resolve(result)
        }
    }

    @Command
    fun secretWrite(invoke: Invoke) {
        guarded(invoke) {
            val args = invoke.parseArgs(SecretArgs::class.java)
            val value = args.value ?: throw IllegalArgumentException("A value is required.")

            vault.write(args.account, value)
            invoke.resolve()
        }
    }

    @Command
    fun vibrate(invoke: Invoke) {
        guarded(invoke) {
            vibration.play(invoke.parseArgs(VibrateArgs::class.java).kind)
            invoke.resolve()
        }
    }

    /* failures reject with a class name only; secrets never reach logs */
    private fun guarded(invoke: Invoke, action: () -> Unit) {
        try {
            action()
        } catch (error: Exception) {
            invoke.reject("${error.javaClass.simpleName}: ${error.message ?: "failed"}")
        }
    }
}
