package io.github.arkmedess.estudy

import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/** Abre o Flutter e informa a pasta privada do app, onde mora o banco. */
class MainActivity : FlutterActivity() {
    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "estudy/files")
            .setMethodCallHandler { call, result ->
                if (call.method == "dir") result.success(filesDir.absolutePath) else result.notImplemented()
            }
    }
}
