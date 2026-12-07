package org.plentysoftware.gallery.parcels

import android.app.Activity
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import android.view.Gravity
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.TextView
import androidx.core.app.NotificationCompat
import org.fossify.commons.extensions.formatSize
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectClient
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.plenty.HomeActivity
import org.plentysoftware.gallery.plenty.PhotoShares
import org.plentysoftware.gallery.plenty.Saver
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.io.PipedInputStream
import java.io.PipedOutputStream
import java.util.zip.Deflater
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/**
 * Photos and videos sent through Plenty Connect as parcels, the way Plenty Files sends files: sealed on this phone so
 * only the other person's Plenty Gallery can open them (the server holds sealed bytes and a size, nothing else), sent
 * and picked up as a stream so a long video never has to fit in memory, and taken off the server the moment they're
 * saved (or after 7 days).
 *
 * One send is one parcel for each person: the photos and videos go into a zip (stored, not squeezed), which is
 * sealed once and handed to each person. People whose Plenty Gallery is older (no inbox key on the server) still get
 * the older family share ([PhotoShares]), so nothing stops working.
 */
object PhotoParcels {
    const val EXTRA_PICK_UP = "pick_up_parcels"
    private const val CHANNEL = "gallery_parcels"
    private const val PREFS = "plenty_gallery_parcel_notices"
    private const val CHECK_EVERY_MS = 5 * 60 * 1000L

    /** What happened: words for the person, and whether anything went wrong. */
    data class Outcome(val message: String, val problem: Boolean)

    /** A parcel for this phone that Plenty Gallery sent (the name says what's inside). */
    data class Incoming(val parcel: ParcelClient.Waiting, val counts: Pack.Counts)

    // ------------------------------------------------------------------ who can be sent sealed photos

    /** The people with a Plenty Gallery that can take parcels (by id), or null if the server can't do parcels. Background thread. */
    fun sealedPeople(c: Context): Map<String, ParcelClient.Person>? {
        if (!ParcelClient.joined(c)) return null
        return try {
            ParcelClient.checkServer(c)
            ParcelClient.people(c).filter { it.keys.isNotEmpty() }.associateBy { it.id }
        } catch (_: Exception) {
            null
        }
    }

    // ------------------------------------------------------------------ sending

    /**
     * Sends [paths] to [to] (people's ids; empty means everyone): sealed to the ones whose Plenty Gallery can take it, as
     * the older family share to the rest. Call away from the main thread. [say] gets what's happening, in words.
     */
    fun send(c: Context, paths: List<String>, to: List<String>, strip: Boolean, say: (String) -> Unit): Outcome {
        val client = Connect.client(c)
        if (!client.isJoined) return Outcome(c.getString(R.string.pg_share_not_joined), true)
        val everyone = PhotoShares.people(c)
        val wanted = if (to.isEmpty()) everyone.map { it.first } else to
        if (wanted.isEmpty()) return Outcome(c.getString(R.string.pg_share_nobody), true)
        val sealed = sealedPeople(c).orEmpty()
        val sealedTo = wanted.mapNotNull { sealed[it] }
        val plainTo = wanted.filter { it !in sealed }
        // nobody can take parcels: exactly what it was before
        if (sealedTo.isEmpty()) return plainShare(c, paths, to, strip, say)

        val parcel = sendSealed(c, paths, sealedTo, strip, say)
        if (plainTo.isEmpty()) return parcel
        val plain = plainShare(c, paths, plainTo, strip, say)
        return Outcome(parcel.message + "\n\n" + plain.message, parcel.problem || plain.problem)
    }

    private fun plainShare(c: Context, paths: List<String>, to: List<String>, strip: Boolean, say: (String) -> Unit): Outcome {
        val out = PhotoShares.send(c, paths, to, strip) { done, total -> say(c.getString(R.string.pg_sending_n, done, total)) }
        return if (out.problem != null) Outcome(out.problem, true)
        else Outcome(c.resources.getQuantityString(R.plurals.pg_sent_n, out.sent, out.sent), false)
    }

