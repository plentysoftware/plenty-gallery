package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.SurfaceTexture
import android.media.MediaMetadataRetriever
import android.view.Gravity
import android.view.Surface
import android.view.TextureView
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.common.VideoSize
import androidx.media3.exoplayer.ExoPlayer
import org.plentysoftware.gallery.R
import org.plentysoftware.ui.PlentyUi
import java.io.File
import java.io.RandomAccessFile
import java.util.concurrent.ConcurrentHashMap

/**
 * Live photos (motion photos): a photo with a few seconds of video kept with it.
 *
 * - Pixel and other Android phones (Google's "Motion Photo", and the older "MicroVideo") and Samsung phones keep the
 *   video inside the photo's own file, after the picture. Where it starts is in the photo's XMP (an offset from the
 *   end, or the video's length), or for Samsung after a "MotionPhoto_Data" marker; failing those, the first MP4 box
 *   ("ftyp") after the picture.
 * - iPhones keep it beside the photo: IMG_1234.HEIC (or .JPG) and IMG_1234.MOV in the same folder.
 *
 * The video is played straight from the photo: it's copied to the app's cache (never into your folders) the first
 * time, and the cache is cleared by Android when space runs low.
 */
object Motion {
    /** Where the video is: inside the photo from [start] to [end], or in a file of its own ([pair]). */
    data class Clip(val photo: String, val start: Long = 0, val end: Long = 0, val pair: String? = null)

    private val found = ConcurrentHashMap<String, Any>()
    private val clips = ConcurrentHashMap<String, Boolean>()
    private const val NONE = "none"

    /** Photos that can carry a video inside them. */
    private fun canHold(path: String) = path.substringAfterLast('.').lowercase() in setOf("jpg", "jpeg", "heic", "heif", "hif", "avif")

    /** The MOV an iPhone keeps beside its photo, if it's there. */
    fun pairOf(path: String): File? {
        val f = File(path)
        if (!canHold(path) && !path.endsWith(".png", true)) return null
        val base = f.nameWithoutExtension
        val dir = f.parentFile ?: return null
        for (ext in listOf("MOV", "mov", "Mov")) {
            val m = File(dir, "$base.$ext")
            if (m.exists() && m.length() in 1..60_000_000L) return m
        }
        return null
    }

    /** The photo an iPhone video belongs to (IMG_1234.MOV beside IMG_1234.HEIC), so the grid shows them as one. */
    fun photoOf(videoPath: String): File? {
        if (!videoPath.endsWith(".mov", true)) return null
        val f = File(videoPath)
        val dir = f.parentFile ?: return null
        val base = f.nameWithoutExtension
        for (ext in listOf("HEIC", "heic", "JPG", "jpg", "JPEG", "jpeg")) {
            val p = File(dir, "$base.$ext")
            if (p.exists()) return p
        }
        return null
    }

    /** The live part of a photo, or null if it's a plain photo. Remembered per file (and when it last changed). */
    fun find(path: String): Clip? {
        if (path.startsWith("content://")) return null
        val f = File(path)
        val key = path + ":" + f.lastModified() + ":" + f.length()
        found[key]?.let { return it as? Clip }
        val clip = try {
            pairOf(path)?.let { Clip(path, pair = it.path) } ?: if (canHold(path)) inside(f) else null
        } catch (_: Exception) {
            null
        }
        found[key] = clip ?: NONE
        return clip
    }

    /** A video kept inside the photo's file, after the picture. */
    fun inside(f: File): Clip? {
        val size = f.length()
        if (size < 1024 || size > 200_000_000L) return null
        RandomAccessFile(f, "r").use { raf ->
            // the XMP is near the start
            val headLen = minOf(size, 256 * 1024L).toInt()
            val head = ByteArray(headLen)
            raf.readFully(head)
            val xmp = String(head, Charsets.ISO_8859_1)
            val says = xmp.contains("MotionPhoto") || xmp.contains("MicroVideo")
            fromXmp(xmp, size)?.let { start -> if (isMp4At(raf, start, size)) return Clip(f.path, start, size) }
            // Samsung: the video follows a "MotionPhoto_Data" marker near the end
            find(raf, size, "MotionPhoto_Data".toByteArray(), from = maxOf(0L, size - 64L * 1024 * 1024))?.let { at ->
                val start = at + "MotionPhoto_Data".length
                if (isMp4At(raf, start, size)) return Clip(f.path, start, size)
            }
            // failing those, the first MP4 after the picture (only if the photo says it's a motion photo)
            if (says) firstMp4(raf, size)?.let { start -> return Clip(f.path, start, size) }
        }
        return null
    }

