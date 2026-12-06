package org.plentysoftware.gallery.plenty

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.extensions.config
import org.plentysoftware.gallery.extensions.getFavoritePaths
import org.plentysoftware.gallery.extensions.updateFavorite
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.zip.ZipInputStream

/**
 * Settings › Your data, Move your data and phone-to-phone sending. Your photos stay where they are on the phone (Plenty
 * Gallery shows what's in your folders), so "everything" here is Plenty Gallery's own: favourites, hidden and excluded
 * folders and its settings. Photos sent from another phone arrive as a .zip and go into Pictures/Plenty Gallery/Received.
 */
object GalleryData : PlentyDataSource {
    override val appName = "Plenty Gallery"
    override val kind = "gallery"

    override fun export(context: Context): PlentyExport {
        val c = context.config
        val p = PlentyPrefs(context)
        val o = JSONObject()
            .put("app", "gallery").put("version", 1)
            .put("favourites", JSONArray(context.getFavoritePaths()))
            .put("excluded", JSONArray(c.excludedFolders.toList()))
            .put("included", JSONArray(c.includedFolders.toList()))
            .put("settings", JSONObject().put("columns", p.columns).put("editCopy", p.editCopy).put("memories", p.memories).put("stripLocation", p.stripLocation)
                .put("useRecycleBin", c.useRecycleBin))
        val name = "plenty-gallery-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json"
        return PlentyExport(name, "application/json", o.toString(2).toByteArray())
    }

    /** Export everything's card: how many favourites and left-out folders go (the photos themselves never do). */
    override fun partLine(context: Context, part: String): String? = try {
        val fav = context.getFavoritePaths().size
        val out = context.config.excludedFolders.size
        listOf(
            context.resources.getQuantityString(R.plurals.pg_n_favourites, fav, fav),
            context.resources.getQuantityString(R.plurals.pg_n_left_out_folders, out, out),
        ).joinToString(", ")
    } catch (_: Exception) {
        null
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String = importStream(context, bytes.inputStream())

    override fun importFile(context: Context, file: File, name: String?): String = file.inputStream().use { importStream(context, it) }

    private fun importStream(context: Context, input: java.io.InputStream): String {
        val b = java.io.BufferedInputStream(input)
        b.mark(4)
        val zip = b.read() == 'P'.code && b.read() == 'K'.code
        b.reset()
        return if (zip) photos(context, b) else settings(context, b)
    }

    /** Photos from another phone: every picture and video in the .zip, into Pictures/Plenty Gallery/Received. */
    private fun photos(context: Context, input: java.io.InputStream): String {
        var saved = 0
        ZipInputStream(input).use { z ->
            var count = 0
            while (true) {
                val e = z.nextEntry ?: break
                if (e.isDirectory || ++count > 5000) continue
                val name = e.name.substringAfterLast('/').substringAfterLast('\\')
                if (name.isEmpty() || name.startsWith(".") || !Saver.isMedia(name)) continue
                if (Saver.save(context, NoClose(z), name, context.getString(R.string.pg_received_album)) != null) saved++
            }
        }
        if (saved == 0) throw IllegalArgumentException(context.getString(R.string.pg_import_nothing))
        return context.resources.getQuantityString(R.plurals.pg_received_n, saved, saved)
    }

    private fun settings(context: Context, input: java.io.InputStream): String {
        val text = input.readBytes().toString(Charsets.UTF_8)
        val o = try {
            JSONObject(text)
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.pg_import_not_gallery))
        }
        if (o.optString("app") != "gallery") throw IllegalArgumentException(context.getString(R.string.pg_import_not_gallery))
        var n = 0
        o.optJSONArray("favourites")?.let { a ->
            for (i in 0 until minOf(a.length(), 100_000)) {
                val p = a.optString(i)
                if (p.startsWith("/") && File(p).exists()) {
                    context.updateFavorite(p, true)
                    n++
                }
            }
        }
        val c = context.config
        o.optJSONArray("excluded")?.let { a -> c.addExcludedFolders((0 until a.length()).map { a.optString(it) }.filter { it.startsWith("/") }.toSet()) }
        o.optJSONArray("included")?.let { a -> c.addIncludedFolders((0 until a.length()).map { a.optString(it) }.filter { it.startsWith("/") }.toSet()) }
        o.optJSONObject("settings")?.let { s ->
            val p = PlentyPrefs(context)
            if (s.has("columns")) p.columns = s.optInt("columns", 4)
            if (s.has("editCopy")) p.editCopy = s.optBoolean("editCopy", true)
            if (s.has("memories")) p.memories = s.optBoolean("memories", true)
            if (s.has("stripLocation")) p.stripLocation = s.optBoolean("stripLocation", true)
            if (s.has("useRecycleBin")) c.useRecycleBin = s.optBoolean("useRecycleBin", true)
        }
        return context.resources.getQuantityString(R.plurals.pg_imported_favourites, n, n)
    }

    /** The zip's current entry, which the saver mustn't close. */
    private class NoClose(private val inner: java.io.InputStream) : java.io.InputStream() {
        override fun read() = inner.read()
        override fun read(b: ByteArray, off: Int, len: Int) = inner.read(b, off, len)
        override fun close() {}
    }
}