    private fun sendSealed(c: Context, paths: List<String>, to: List<ParcelClient.Person>, strip: Boolean, say: (String) -> Unit): Outcome {
        val files = paths.map { File(it) }.filter { it.exists() }
        if (files.isEmpty()) return Outcome(c.getString(R.string.pg_share_failed), true)
        val total = files.sumOf { it.length() }
        if (!Pack.fits(total, files.size)) return Outcome(c.getString(R.string.pg_parcel_too_big), true)
        if (!ParcelClient.roomFor(c, Pack.zipSizeFor(total, files.size))) {
            return Outcome(c.getString(R.string.pg_parcel_no_room_send, Parcel.sealedSize(Pack.zipSizeFor(total, files.size)).formatSize()), true)
        }
        val videos = files.count { Saver.mimeOf(it.name).startsWith("video/") }
        val name = Pack.name(files.size - videos, videos)
        val writer = ZipWriter(c, files, strip)
        val sealed = try {
            val s = ParcelClient.seal(c, { writer.open() }) { done ->
                say(c.getString(R.string.pg_parcel_sealing, (done * 100 / total.coerceAtLeast(1)).toInt().coerceIn(0, 100)))
            }
            try {
                // the zip must have been finished: if not, what was sealed is cut short
                writer.finish()
            } catch (e: Exception) {
                s.discard()
                throw e
            }
            s
        } catch (e: Exception) {
            writer.stop()
            return Outcome(describe(c, e), true)
        }
        try {
            val done = ArrayList<String>()
            val failed = ArrayList<String>()
            for (p in to) {
                try {
                    ParcelClient.deliver(c, sealed, name, p) { sent, size ->
                        say(c.getString(R.string.pg_parcel_sending_to, p.name, (sent * 100 / size.coerceAtLeast(1)).toInt().coerceIn(0, 100)))
                    }
                    done.add(p.name)
                } catch (e: Exception) {
                    failed.add(c.getString(R.string.pg_parcel_failed_for, p.name, describe(c, e)))
                    // an old server won't take any: no use asking again
                    if (e is ParcelClient.NeedsUpdate) break
                }
            }
            val sentLine = if (done.isEmpty()) null else c.getString(R.string.pg_parcel_sent, done.joinToString(", "))
            return Outcome((listOfNotNull(sentLine) + failed).joinToString("\n\n"), failed.isNotEmpty())
        } finally {
            sealed.discard()
        }
    }

    /**
     * The photos and videos as a zip, written into a pipe for the sealer to read as it goes: no zip is kept on the phone,
     * and the location is taken out of each photo (a copy) just before it's added if asked.
     */
    private class ZipWriter(private val c: Context, private val files: List<File>, private val strip: Boolean) {
        private var thread: Thread? = null
        private var pipeIn: PipedInputStream? = null

        @Volatile
        private var error: Exception? = null

        fun open(): InputStream {
            val input = PipedInputStream(1024 * 1024)
            val output = PipedOutputStream(input)
            pipeIn = input
            thread = Thread({
                try {
                    write(output)
                } catch (e: Exception) {
                    error = e
                } finally {
                    try {
                        output.close()
                    } catch (_: IOException) {
                    }
                }
            }, "parcel-zip").also { it.start() }
            return input
        }

        private fun write(out: OutputStream) {
            val used = HashSet<String>()
            ZipOutputStream(out.buffered(256 * 1024)).use { zip ->
                // photos and videos don't get smaller: nothing is squeezed, and nothing is changed
                zip.setLevel(Deflater.NO_COMPRESSION)
                for (src in files) {
                    val f = if (strip) Saver.withoutLocation(c, src) else src
                    try {
                        zip.putNextEntry(ZipEntry(Pack.entryName(src.name, used)).apply { time = src.lastModified() })
                        f.inputStream().use { it.copyTo(zip, 256 * 1024) }
                        zip.closeEntry()
                    } finally {
                        if (f != src) f.delete()
                    }
                }
            }
        }

        /** Sealing has read everything: if the zip couldn't be finished, what was sealed is cut short. */
        fun finish() {
            thread?.join(60_000)
            error?.let { throw it }
        }

        fun stop() {
            try {
                pipeIn?.close()
            } catch (_: IOException) {
            }
            thread?.join(10_000)
        }
    }

    private fun describe(c: Context, e: Throwable): String = when (e) {
        is ParcelClient.NeedsUpdate -> c.getString(R.string.pg_parcel_needs_update)
        is ParcelClient.Refused -> e.message ?: c.getString(R.string.pg_share_failed)
        is ParcelClient.NoRoom -> c.getString(R.string.pg_parcel_no_room, e.needed.formatSize())
        is ConnectClient.ConnectException -> e.message?.takeIf { it.isNotBlank() && !it.startsWith("The server answered") } ?: c.getString(R.string.pg_share_failed)
        is IOException -> c.getString(R.string.pg_parcel_cant_reach)
        // a damaged or changed parcel is refused while it's opened: nothing is saved
        else -> c.getString(R.string.pg_parcel_damaged)
    }

    // ------------------------------------------------------------------ what's waiting for this phone