    /** Where the video starts, from Google's XMP: MicroVideoOffset (bytes from the end) or the video item's Length. */
    fun fromXmp(xmp: String, size: Long): Long? {
        Regex("MicroVideoOffset\\s*=\\s*\"(\\d+)\"").find(xmp)?.groupValues?.get(1)?.toLongOrNull()?.let { off ->
            if (off in 1 until size) return size - off
        }
        Regex("<GCamera:MicroVideoOffset>(\\d+)<").find(xmp)?.groupValues?.get(1)?.toLongOrNull()?.let { off ->
            if (off in 1 until size) return size - off
        }
        // Container:Directory: the item whose Semantic is MotionPhoto, with its Length (and any Padding)
        val items = Regex("<Container:Item\\b[^>]*>|<rdf:li\\b[^>]*Item:Semantic[^>]*>").findAll(xmp).map { it.value }.toList()
        for (item in items) {
            if (!item.contains("Semantic=\"MotionPhoto\"")) continue
            val len = Regex("Item:Length=\"(\\d+)\"").find(item)?.groupValues?.get(1)?.toLongOrNull() ?: continue
            val pad = Regex("Item:Padding=\"(\\d+)\"").find(item)?.groupValues?.get(1)?.toLongOrNull() ?: 0L
            val start = size - len - pad
            if (start in 1 until size) return start
        }
        return null
    }

    private val VIDEO_BRANDS = setOf("isom", "iso2", "iso4", "iso5", "iso6", "mp41", "mp42", "mp4v", "avc1", "qt  ", "3gp4", "3gp5", "3gp6", "3g2a", "M4V ", "MSNV", "dash", "hvc1")

    /** Is there an MP4's first box ("....ftypXXXX" with a video brand) at [at]? */
    private fun isMp4At(raf: RandomAccessFile, at: Long, size: Long): Boolean {
        if (at < 0 || at + 12 > size) return false
        val b = ByteArray(12)
        raf.seek(at)
        raf.readFully(b)
        return isMp4Head(b, 0)
    }

    fun isMp4Head(b: ByteArray, i: Int): Boolean {
        if (i + 12 > b.size) return false
        val boxLen = ((b[i].toInt() and 0xFF) shl 24) or ((b[i + 1].toInt() and 0xFF) shl 16) or ((b[i + 2].toInt() and 0xFF) shl 8) or (b[i + 3].toInt() and 0xFF)
        if (boxLen < 8 || boxLen > 512) return false
        if (b[i + 4] != 'f'.code.toByte() || b[i + 5] != 't'.code.toByte() || b[i + 6] != 'y'.code.toByte() || b[i + 7] != 'p'.code.toByte()) return false
        return String(b, i + 8, 4, Charsets.ISO_8859_1) in VIDEO_BRANDS
    }

    /** The first MP4 after the start of the file (a HEIC's own "ftyp heic" at the very start doesn't count). */
    private fun firstMp4(raf: RandomAccessFile, size: Long): Long? {
        val chunk = 1 shl 20
        val buf = ByteArray(chunk + 16)
        var pos = 16L
        while (pos < size) {
            raf.seek(pos)
            val n = raf.read(buf, 0, minOf(buf.size.toLong(), size - pos).toInt())
            if (n <= 12) break
            for (i in 0..n - 12) {
                if (buf[i + 4] == 'f'.code.toByte() && isMp4Head(buf, i)) return pos + i
            }
            pos += chunk
        }
        return null
    }

