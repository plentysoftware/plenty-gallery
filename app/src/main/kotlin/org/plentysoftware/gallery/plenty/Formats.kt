package org.plentysoftware.gallery.plenty

import android.content.Context
import androidx.media3.exoplayer.DefaultRenderersFactory
import androidx.media3.exoplayer.RenderersFactory
import io.github.anilbeesetti.nextlib.media3ext.ffdecoder.NextRenderersFactory
import org.fossify.commons.helpers.photoExtensions
import org.fossify.commons.helpers.rawExtensions
import org.fossify.commons.helpers.videoExtensions

/**
 * Which files Plenty Gallery shows and plays. On top of the list every Plenty app shares, it shows more video
 * containers (camcorder .mts/.m2ts, .mpg, .flv, .ogv) and more camera RAW files (Fujifilm, Pentax, Samsung, Nikon
 * Coolpix; Android draws their built-in preview). Videos play with the phone's own decoders first, then FFmpeg's
 * (H.264, HEVC, VP8, VP9 and AV1 video; AC-3, E-AC-3, DTS, TrueHD, FLAC, Opus, Vorbis, ALAC and more audio), so a
 * film from a camera or the internet plays even when the phone can't decode it itself.
 */
object Formats {
    /** Videos the shared list doesn't have yet (".ts" is left out: it's also a TypeScript file). */
    val extraVideo = arrayOf(".mts", ".m2ts", ".mpg", ".mpeg", ".m2v", ".flv", ".f4v", ".ogv", ".3g2", ".mpe", ".vob")

    /** Camera RAW files the shared list doesn't have yet. */
    val extraRaw = arrayOf(".raf", ".pef", ".srw", ".nrw", ".rwl", ".srf", ".sr2", ".erf", ".kdc", ".mrw", ".x3f", ".3fr", ".iiq")

    /** Still images the shared list doesn't have yet (Android draws these itself). */
    val extraPhoto = arrayOf(".jfif", ".jpe", ".heics", ".hif", ".ico", ".wbmp")

    val photo: Array<String> = photoExtensions + extraPhoto
    val video: Array<String> = videoExtensions + extraVideo
    val raw: Array<String> = rawExtensions + extraRaw

    fun isPhoto(path: String) = photo.any { path.endsWith(it, true) }
    fun isVideo(path: String) = video.any { path.endsWith(it, true) }
    fun isRaw(path: String) = raw.any { path.endsWith(it, true) }

    /**
     * The renderers every player in the app uses: the phone's decoders, and FFmpeg's when the phone has none for a
     * format (and as a fallback when the phone's decoder fails to start).
     */
    fun renderers(context: Context): RenderersFactory = NextRenderersFactory(context.applicationContext)
        .setExtensionRendererMode(DefaultRenderersFactory.EXTENSION_RENDERER_MODE_ON)
        .setEnableDecoderFallback(true)

    /**
     * A short clip with no sound is a GIF in all but name (most "GIFs" from keyboards and websites are really little
     * MP4 or WebM files): it plays on its own and loops, like a GIF would.
     */
    const val CLIP_MAX_MS = 30_000L

    fun isClip(durationMs: Long, hasAudio: Boolean) = !hasAudio && durationMs in 1..CLIP_MAX_MS
}