    /** What Plenty Gallery people have sent this phone (other parcels, like Plenty Files', aren't this app's). Background thread. */
    fun waiting(c: Context): List<Incoming> {
        ParcelClient.checkServer(c)
        return ParcelClient.waiting(c).mapNotNull { w -> Pack.parse(w.name)?.let { Incoming(w, it) } }
    }

    fun counts(c: Context, n: Pack.Counts): String {
        val p = c.resources.getQuantityString(R.plurals.pg_n_photos, n.photos, n.photos)
        val v = c.resources.getQuantityString(R.plurals.pg_n_videos, n.videos, n.videos)
        return when {
            n.photos > 0 && n.videos > 0 -> c.getString(R.string.pg_parcel_counts, p, v)
            n.videos > 0 -> v
            else -> p
        }
    }

    /**
     * From the background sync: gives the server this phone's inbox key (so people can send to it), and tells the person
     * about anything new waiting. Quiet when the server can't do parcels, and not more than every few minutes.
     */
    fun checkQuietly(app: Context, force: Boolean) {
        if (!ParcelClient.joined(app)) return
        val prefs = app.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val now = System.currentTimeMillis()
        if (!force && now - prefs.getLong("checked", 0) < CHECK_EVERY_MS) return
        prefs.edit().putLong("checked", now).apply()
        tidyCache(app)
        try {
            ParcelClient.publishQuietly(app)
            val list = waiting(app)
            val told = prefs.getStringSet("told", emptySet()).orEmpty()
            val fresh = list.filter { it.parcel.id !in told }
            fresh.groupBy { it.parcel.fromName }.forEach { (from, items) -> notify(app, from, items) }
            // only the ones still waiting are remembered
            prefs.edit().putStringSet("told", list.map { it.parcel.id }.toSet()).apply()
        } catch (_: Exception) {
            // an older server, or offline: next time
        }
    }

    /** Left the server: nothing here is for the next one. */
    fun forget(c: Context) {
        ParcelClient.forget(c)
        c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().clear().apply()
    }

    /** Leftovers of a send or pickup that was cut short (the app was closed in the middle). */
    private fun tidyCache(c: Context) {
        val old = System.currentTimeMillis() - 24 * 3600_000L
        c.cacheDir.listFiles { f -> f.name.startsWith("parcel-out-") && f.lastModified() < old }?.forEach { it.delete() }
        File(c.cacheDir, "parcel-in").listFiles { f -> f.lastModified() < old }?.forEach { it.delete() }
    }

