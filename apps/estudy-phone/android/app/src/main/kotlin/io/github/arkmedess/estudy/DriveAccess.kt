package io.github.arkmedess.estudy

import android.app.Activity
import android.content.Intent
import android.content.IntentSender
import com.google.android.gms.auth.api.identity.AuthorizationRequest
import com.google.android.gms.auth.api.identity.AuthorizationResult
import com.google.android.gms.auth.api.identity.Identity
import com.google.android.gms.common.api.ApiException
import com.google.android.gms.common.api.CommonStatusCodes
import com.google.android.gms.common.api.Scope
import io.flutter.plugin.common.MethodChannel

/**
 * Autorização para a pasta escondida do eStudy no Drive, e só ela.
 *
 * O Google reconhece o app pelo nome do pacote e pela assinatura: não há chave no código.
 */
class DriveAccess(private val activity: Activity) {
    private val client by lazy { Identity.getAuthorizationClient(activity) }
    private var waiting: MethodChannel.Result? = null

    fun token(ask: Boolean, result: MethodChannel.Result) {
        val request = AuthorizationRequest.builder()
            .setRequestedScopes(listOf(Scope(APP_FOLDER)))
            .build()
        client.authorize(request)
            .addOnSuccessListener { answer(it, ask, result) }
            .addOnFailureListener { refuse(it, result) }
    }

    private fun answer(granted: AuthorizationResult, ask: Boolean, result: MethodChannel.Result) {
        val screen = granted.pendingIntent
        when {
            !granted.hasResolution() || screen == null -> give(granted, result)
            !ask -> result.error("signed_out", null, null)
            else -> try {
                waiting?.error("signed_out", null, null)
                waiting = result
                @Suppress("DEPRECATION")
                activity.startIntentSenderForResult(screen.intentSender, REQUEST, null, 0, 0, 0)
            } catch (gone: IntentSender.SendIntentException) {
                waiting = null
                result.error("offline", gone.message, null)
            }
        }
    }

    fun onResult(request: Int, data: Intent?) {
        if (request != REQUEST) return
        val result = waiting ?: return
        waiting = null
        try {
            give(client.getAuthorizationResultFromIntent(data), result)
        } catch (refused: ApiException) {
            refuse(refused, result)
        }
    }

    private fun give(granted: AuthorizationResult, result: MethodChannel.Result) {
        val token = granted.accessToken
        if (token == null) result.error("signed_out", null, null) else result.success(token)
    }

    private fun refuse(problem: Exception, result: MethodChannel.Result) {
        val code = when ((problem as? ApiException)?.statusCode) {
            CommonStatusCodes.DEVELOPER_ERROR -> "not_ready"
            CommonStatusCodes.CANCELED, CommonStatusCodes.SIGN_IN_REQUIRED -> "signed_out"
            else -> "offline"
        }
        result.error(code, null, null)
    }

    private companion object {
        const val APP_FOLDER = "https://www.googleapis.com/auth/drive.appdata"
        const val REQUEST = 73
    }
}
