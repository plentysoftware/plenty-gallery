package org.plentysoftware.gallery.plenty

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectClient
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.gallery.R
import java.io.File
import java.util.UUID
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Sharing photos with your family through your own Plenty Connect server. Plenty Gallery never backs your photos up
 * there: only the ones you send, and only until everyone you sent them to has them.
 *
 * Sending: each photo goes up as it is (full quality, never shrunk; the location taken out if you choose), encrypted on
 * the way to your server and on its disk, then a "photoshares" record says who they're for. Receiving: a phone sees a
 * record for its person, downloads the photos into Pictures/Plenty Gallery/<who sent them>, and ticks itself off. Once
 * everyone has them (or after 30 days), the sender's phone deletes the record, and the server lets the files go.
 */
object PhotoShares {
    const val KIND = "photoshares"
    private const val PULL = "photoshares-v1"
    private const val KEEP_DAYS = 30L
    private const val CHANNEL = "gallery_received"
    private val running = AtomicBoolean(false)
    private val json = Json { ignoreUnknownKeys = true }

    /** Your own shares still on the server (id → what it says), kept between syncs. */
    private fun mineFile(c: Context) = File(c.filesDir, "photo_shares_mine.json")

    private fun loadMine(c: Context): MutableMap<String, JsonObject> = try {
        json.parseToJsonElement(mineFile(c).readText()).jsonObject.mapValues { it.value.jsonObject }.toMutableMap()
    } catch (_: Exception) {
        HashMap()
    }

    private fun saveMine(c: Context, m: Map<String, JsonObject>) {
        val f = mineFile(c)
        val tmp = File(f.parentFile, f.name + ".tmp")
        tmp.writeText(JsonObject(m).toString())
        tmp.renameTo(f)
    }

    data class Outcome(val sent: Int, val problem: String?)

    /** Who you can send to on the server (not you). */
    fun people(context: Context): List<Pair<String, String>> = org.plentysoftware.share.Sharing.people(context)

    /** Sends [paths] to [to] (people's ids; empty means everyone). Call away from the main thread. */
    fun send(context: Context, paths: List<String>, to: List<String>, stripLocation: Boolean, progress: (Int, Int) -> Unit): Outcome {
        val client = Connect.client(context)
        if (!client.isJoined) return Outcome(0, context.getString(R.string.pg_share_not_joined))
        val prefix = client.prefix ?: return Outcome(0, context.getString(R.string.pg_share_not_joined))
        val everyone = to.isEmpty()
        val recipients = if (everyone) people(context).map { it.first } else to
        if (recipients.isEmpty()) return Outcome(0, context.getString(R.string.pg_share_nobody))
        val files = ArrayList<JsonObject>()
        paths.forEachIndexed { i, p ->
            progress(i, paths.size)
            val src = File(p)
            if (!src.exists()) return@forEachIndexed
            val f = if (stripLocation) Saver.withoutLocation(context, src) else src
            val hash = try {
                client.uploadFile(f, Saver.mimeOf(f.name))
            } catch (e: ConnectClient.ConnectException) {
                return Outcome(0, e.message ?: context.getString(R.string.pg_share_failed))
            } finally {
                if (f != src) f.delete()
            }
            files.add(buildJsonObject {
                put("id", UUID.randomUUID().toString())
                put("name", src.name)
                put("mime", Saver.mimeOf(src.name))
                put("size", src.length())
                put("hash", hash)
                put("taken", src.lastModified())
            })
        }
        progress(paths.size, paths.size)
        if (files.isEmpty()) return Outcome(0, context.getString(R.string.pg_share_failed))
        val me = client.personName ?: ""
        val share = if (everyone) "household" else "people:" + recipients.joinToString(",") { "$it=edit" }
        val change = buildJsonObject {
            put("c", KIND)
            put("id", prefix + "ps-" + UUID.randomUUID().toString().take(18))
            put("base", 0)
            put("share", share)
            put("deleted", false)
            put("data", buildJsonObject {
                put("kind", "photos")
                put("name", context.resources.getQuantityString(R.plurals.pg_share_name, files.size, files.size, me))
                put("files", JsonArray(files))
                put("to", JsonArray(recipients.map { JsonPrimitive(it) }))
                put("got", JsonArray(emptyList()))
                put("sent", System.currentTimeMillis())
            })
        }
        val r = send(client, listOf(change)).firstOrNull()
        return if (r?.get("ok")?.jsonPrimitive?.booleanOrNull == true) Outcome(files.size, null)
        else Outcome(0, r?.get("error")?.jsonPrimitive?.contentOrNull ?: context.getString(R.string.pg_share_failed))
    }

    private fun send(client: ConnectClient, changes: List<JsonObject>): List<JsonObject> {
        val answer = client.call("POST", "/api/v1/sync", buildJsonObject {
            put("lastWins", true)
            put("changes", JsonArray(changes))
        }).jsonObject
        return (answer["results"] as? JsonArray).orEmpty().map { it.jsonObject }
    }

