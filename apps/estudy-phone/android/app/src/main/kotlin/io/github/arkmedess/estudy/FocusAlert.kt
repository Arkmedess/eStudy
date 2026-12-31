package io.github.arkmedess.estudy

import android.Manifest
import android.app.Activity
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build

/**
 * Contagem do bloco na barra de avisos e o aviso de que ele acabou.
 *
 * Quem conta é o próprio Android: com o app fechado, nada do eStudy fica rodando.
 */
object FocusAlert {
    private const val RUNNING = "foco-andamento"
    private const val DONE = "foco-fim"
    const val NOTICE = 1

    /** O aviso de fim está na barra e deve continuar lá quando o som parar. */
    @Volatile
    private var ended = false

    /** Há contagem ou fim de bloco a mostrar mesmo sem som. */
    fun keepsNotice(context: Context) = ended || kept(context).getLong("end", 0) != 0L

    /** O aviso do serviço de som: o mesmo da contagem, se houver uma. */
    fun notice(context: Context): Notification {
        // Este aviso toma o lugar do de fim, se ele ainda estava na barra.
        ended = false
        val kept = kept(context)
        val end = kept.getLong("end", 0)
        if (end != 0L) return running(context, end, kept.getString("title", "").orEmpty())
        return builder(context, RUNNING)
            .setContentTitle("Som de foco")
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .build()
    }

    private fun running(context: Context, end: Long, title: String) = builder(context, RUNNING)
        .setContentTitle(title)
        .setOngoing(true)
        .setOnlyAlertOnce(true)
        .setWhen(end)
        .setShowWhen(true)
        .setUsesChronometer(true)
        .setChronometerCountDown(true)
        .build()

    /** Com o app na frente, ele mesmo vibra e mostra o fim. */
    @Volatile
    var appVisible = false

    /** Pede a permissão na primeira vez. `true` se a pergunta acabou de aparecer. */
    fun askPermission(activity: Activity): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return false
        val permission = Manifest.permission.POST_NOTIFICATIONS
        // Uma vez só: quem negou pode mudar de ideia nos ajustes do Android.
        val asked = activity.getSharedPreferences("device", Context.MODE_PRIVATE)
        if (activity.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED) return false
        if (asked.getBoolean("asked_notice", false)) return false
        asked.edit().putBoolean("asked_notice", true).apply()
        activity.requestPermissions(arrayOf(permission), NOTICE)
        return true
    }

    fun allowed(context: Context) = manager(context).areNotificationsEnabled()

    /** Remarca o que o reinício do aparelho apagou. */
    fun restore(context: Context) {
        val kept = kept(context)
        val end = kept.getLong("end", 0)
        if (end == 0L) return
        val text = { name: String -> kept.getString(name, "").orEmpty() }
        if (end > System.currentTimeMillis()) {
            start(context, end, text("title"), text("doneTitle"), text("doneText"))
        } else {
            finish(context, text("doneTitle"), text("doneText"))
        }
    }

    private fun kept(context: Context) =
        context.getSharedPreferences("countdown", Context.MODE_PRIVATE)

    fun start(context: Context, end: Long, title: String, doneTitle: String, doneText: String) {
        ended = false
        manager(context).notify(NOTICE, running(context, end, title))
        val ring = ring(context, doneTitle, doneText)
        val alarms = context.getSystemService(AlarmManager::class.java)
        // Sem o alarme exato, o Android pode atrasar alguns minutos com a tela apagada.
        val exact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()
        if (exact) {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, end, ring)
        } else {
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, end, ring)
        }
        kept(context).edit()
            .putLong("end", end)
            .putString("title", title)
            .putString("doneTitle", doneTitle)
            .putString("doneText", doneText)
            .apply()
    }

    fun stop(context: Context) {
        context.getSystemService(AlarmManager::class.java).cancel(ring(context, "", ""))
        kept(context).edit().clear().apply()
        ended = false
        // O Android ignora `cancel` no aviso de um serviço em primeiro plano: com som, troca o texto.
        if (FocusSound.playing) {
            manager(context).notify(NOTICE, notice(context))
        } else {
            manager(context).cancel(NOTICE)
        }
    }

    fun finish(context: Context, title: String, text: String) {
        kept(context).edit().clear().apply()
        if (appVisible) return
        val notice = builder(context, DONE).setContentTitle(title).setContentText(text)
        manager(context).notify(NOTICE, notice.setAutoCancel(true).build())
        ended = true
        FocusSound.stop()
    }

    private fun ring(context: Context, title: String, text: String) = PendingIntent.getBroadcast(
        context,
        0,
        Intent(context, FocusRing::class.java).putExtra("title", title).putExtra("text", text),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )

    private fun manager(context: Context) =
        context.getSystemService(NotificationManager::class.java)

    private fun builder(context: Context, channel: String): Notification.Builder {
        val open = PendingIntent.getActivity(
            context,
            0,
            Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE,
        )
        return channelBuilder(context, channel)
            .setSmallIcon(R.drawable.ic_notice)
            .setContentIntent(open)
            .setCategory(Notification.CATEGORY_ALARM)
            .setVisibility(Notification.VISIBILITY_PUBLIC)
    }

    private fun channelBuilder(context: Context, channel: String): Notification.Builder {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            @Suppress("DEPRECATION")
            val old = Notification.Builder(context)
            @Suppress("DEPRECATION")
            return if (channel == DONE) {
                old.setPriority(Notification.PRIORITY_HIGH).setDefaults(Notification.DEFAULT_ALL)
            } else {
                old
            }
        }
        val (name, importance) = when (channel) {
            DONE -> "Fim do bloco" to NotificationManager.IMPORTANCE_HIGH
            else -> "Bloco em andamento" to NotificationManager.IMPORTANCE_LOW
        }
        val about = NotificationChannel(channel, name, importance)
        about.enableVibration(channel == DONE)
        manager(context).createNotificationChannel(about)
        return Notification.Builder(context, channel)
    }
}

/** Acordado pelo Android na hora em que o bloco ou a pausa termina. */
class FocusRing : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = FocusAlert.finish(
        context,
        intent.getStringExtra("title").orEmpty(),
        intent.getStringExtra("text").orEmpty(),
    )
}

/** O aparelho ligou de novo. */
class FocusBoot : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED) FocusAlert.restore(context)
    }
}