    private fun find(raf: RandomAccessFile, size: Long, what: ByteArray, from: Long): Long? {
        val chunk = 1 shl 20
        val buf = ByteArray(chunk + what.size)
        var pos = from
        while (pos < size) {
            raf.seek(pos)
            val n = raf.read(buf, 0, minOf(buf.size.toLong(), size - pos).toInt())
            if (n < what.size) break
            outer@ for (i in 0..n - what.size) {
                for (j in what.indices) if (buf[i + j] != what[j]) continue@outer
                return pos + i
            }
            pos += chunk
        }
        return null
    }

    /** The clip as a file a player can open: the iPhone's MOV, or the part of the photo copied into the cache. */
    fun file(context: Context, clip: Clip): File? {
        clip.pair?.let { return File(it) }
        val src = File(clip.photo)
        val dir = File(context.cacheDir, "motion").apply { mkdirs() }
        val out = File(dir, "${(clip.photo + src.lastModified()).hashCode().toUInt()}.mp4")
        if (out.exists() && out.length() == clip.end - clip.start) return out
        return try {
            RandomAccessFile(src, "r").use { raf ->
                raf.seek(clip.start)
                val tmp = File(dir, out.name + ".part")
                tmp.outputStream().use { o ->
                    val buf = ByteArray(64 * 1024)
                    var left = clip.end - clip.start
                    while (left > 0) {
                        val n = raf.read(buf, 0, minOf(buf.size.toLong(), left).toInt())
                        if (n <= 0) break
                        o.write(buf, 0, n)
                        left -= n
                    }
                }
                tmp.renameTo(out)
            }
            // keep the cache small: the 40 newest
            dir.listFiles()?.sortedByDescending { it.lastModified() }?.drop(40)?.forEach { it.delete() }
            out
        } catch (_: Exception) {
            null
        }
    }

    /** A short clip with no sound (a "GIF" saved as a video). */
    fun isSilentClip(context: Context, path: String): Boolean {
        clips[path]?.let { return it }
        val r = MediaMetadataRetriever()
        val result = try {
            if (path.startsWith("content://")) r.setDataSource(context, android.net.Uri.parse(path)) else r.setDataSource(path)
            val ms = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L
            val audio = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_HAS_AUDIO) == "yes"
            Formats.isClip(ms, audio)
        } catch (_: Exception) {
            false
        } finally {
            try {
                r.release()
            } catch (_: Exception) {
            }
        }
        clips[path] = result
        return result
    }
}

/**
 * The "Live" button on a live photo, and the video it plays over the photo. It plays once (with no sound) when you
 * open the photo, if Settings › Videos and live photos says so, and again whenever you tap Live (with sound).
 */
@SuppressLint("ViewConstructor")
class MotionOverlay(context: Context, private val photoPath: String) : FrameLayout(context) {
    private val texture = TextureView(context)
    private val pill: LinearLayout
    private var player: ExoPlayer? = null
    private var clip: Motion.Clip? = null
    private var surface: Surface? = null
    private var videoW = 0
    private var videoH = 0
    private var autoPlayed = false
    var visibleNow = false
        set(v) {
            field = v
            if (v) maybeAutoPlay() else stop()
        }