    fun channels(c: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        c.getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, c.getString(R.string.pg_parcel_channel), NotificationManager.IMPORTANCE_DEFAULT).apply {
                description = c.getString(R.string.pg_parcel_channel_desc)
            })
    }

    private fun notify(c: Context, from: String, items: List<Incoming>) {
        val nm = c.getSystemService(NotificationManager::class.java) ?: return
        if (Build.VERSION.SDK_INT >= 33 && !nm.areNotificationsEnabled()) return
        val all = Pack.Counts(items.sumOf { it.counts.photos }, items.sumOf { it.counts.videos })
        val open = PendingIntent.getActivity(c, 9, Intent(c, HomeActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP).putExtra(EXTRA_PICK_UP, true), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        try {
            nm.notify(("parcel:$from").hashCode(), NotificationCompat.Builder(c, CHANNEL)
                .setSmallIcon(R.drawable.pg_ic_photos)
                .setContentTitle(c.getString(R.string.pg_parcel_notice_title, from, counts(c, all)))
                .setContentText(c.getString(R.string.pg_parcel_notice_text, items.sumOf { it.parcel.size }.formatSize()))
                .setContentIntent(open)
                .setAutoCancel(true)
                .build())
        } catch (_: SecurityException) {
        }
    }

    // ------------------------------------------------------------------ picking up

    /** Shows what's waiting and lets the person save or turn each one down. */
    fun pickUp(a: Activity) {
        val (wait, _) = busy(a, a.getString(R.string.pg_parcel_loading))
        ensureBackgroundThread {
            val result = try {
                Result.success(waiting(a))
            } catch (e: Exception) {
                Result.failure(e)
            }
            a.runOnUiThread {
                wait.dismiss()
                result.onFailure { e -> PlentyDialogs.show(a, a.getString(R.string.pg_parcel_waiting_title), describe(a, e), a.getString(org.fossify.commons.R.string.ok), {}) }
                result.onSuccess { list ->
                    if (list.isEmpty()) {
                        PlentyDialogs.show(a, a.getString(R.string.pg_parcel_waiting_title), a.getString(R.string.pg_parcel_nothing), a.getString(org.fossify.commons.R.string.ok), {})
                        return@onSuccess
                    }
                    PlentyDialogs.choose(a, a.getString(R.string.pg_parcel_waiting_title), null, list.map { i ->
                        PlentyChoice(a.getString(R.string.pg_parcel_from, i.parcel.fromName), a.getString(R.string.pg_parcel_row_info, counts(a, i.counts), i.parcel.size.formatSize())) { ask(a, i) }
                    })
                }
            }
        }
    }

    private fun ask(a: Activity, i: Incoming) {
        PlentyDialogs.show(a, a.getString(R.string.pg_parcel_from, i.parcel.fromName),
            a.getString(R.string.pg_parcel_ask, counts(a, i.counts), i.parcel.size.formatSize(), Saver.safe(i.parcel.fromName, "Received")),
            a.getString(R.string.pg_parcel_save), { save(a, i) }, a.getString(R.string.pg_parcel_turn_down), { turnDown(a, i) })
    }

    private fun turnDown(a: Activity, i: Incoming) {
        ensureBackgroundThread {
            try {
                ParcelClient.decline(a, i.parcel)
            } catch (_: Exception) {
            }
        }
    }

    private fun save(a: Activity, i: Incoming) {
        val (wait, label) = busy(a, a.getString(R.string.pg_parcel_receiving))
        val dest = File(File(a.cacheDir, "parcel-in").apply { mkdirs() }, "in-${System.nanoTime()}.zip")
        ensureBackgroundThread {
            var shown = -1
            val result = try {
                ParcelClient.receiveTo(a, i.parcel, dest) { got, size ->
                    val pct = if (size > 0) (got * 100 / size).toInt().coerceIn(0, 100) else 0
                    // only when the number changes (the download reports every few KB)
                    if (pct != shown) {
                        shown = pct
                        a.runOnUiThread { label.text = a.getString(R.string.pg_parcel_receiving_pct, pct) }
                    }
                }
                a.runOnUiThread { label.text = a.getString(R.string.pg_parcel_unpacking) }
                val saved = unpack(a, dest, i.parcel.fromName)
                if (saved.total == 0) throw IOException("nothing could be saved")
                ParcelClient.finish(a, i.parcel)
                Result.success(saved)
            } catch (e: Exception) {
                Result.failure(e)
            } finally {
                dest.delete()
            }
            a.runOnUiThread {
                wait.dismiss()
                result.onFailure { e ->
                    PlentyDialogs.show(a, a.getString(R.string.pg_parcel_from, i.parcel.fromName), a.getString(R.string.pg_parcel_receive_failed) + "\n\n" + describe(a, e), a.getString(org.fossify.commons.R.string.ok), {})
                }
                result.onSuccess { n ->
                    PlentyDialogs.show(a, a.getString(R.string.pg_parcel_saved_title), a.getString(R.string.pg_parcel_saved, counts(a, n), Saver.safe(i.parcel.fromName, "Received")), a.getString(org.fossify.commons.R.string.ok), {})
                }
            }
        }
    }

    /** The photos and videos from a zip into Pictures › Plenty Gallery › [from]. Anything else in it, and any folder part of a name, is ignored. */
    fun unpack(c: Context, zip: File, from: String): Pack.Counts {
        var photos = 0
        var videos = 0
        val used = HashSet<String>()
        ZipInputStream(zip.inputStream().buffered(256 * 1024)).use { zin ->
            var entries = 0
            while (true) {
                val e = zin.nextEntry ?: break
                if (e.isDirectory) continue
                if (++entries > Pack.MAX_FILES) break
                val name = Pack.entryName(e.name, used)
                if (!Saver.isMedia(name)) continue
                // Saver copies what it's given and leaves the zip open for the next one
                if (Saver.save(c, zin, name, from) != null) {
                    if (Saver.mimeOf(name).startsWith("video/")) videos++ else photos++
                }
            }
        }
        return Pack.Counts(photos, videos)
    }

    private fun busy(a: Activity, text: String): Pair<androidx.appcompat.app.AlertDialog, TextView> {
        val label = PlentyUi.text(a, text).apply { setPadding(PlentyUi.dp(a, 16), 0, 0, 0) }
        val box = LinearLayout(a).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(PlentyUi.dp(a, 24), PlentyUi.dp(a, 20), PlentyUi.dp(a, 24), PlentyUi.dp(a, 20))
            addView(ProgressBar(a), LinearLayout.LayoutParams(PlentyUi.dp(a, 36), PlentyUi.dp(a, 36)))
            addView(label, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
        return PlentyAlertBuilder(a).setView(box).setCancelable(false).show() to label
    }
}
