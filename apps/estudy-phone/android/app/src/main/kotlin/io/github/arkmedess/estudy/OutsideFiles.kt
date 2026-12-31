package io.github.arkmedess.estudy

import android.app.Activity
import android.content.Context
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.io.IOException
import kotlin.concurrent.thread

/** Copia arquivos para fora do app e de volta, pela tela de escolha do Android; o Drive entra nela. */
class OutsideFiles(private val activity: Activity) {
    private var waiting: MethodChannel.Result? = null

    /** Em disco: o Android pode refazer a tela enquanto a pessoa escolhe a pasta. */
    private val kept = activity.getSharedPreferences("outside", Context.MODE_PRIVATE)

    fun save(path: String, name: String, result: MethodChannel.Result) {
        kept.edit().putString("source", path).apply()
        val ask = Intent(Intent.ACTION_CREATE_DOCUMENT).putExtra(Intent.EXTRA_TITLE, name)
        open(SAVE, ask, result)
    }

    fun pick(result: MethodChannel.Result) = open(PICK, Intent(Intent.ACTION_OPEN_DOCUMENT), result)

    private fun open(request: Int, ask: Intent, result: MethodChannel.Result) {
        waiting?.success(null)
        waiting = result
        ask.addCategory(Intent.CATEGORY_OPENABLE).type = "*/*"
        if (request == SAVE) ask.type = "application/octet-stream"
        try {
            @Suppress("DEPRECATION")
            activity.startActivityForResult(ask, request)
        } catch (missing: ActivityNotFoundException) {
            waiting = null
            result.error("missing", missing.message, null)
        }
    }

    /** Diz se a resposta era para cá. */
    fun onResult(request: Int, code: Int, data: Intent?): Boolean {
        if (request != SAVE && request != PICK) return false
        val result = waiting
        waiting = null
        val chosen = data?.data?.takeIf { code == Activity.RESULT_OK }
        // Sem quem espere, trazer uma cópia não tem continuação; guardar tem, ou ficaria vazia.
        if (chosen == null || (result == null && request == PICK)) {
            result?.success(null)
            return true
        }
        // O Drive pode buscar o arquivo na internet: fora da linha da tela.
        thread {
            val answer = try {
                Result.success(if (request == SAVE) copyOut(chosen) else copyIn(chosen))
            } catch (problem: IOException) {
                Result.failure(problem)
            } catch (problem: SecurityException) {
                Result.failure(problem)
            }
            activity.runOnUiThread {
                if (result == null) {
                    val said = if (answer.isSuccess) R.string.copy_kept else R.string.copy_failed
                    Toast.makeText(activity, said, Toast.LENGTH_LONG).show()
                } else {
                    answer.fold(result::success) { result.error("copy", it.message, null) }
                }
            }
        }
        return true
    }

    private fun copyOut(target: Uri): Boolean {
        val file = File(kept.getString("source", null) ?: throw IOException("sem arquivo"))
        val output = activity.contentResolver.openOutputStream(target, "wt")
        (output ?: throw IOException("sem destino")).use { out ->
            file.inputStream().use { it.copyTo(out) }
        }
        return true
    }

    private fun copyIn(origin: Uri): String {
        val file = File(activity.cacheDir, "copia-escolhida.db")
        val input = activity.contentResolver.openInputStream(origin)
        (input ?: throw IOException("sem origem")).use { from ->
            file.outputStream().use { from.copyTo(it) }
        }
        return file.absolutePath
    }

    private companion object {
        const val SAVE = 71
        const val PICK = 72
    }
}