    /** Photos sent to you: brought in. Yours that everyone has: tidied away. Runs in the background. */
    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || !Connect.sends(app, KIND) || (!force && System.currentTimeMillis() - Connect.lastSync(app) < 5 * 60 * 1000L)) {
            done?.invoke(null)
            return
        }
        if (!running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        Thread {
            val problem = try {
                run(app, client)
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }.start()
    }

    private fun run(app: Context, client: ConnectClient) {
        val me = client.personId ?: return
        val myPrefix = client.prefix ?: return
        val names = client.people.toMap()
        val mine = loadMine(app)
        ConnectPull(app, client, PULL).pull(listOf(KIND)) { changes ->
            for (ch in changes) {
                val data = ch.data
                if (ch.deleted || data == null) {
                    mine.remove(ch.id)
                    continue
                }
                if (ch.owner == me) {
                    // yours (from this phone): kept, to tidy away once everyone has them
                    if (ch.id.startsWith(myPrefix)) mine[ch.id] = data
                    continue
                }
                val got = data["got"]?.jsonArray?.mapNotNull { it.jsonPrimitive.contentOrNull }.orEmpty()
                if (me in got) continue
                val from = names[ch.owner] ?: app.getString(R.string.pg_someone)
                val saved = receive(app, client, data, from)
                if (saved > 0) {
                    notifyGot(app, from, saved)
                    // ticked off, so the sender knows this phone's person has them
                    val newData = JsonObject(data + ("got" to JsonArray((got + me).distinct().map { JsonPrimitive(it) })))
                    send(client, listOf(buildJsonObject {
                        put("c", KIND); put("id", ch.id); put("base", ch.rev); put("deleted", false)
                        put("data", newData)
                    }))
                }
            }
        }
        // yours: gone once everyone has them, or after 30 days
        val now = System.currentTimeMillis()
        val deletes = mine.filter { (_, d) ->
            val to = d["to"]?.jsonArray?.mapNotNull { it.jsonPrimitive.contentOrNull }.orEmpty()
            val got = d["got"]?.jsonArray?.mapNotNull { it.jsonPrimitive.contentOrNull }.orEmpty()
            val sent = d["sent"]?.jsonPrimitive?.longOrNull ?: 0
            got.containsAll(to) || now - sent > KEEP_DAYS * 24 * 3600 * 1000L
        }.keys.toList()
        if (deletes.isNotEmpty()) {
            send(client, deletes.map { id -> buildJsonObject { put("c", KIND); put("id", id); put("base", 0); put("deleted", true) } })
            deletes.forEach { mine.remove(it) }
        }
        saveMine(app, mine)
    }

    /** Downloads one share's photos into Pictures/Plenty Gallery/<who sent them>. Returns how many were saved. */
    private fun receive(app: Context, client: ConnectClient, data: JsonObject, from: String): Int {
        val files = data["files"]?.jsonArray?.mapNotNull { it as? JsonObject }.orEmpty().take(500)
        var saved = 0
        val tmp = File(app.cacheDir, "received").apply { mkdirs() }
        for (f in files) {
            val hash = f["hash"]?.jsonPrimitive?.contentOrNull ?: continue
            if (!hash.matches(Regex("[A-Za-z0-9_-]{43}"))) continue
            val name = Saver.safe(f["name"]?.jsonPrimitive?.contentOrNull.orEmpty(), "photo.jpg")
            if (!Saver.isMedia(name)) continue
            val part = File(tmp, hash.take(16))
            try {
                client.downloadFile(hash, part)
                if (part.inputStream().use { Saver.save(app, it, name, from) } != null) saved++
            } catch (_: Exception) {
            } finally {
                part.delete()
            }
        }
        return saved
    }

    fun channels(context: Context) {
        if (Build.VERSION.SDK_INT < 26) return
        context.getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, context.getString(R.string.pg_channel_received), NotificationManager.IMPORTANCE_DEFAULT).apply {
                description = context.getString(R.string.pg_channel_received_desc)
            })
    }

    private fun notifyGot(context: Context, from: String, n: Int) {
        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        if (Build.VERSION.SDK_INT >= 33 && !nm.areNotificationsEnabled()) return
        val open = PendingIntent.getActivity(context, 7, Intent(context, HomeActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), PendingIntent.FLAG_IMMUTABLE)
        val text = context.resources.getQuantityString(R.plurals.pg_got_photos, n, from, n)
        try {
            nm.notify(from.hashCode(), NotificationCompat.Builder(context, CHANNEL)
                .setSmallIcon(R.drawable.pg_ic_photos)
                .setContentTitle(text)
                .setContentText(context.getString(R.string.pg_got_photos_where, from))
                .setContentIntent(open)
                .setAutoCancel(true)
                .build())
        } catch (_: SecurityException) {
        }
    }
}
