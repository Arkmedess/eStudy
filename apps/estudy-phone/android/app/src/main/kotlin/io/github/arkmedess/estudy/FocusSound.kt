package io.github.arkmedess.estudy

import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioTrack
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.util.Log
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * Toca em laço o som de foco que o Rust gravou (i16 mono, 32 kHz, little-endian).
 *
 * O trecho fica inteiro no [AudioTrack] estático: o app não acorda o processador para alimentá-lo.
 */
class FocusSound : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private val audio by lazy { getSystemService(AudioManager::class.java) }
    private var track: AudioTrack? = null
    private var loaded = ""
    private var volume = 0f
    private var duck = 1f
    private var gain = 0f

    private val attributes = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_MEDIA)
        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
        .build()

    private val onFocus = AudioManager.OnAudioFocusChangeListener { change ->
        when (change) {
            AudioManager.AUDIOFOCUS_LOSS -> stop()
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                handler.removeCallbacksAndMessages(null)
                gain = 0f
                track?.pause()
            }
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> {
                duck = DUCKED
                ramp(volume * duck)
            }
            AudioManager.AUDIOFOCUS_GAIN -> {
                duck = 1f
                track?.play()
                ramp(volume)
            }
        }
    }

    private val focus by lazy {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return@lazy null
        AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(attributes)
            .setOnAudioFocusChangeListener(onFocus, handler)
            .build()
    }

    /** O fone saiu: o som não pode passar para o alto-falante. */
    private val noisy = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = stop()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        val filter = IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            registerReceiver(noisy, filter, RECEIVER_NOT_EXPORTED)
        } else {
            registerReceiver(noisy, filter)
        }
        current = this
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        handler.removeCallbacksAndMessages(null)
        // O `startForeground` vem antes de tudo: desistir sem ele derruba o app.
        val started = runCatching { show() && wanted && play(intent!!) }
        if (started.getOrDefault(false)) return START_NOT_STICKY
        started.exceptionOrNull()?.let { Log.w(TAG, "som de foco não começou", it) }
        wanted = false
        quit()
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        unregisterReceiver(noisy)
        release()
        current = null
        super.onDestroy()
    }

    private fun show(): Boolean {
        val notice = FocusAlert.notice(this)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val type = ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
            startForeground(FocusAlert.NOTICE, notice, type)
        } else {
            startForeground(FocusAlert.NOTICE, notice)
        }
        return true
    }

    private fun play(intent: Intent): Boolean {
        val file = File(intent.getStringExtra("path")!!)
        val key = "${file.path}:${file.lastModified()}:${file.length()}"
        if (key != loaded) {
            release()
            track = load(file)
            loaded = key
        }
        val fraction = intent.getIntExtra("volume", 0).coerceIn(0, 100) / 100f
        // O ouvido percebe volume em razão: ao quadrado, metade soa como metade.
        volume = fraction * fraction
        duck = 1f
        if (!requestFocus()) return false
        track!!.setVolume(gain)
        track!!.play()
        ramp(volume)
        return true
    }

    private fun load(file: File): AudioTrack {
        val bytes = file.readBytes()
        val samples = ShortArray(bytes.size / 2)
        ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer().get(samples)
        val format = AudioFormat.Builder()
            .setSampleRate(RATE)
            .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
            .setChannelMask(AudioFormat.CHANNEL_OUT_MONO)
            .build()
        val loop = AudioTrack.Builder()
            .setAudioAttributes(attributes)
            .setAudioFormat(format)
            .setTransferMode(AudioTrack.MODE_STATIC)
            .setBufferSizeInBytes(samples.size * 2)
            .build()
        val ready = loop.write(samples, 0, samples.size) == samples.size &&
            loop.setLoopPoints(0, samples.size, -1) == AudioTrack.SUCCESS
        if (!ready) {
            loop.release()
            error("o Android recusou o trecho em laço")
        }
        return loop
    }

    private fun requestFocus(): Boolean {
        val answer = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            audio.requestAudioFocus(focus!!)
        } else {
            @Suppress("DEPRECATION")
            audio.requestAudioFocus(onFocus, AudioManager.STREAM_MUSIC, AudioManager.AUDIOFOCUS_GAIN)
        }
        return answer == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
    }

    private fun abandonFocus() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            audio.abandonAudioFocusRequest(focus!!)
        } else {
            @Suppress("DEPRECATION")
            audio.abandonAudioFocus(onFocus)
        }
    }

    /** Leva o volume até `target` em passos curtos, para não estalar. */
    private fun ramp(target: Float, then: () -> Unit = {}) {
        handler.removeCallbacksAndMessages(null)
        val step = (target - gain) / STEPS
        var left = STEPS
        fun next() {
            left -= 1
            gain = if (left == 0) target else gain + step
            track?.setVolume(gain)
            if (left == 0) then() else handler.postDelayed(::next, RAMP_MS / STEPS)
        }
        next()
    }

    /** Some o som e só então sai do primeiro plano: fora dele o Android pode calar o áudio. */
    private fun quit() = ramp(0f) {
        release()
        abandonFocus()
        val keep = FocusAlert.keepsNotice(this)
        stopForeground(if (keep) STOP_FOREGROUND_DETACH else STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun release() {
        track?.release()
        track = null
        loaded = ""
        gain = 0f
    }

    companion object {
        private const val TAG = "FocusSound"
        private const val RATE = 32_000
        private const val RAMP_MS = 600L
        private const val STEPS = 20
        private const val DUCKED = 0.2f

        private var current: FocusSound? = null

        /** Falso entre o pedido de parar e o próximo de tocar, mesmo antes de o serviço nascer. */
        private var wanted = false

        val playing get() = wanted

        fun play(context: Context, path: String, volume: Int) {
            val intent = Intent(context, FocusSound::class.java)
                .putExtra("path", path)
                .putExtra("volume", volume)
            wanted = true
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
            } catch (refused: IllegalStateException) {
                // Pedido feito com o app fora da tela: o estudo segue sem som.
                wanted = false
                Log.w(TAG, "o Android recusou o serviço de som", refused)
            }
        }

        /** Não usa `stopService`: antes do `startForeground`, ele derrubaria o app. */
        fun stop() {
            wanted = false
            current?.quit()
        }
    }
}
