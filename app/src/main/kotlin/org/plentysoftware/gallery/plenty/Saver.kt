package org.plentysoftware.gallery.plenty

import android.content.ContentValues
import android.content.Context
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.exifinterface.media.ExifInterface
import java.io.File
import java.io.InputStream

/** Photos and videos into the phone's own gallery folders (Pictures/Plenty Gallery/...), where every app sees them. */
object Saver {
    /** A name safe for a folder or a file. */
    fun safe(s: String, fallback: String): String = s.replace(Regex("[\\\\/:*?\"<>|\\x00-\\x1f]"), "_").trim().trimStart('.').take(80).ifEmpty { fallback }

    fun mimeOf(name: String): String = when (name.substringAfterLast('.', "").lowercase()) {
        "jpg", "jpeg" -> "image/jpeg"
        "png" -> "image/png"
        "webp" -> "image/webp"
        "gif" -> "image/gif"
        "heic", "heif" -> "image/heic"
        "avif" -> "image/avif"
        "dng" -> "image/x-adobe-dng"
        "mp4" -> "video/mp4"
        "mov" -> "video/quicktime"
        "webm" -> "video/webm"
        "3gp" -> "video/3gpp"
        "mkv" -> "video/x-matroska"
        "m4v" -> "video/x-m4v"
        "avi" -> "video/x-msvideo"
        "mpg", "mpeg", "mpe", "m2v", "vob" -> "video/mpeg"
        "mts", "m2ts" -> "video/mp2t"
        "flv", "f4v" -> "video/x-flv"
        "ogv" -> "video/ogg"
        "3g2" -> "video/3gpp2"
        "3gpp" -> "video/3gpp"
        "apng" -> "image/apng"
        "jxl" -> "image/jxl"
        "bmp" -> "image/bmp"
        "svg" -> "image/svg+xml"
        "heics", "hif" -> "image/heic"
        "jfif", "jpe" -> "image/jpeg"
        "arw", "cr2", "cr3", "nef", "nrw", "orf", "raf", "rw2", "pef", "srw" -> "image/x-raw"
        else -> "application/octet-stream"
    }

    fun isMedia(name: String) = mimeOf(name).let { it.startsWith("image/") || it.startsWith("video/") }

    /** Saves [input] as [name] in Pictures/Plenty Gallery/[album]. Returns where it went (a path, or null if it failed). */
    fun save(context: Context, input: InputStream, name: String, album: String): String? {
        val file = safe(name, "photo.jpg")
        val mime = mimeOf(file)
        val video = mime.startsWith("video/")
        val folder = "Plenty Gallery/" + safe(album, "Received")
        if (Build.VERSION.SDK_INT >= 29) {
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, file)
                put(MediaStore.MediaColumns.MIME_TYPE, mime)
                put(MediaStore.MediaColumns.RELATIVE_PATH, (if (video) Environment.DIRECTORY_MOVIES else Environment.DIRECTORY_PICTURES) + "/" + folder)
                put(MediaStore.MediaColumns.IS_PENDING, 1)
            }
            val collection = if (video) MediaStore.Video.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY) else MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
            val cr = context.contentResolver
            // Android refuses a kind it doesn't know (a camera RAW, say): then it fails here, not with a crash
            val uri = try {
                cr.insert(collection, values)
            } catch (_: Exception) {
                null
            } ?: return null
            try {
                cr.openOutputStream(uri)?.use { input.copyTo(it, 256 * 1024) } ?: throw java.io.IOException("no output")
                cr.update(uri, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
            } catch (e: Exception) {
                cr.delete(uri, null, null)
                return null
            }
            return pathOf(context, uri)
        }
        @Suppress("DEPRECATION")
        val dir = File(Environment.getExternalStoragePublicDirectory(if (video) Environment.DIRECTORY_MOVIES else Environment.DIRECTORY_PICTURES), folder).apply { mkdirs() }
        var out = File(dir, file)
        var n = 2
        while (out.exists()) out = File(dir, file.substringBeforeLast('.') + " ($n)." + file.substringAfterLast('.', "jpg")).also { n++ }
        return try {
            out.outputStream().use { input.copyTo(it, 256 * 1024) }
            MediaScannerConnection.scanFile(context, arrayOf(out.path), arrayOf(mime), null)
            out.path
        } catch (_: Exception) {
            out.delete()
            null
        }
    }

    private fun pathOf(context: Context, uri: Uri): String? = try {
        context.contentResolver.query(uri, arrayOf(MediaStore.MediaColumns.DATA), null, null, null)?.use { c ->
            if (c.moveToFirst()) c.getString(0) else null
        }
    } catch (_: Exception) {
        null
    }

    /**
     * A copy of a photo without where it was taken (GPS) in it, for sending. Videos and files that can't hold the
     * location are sent as they are. The picture itself is never changed or shrunk.
     */
    fun withoutLocation(context: Context, src: File): File {
        if (!mimeOf(src.name).startsWith("image/")) return src
        val out = File(File(context.cacheDir, "send").apply { mkdirs() }, src.name)
        src.copyTo(out, overwrite = true)
        try {
            val exif = ExifInterface(out.path)
            val gps = listOf(
                ExifInterface.TAG_GPS_LATITUDE, ExifInterface.TAG_GPS_LATITUDE_REF, ExifInterface.TAG_GPS_LONGITUDE, ExifInterface.TAG_GPS_LONGITUDE_REF,
                ExifInterface.TAG_GPS_ALTITUDE, ExifInterface.TAG_GPS_ALTITUDE_REF, ExifInterface.TAG_GPS_TIMESTAMP, ExifInterface.TAG_GPS_DATESTAMP,
                ExifInterface.TAG_GPS_PROCESSING_METHOD, ExifInterface.TAG_GPS_AREA_INFORMATION, ExifInterface.TAG_GPS_SPEED, ExifInterface.TAG_GPS_SPEED_REF,
                ExifInterface.TAG_GPS_IMG_DIRECTION, ExifInterface.TAG_GPS_IMG_DIRECTION_REF, ExifInterface.TAG_GPS_DEST_LATITUDE, ExifInterface.TAG_GPS_DEST_LONGITUDE,
                ExifInterface.TAG_GPS_DEST_BEARING, ExifInterface.TAG_GPS_TRACK, ExifInterface.TAG_GPS_VERSION_ID,
            )
            if (gps.any { exif.getAttribute(it) != null }) {
                gps.forEach { exif.setAttribute(it, null) }
                exif.saveAttributes()
            }
        } catch (_: Exception) {
            // a format ExifInterface can't write (or no EXIF at all): nothing to take out
        }
        return out
    }
}