    init {
        isClickable = false
        texture.alpha = 0f
        texture.isClickable = false
        addView(texture, LayoutParams(1, 1, Gravity.CENTER))
        pill = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = PlentyUi.rounded(context, 0xCC000000.toInt(), 18)
            setPadding(PlentyUi.dp(context, 12), PlentyUi.dp(context, 6), PlentyUi.dp(context, 14), PlentyUi.dp(context, 6))
            minimumHeight = PlentyUi.dp(context, 48)
            addView(ImageView(context).apply {
                setImageResource(R.drawable.pg_ic_live)
                imageTintList = android.content.res.ColorStateList.valueOf(0xFFFFFFFF.toInt())
            }, LinearLayout.LayoutParams(PlentyUi.dp(context, 20), PlentyUi.dp(context, 20)))
            addView(TextView(context).apply {
                text = context.getString(R.string.pg_live)
                setTextColor(0xFFFFFFFF.toInt())
                textSize = 14f
                setTypeface(typeface, android.graphics.Typeface.BOLD)
                setPadding(PlentyUi.dp(context, 6), 0, 0, 0)
            })
            contentDescription = context.getString(R.string.pg_live_play)
            isClickable = true
            isFocusable = true
            visibility = View.GONE
            setOnClickListener { play(sound = true) }
        }
        val top = PlentyUi.dp(context, 64) + statusBar(context)
        addView(pill, LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = top })
        texture.surfaceTextureListener = object : TextureView.SurfaceTextureListener {
            override fun onSurfaceTextureAvailable(st: SurfaceTexture, w: Int, h: Int) {
                surface = Surface(st)
                player?.setVideoSurface(surface)
            }

            override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, w: Int, h: Int) {}
            override fun onSurfaceTextureDestroyed(st: SurfaceTexture): Boolean {
                player?.clearVideoSurface()
                surface?.release()
                surface = null
                return true
            }

            override fun onSurfaceTextureUpdated(st: SurfaceTexture) {}
        }
        org.fossify.commons.helpers.ensureBackgroundThread {
            val c = Motion.find(photoPath)
            post {
                clip = c
                if (c != null) {
                    pill.visibility = View.VISIBLE
                    maybeAutoPlay()
                }
            }
        }
    }

    private fun statusBar(c: Context): Int {
        val id = c.resources.getIdentifier("status_bar_height", "dimen", "android")
        return if (id > 0) c.resources.getDimensionPixelSize(id) else 0
    }

    /** In full screen the Live button goes too. */
    fun setFullscreen(on: Boolean) {
        if (clip != null) pill.animate().alpha(if (on) 0f else 1f).start()
        pill.isClickable = !on
    }

    private fun maybeAutoPlay() {
        if (visibleNow && clip != null && !autoPlayed && PlentyPrefs(context).livePhotos) {
            autoPlayed = true
            play(sound = false)
        }
    }

    fun play(sound: Boolean) {
        val c = clip ?: return
        org.fossify.commons.helpers.ensureBackgroundThread {
            val f = Motion.file(context, c) ?: return@ensureBackgroundThread
            post {
                if (!visibleNow && sound.not()) return@post
                stop()
                val p = ExoPlayer.Builder(context, Formats.renderers(context)).build()
                player = p
                p.volume = if (sound) 1f else 0f
                p.setMediaItem(MediaItem.fromUri(android.net.Uri.fromFile(f)))
                surface?.let { p.setVideoSurface(it) }
                p.addListener(object : Player.Listener {
                    override fun onVideoSizeChanged(size: VideoSize) {
                        videoW = size.width
                        videoH = (size.height / size.pixelWidthHeightRatio).toInt()
                        fit()
                    }

                    override fun onRenderedFirstFrame() {
                        texture.animate().alpha(1f).setDuration(120).start()
                    }

                    override fun onPlaybackStateChanged(state: Int) {
                        if (state == Player.STATE_ENDED) stop()
                    }

                    override fun onPlayerError(error: androidx.media3.common.PlaybackException) {
                        stop()
                    }
                })
                p.prepare()
                p.playWhenReady = true
            }
        }
    }

    fun stop() {
        texture.animate().alpha(0f).setDuration(150).start()
        player?.let {
            it.clearVideoSurface()
            it.release()
        }
        player = null
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        fit()
    }

    /** The video fitted into the screen the way the photo is. */
    private fun fit() {
        if (videoW <= 0 || videoH <= 0 || width == 0 || height == 0) return
        val scale = minOf(width / videoW.toFloat(), height / videoH.toFloat())
        texture.layoutParams = LayoutParams((videoW * scale).toInt(), (videoH * scale).toInt(), Gravity.CENTER)
    }

    override fun onDetachedFromWindow() {
        super.onDetachedFromWindow()
        stop()
    }
}
