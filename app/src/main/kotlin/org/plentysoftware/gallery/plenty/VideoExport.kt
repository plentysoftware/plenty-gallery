package org.plentysoftware.gallery.plenty

import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.os.Handler
import android.os.Looper
import androidx.media3.common.Effect
import androidx.media3.common.MediaItem
import androidx.media3.effect.BitmapOverlay
import androidx.media3.effect.OverlayEffect
import androidx.media3.effect.ScaleAndRotateTransformation
import androidx.media3.transformer.Composition
import androidx.media3.transformer.EditedMediaItem
import androidx.media3.transformer.Effects
import androidx.media3.transformer.ExportException
import androidx.media3.transformer.ExportResult
import androidx.media3.transformer.ProgressHolder
import androidx.media3.transformer.Transformer
import com.google.common.collect.ImmutableList
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.gallery.R
import java.io.File

/**
 * Makes the edited video with Media3 Transformer: the part kept, turned, with or without its sound, and the text laid
 * over every frame. It goes to the app's cache first, then beside the original (or Movies › Plenty Gallery › Edited if
 * that folder can't be written to). The original is never changed.
 */
class VideoExport(
    private val context: Context,
    private val path: String,
    private val edit: VideoEdit,
    private val textLayer: Bitmap?,
    private val onProgress: (Int) -> Unit,
    private val onDone: (String?, String?) -> Unit,
) {
    private val main = Handler(Looper.getMainLooper())
    private var transformer: Transformer? = null
    private var cancelled = false
    private val out = File(File(context.cacheDir, "export").apply { mkdirs() }, "edit-${System.currentTimeMillis()}.mp4")

    fun start() {
        val clip = MediaItem.ClippingConfiguration.Builder()
            .setStartPositionMs(edit.startMs.coerceAtLeast(0))
            .apply { if (edit.endMs > 0) setEndPositionMs(edit.endMs) }
            .build()
        val item = MediaItem.Builder().setUri(Uri.fromFile(File(path))).setClippingConfiguration(clip).build()
        val video = ArrayList<Effect>()
        // Media3 turns anticlockwise; a turn here is clockwise
        if (edit.turns % 4 != 0) video.add(ScaleAndRotateTransformation.Builder().setRotationDegrees(360f - 90f * (edit.turns % 4)).build())
        textLayer?.let { video.add(OverlayEffect(ImmutableList.of<androidx.media3.effect.TextureOverlay>(BitmapOverlay.createStaticBitmapOverlay(it)))) }
        val edited = EditedMediaItem.Builder(item)
            .setRemoveAudio(edit.mute)
            .setEffects(Effects(ImmutableList.of(), ImmutableList.copyOf(video)))
            .build()
        val t = Transformer.Builder(context)
            .addListener(object : Transformer.Listener {
                override fun onCompleted(composition: Composition, exportResult: ExportResult) = finished()
                override fun onError(composition: Composition, exportResult: ExportResult, exportException: ExportException) {
                    out.delete()
                    if (!cancelled) onDone(null, context.getString(R.string.pg_v_save_failed, exportException.errorCodeName))
                }
            })
            .build()
        transformer = t
        try {
            t.start(edited, out.path)
        } catch (e: Exception) {
            onDone(null, e.message ?: e.javaClass.simpleName)
            return
        }
        poll()
    }

    private fun poll() {
        val holder = ProgressHolder()
        main.postDelayed(object : Runnable {
            override fun run() {
                val t = transformer ?: return
                if (t.getProgress(holder) == Transformer.PROGRESS_STATE_AVAILABLE) onProgress(holder.progress.coerceIn(0, 100))
                if (transformer != null) main.postDelayed(this, 250)
            }
        }, 250)
    }

    fun cancel() {
        cancelled = true
        main.removeCallbacksAndMessages(null)
        try {
            transformer?.cancel()
        } catch (_: Exception) {
        }
        transformer = null
        out.delete()
        onDone(null, null)
    }

    /** Beside the original if the folder can be written to, otherwise Movies › Plenty Gallery › Edited. */
    private fun finished() {
        transformer = null
        main.removeCallbacksAndMessages(null)
        onProgress(100)
        ensureBackgroundThread {
            val src = File(path)
            val name = src.nameWithoutExtension + "_edited.mp4"
            val dir = src.parentFile
            val beside = dir?.takeIf { it.canWrite() }?.let { d ->
                var f = File(d, name)
                var n = 2
                while (f.exists()) f = File(d, name.removeSuffix(".mp4") + " ($n).mp4").also { n++ }
                try {
                    out.copyTo(f)
                    android.media.MediaScannerConnection.scanFile(context, arrayOf(f.path), arrayOf("video/mp4"), null)
                    f.path
                } catch (_: Exception) {
                    f.delete()
                    null
                }
            }
            val saved = beside ?: out.inputStream().use { Saver.save(context, it, name, context.getString(R.string.pg_edited_album)) }
            out.delete()
            onDone(saved, if (saved == null) context.getString(R.string.pg_v_save_nowhere) else null)
        }
    }
}
