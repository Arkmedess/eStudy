package io.github.arkmedess.estudy

import android.content.Context
import android.net.ConnectivityManager
import android.content.Intent
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel

/** Abre o Flutter e responde ao que só o Android sabe fazer (`lib/src/shared/device.dart`). */
class MainActivity : FlutterActivity() {
    private val files by lazy { OutsideFiles(this) }
    private val drive by lazy { DriveAccess(this) }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "estudy/device")
            .setMethodCallHandler(::answer)
    }

    override fun onResume() {
        super.onResume()
        FocusAlert.appVisible = true
    }

    override fun onPause() {
        FocusAlert.appVisible = false
        super.onPause()
    }

    @Deprecated("O FlutterActivity não é um ComponentActivity, que teria o caminho novo.")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (!files.onResult(requestCode, resultCode, data)) drive.onResult(requestCode, data)
    }

    private fun answer(call: MethodCall, result: MethodChannel.Result) {
        val settings = getSharedPreferences("device", Context.MODE_PRIVATE)
        when (call.method) {
            "filesDir" -> result.success(filesDir.absolutePath)
            "countDown" -> {
                val asking = FocusAlert.askPermission(this)
                FocusAlert.start(
                    this,
                    end = call.argument<Number>("end")!!.toLong(),
                    title = call.argument<String>("title")!!,
                    doneTitle = call.argument<String>("doneTitle")!!,
                    doneText = call.argument<String>("doneText")!!,
                )
                result.success(asking || FocusAlert.allowed(this))
            }
            "stopCountDown" -> {
                FocusAlert.stop(this)
                result.success(null)
            }
            "playSound" -> {
                FocusSound.play(this, call.argument("path")!!, call.argument<Int>("volume")!!)
                result.success(null)
            }
            "stopSound" -> {
                FocusSound.stop()
                result.success(null)
            }
            "saveOutside" -> files.save(call.argument("path")!!, call.argument("name")!!, result)
            "pickFile" -> files.pick(result)
            "driveToken" -> drive.token(call.argument<Boolean>("ask") == true, result)
            "metered" -> result.success(
                getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered,
            )
            "flag" -> result.success(settings.getBoolean(call.argument("name"), false))
            "setFlag" -> {
                settings.edit()
                    .putBoolean(call.argument("name"), call.argument<Boolean>("value") == true)
                    .apply()
                result.success(null)
            }
            "number" -> result.success(settings.getLong(call.argument("name"), 0))
            "setNumber" -> {
                settings.edit()
                    .putLong(call.argument("name"), call.argument<Number>("value")!!.toLong())
                    .apply()
                result.success(null)
            }
            else -> result.notImplemented()
        }
    }
}
