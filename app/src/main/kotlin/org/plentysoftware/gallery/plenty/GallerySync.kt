package org.plentysoftware.gallery.plenty

import android.content.Context
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectPull
import org.plentysoftware.settings.PlentySettingsFile
import java.util.concurrent.atomic.AtomicBoolean

/**
 * What Plenty Gallery keeps on Plenty Connect besides the photos you send: only its look and settings, as one private
 * "settings" record (colours, accessibility, how photos and videos show, how edits are saved). Never your photos, and
 * never anything about this phone's folders, so a new phone or a reinstall gets the same Plenty Gallery back.
 *
 * Like every Plenty app's settings record: it takes in what's on the server before it sends (a new install takes yours;
 * a phone with its own unsent change keeps it), and the last change wins.
 */
object GallerySync {
    const val SETTINGS = "settings"
    private const val EVERY = 60 * 1000L
    private val running = AtomicBoolean(false)

    /**
     * Settings about this phone rather than you: its folders and storage, how many photos fit across its screen,
     * notices it has shown, what it last did. Never sent, and never taken from another phone.
     */
    private val THIS_PHONE_ONLY = Regex(
        "(?i)(path|uri|tree|folder|otg|^sd_|volume|internal_storage|external_storage|device|column|_cnt$|^was_|^last_|temporarily|^temp_|protected|password|^plenty_connect|^plenty_welcome|spam|ever_shown|tooltip|wallpaper|widget)"
    )

    fun isThisPhoneOnly(key: String) = THIS_PHONE_ONLY.containsMatchIn(key) || PlentySettingsFile.isThisPhoneOnly(key) || PlentySettingsFile.isSecret(key)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_gallery_sync", Context.MODE_PRIVATE)

    /** A setting changed here: sent at the next sync (a few seconds from now if joined, or to a paired phone). */
    fun changed(c: Context) {
        org.plentysoftware.connect.ConnectSync.soon(c)
        org.plentysoftware.sync.PlentySync.soon(c)
    }

    /** Same settings, same number: whether this phone's settings are what the server already has. */
    private fun hashOf(c: Context) = settingsToSend(c).toString().hashCode()

    /** Your settings as they're sent: nothing secret, nothing about this phone. */
    fun settingsToSend(c: Context): JSONObject = keepOnlyYours(PlentySettingsFile.toJson(c))

    fun keepOnlyYours(all: JSONObject): JSONObject {
        val prefs = all.optJSONObject("Prefs") ?: return all
        val kept = JSONObject()
        prefs.keys().forEach { k -> if (!isThisPhoneOnly(k)) kept.put(k, prefs.get(k)) }
        return JSONObject(all.toString()).put("Prefs", kept)
    }

    private fun recordId(c: Context) = "gallery-" + (Connect.client(c).personId ?: "me")

    private fun myAppId(c: Context) = c.packageName.removeSuffix(".debug")

    /** Runs with the photo sending: when something changed here, or once a minute at most otherwise. */
    fun syncOnce(context: Context, force: Boolean): String? {
        val c = context.applicationContext
        val client = Connect.client(c)
        if (!client.isJoined || !Connect.sends(c, SETTINGS)) return null
        val p = prefs(c)
        val fresh = p.getLong("rev", 0) == 0L
        val unsent = fresh || hashOf(c) != p.getInt("hash", 0)
        if (!force && !unsent && System.currentTimeMillis() - p.getLong("at", 0) < EVERY) return null
        if (!running.compareAndSet(false, true)) return null
        return try {
            // 1. take in what your other phones (or this phone before a reinstall) left on the server; a change made
            //    here and not sent yet is newer, so it stays
            val keepMine = !fresh && hashOf(c) != p.getInt("hash", 0)
            ConnectPull(c, client, "gallery-settings").pull(listOf(SETTINGS)) { changes ->
                for (ch in changes) {
                    if (ch.deleted || ch.id != recordId(c)) continue
                    val data = ch.data ?: continue
                    if (data["app"]?.jsonPrimitive?.contentOrNull?.removeSuffix(".debug") != myAppId(c)) continue
                    if (ch.rev <= p.getLong("rev", 0)) continue
                    if (!keepMine) try {
                        JSONObject(data["values"].toString()).optJSONObject("settings")?.let { PlentySettingsFile.fromJson(c, keepOnlyYours(it)) }
                    } catch (_: Exception) {
                    }
                    p.edit().putLong("rev", ch.rev).putInt("hash", if (keepMine) p.getInt("hash", 0) else hashOf(c)).apply()
                }
            }
            // 2. then send yours, if the server doesn't have them yet
            val now = hashOf(c)
            if (p.getLong("rev", 0) == 0L || now != p.getInt("hash", 0)) {
                val values = JSONObject().put("settings", settingsToSend(c))
                val data = Json.parseToJsonElement(JSONObject().put("app", myAppId(c)).put("values", values).toString())
                val body = buildJsonObject {
                    put("lastWins", true)
                    put("changes", JsonArray(listOf(buildJsonObject {
                        put("c", SETTINGS)
                        put("id", recordId(c))
                        put("base", p.getLong("rev", 0))
                        put("share", "private")
                        put("deleted", false)
                        put("data", data)
                    })))
                }
                val r = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray?.firstOrNull()?.jsonObject
                if (r?.get("ok")?.jsonPrimitive?.booleanOrNull == true) p.edit().putInt("hash", now).putLong("rev", r["rev"]?.jsonPrimitive?.longOrNull ?: 0).apply()
                // not kept (your space is full, say): the server's reason in plain words; it goes again next time
                else r?.let { org.plentysoftware.connect.ConnectProblem.of(it, recordId(c), SETTINGS, "") }?.let { throw IllegalStateException(it.words) }
            }
            p.edit().putLong("at", System.currentTimeMillis()).apply()
            null
        } catch (e: Exception) {
            e.message ?: e.javaClass.simpleName
        } finally {
            running.set(false)
        }
    }

    /** Leaving the server keeps your settings here; only what this phone knew about the server goes. */
    fun forget(c: Context) {
        prefs(c).edit().clear().apply()
        try {
            ConnectPull(c, Connect.client(c), "gallery-settings").reset()
        } catch (_: Exception) {
        }
    }

    /** Settings changed in the app: watched once, from when the app starts. */
    fun watch(c: Context) {
        val sp = c.getSharedPreferences("Prefs", Context.MODE_PRIVATE)
        listener = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
            if (key != null && !isThisPhoneOnly(key)) ensureBackgroundThread { changed(c) }
        }
        sp.registerOnSharedPreferenceChangeListener(listener)
    }

    // kept, or Android forgets the listener
    private var listener: android.content.SharedPreferences.OnSharedPreferenceChangeListener? = null
}
