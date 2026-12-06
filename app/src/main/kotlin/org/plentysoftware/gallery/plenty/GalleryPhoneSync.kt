package org.plentysoftware.gallery.plenty

import android.content.Context
import android.os.Environment
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import org.json.JSONObject
import org.plentysoftware.gallery.extensions.getFavoritePaths
import org.plentysoftware.gallery.extensions.mediaDB
import org.plentysoftware.gallery.extensions.updateFavorite
import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.sync.PlentySyncSource
import java.io.File

/**
 * Settings › Plenty Connect › Other ways to sync, for Plenty Gallery: your albums and your settings, kept the same on
 * your other phone (paired by QR, or through a folder). Never the photos themselves: they're files in the phone's own
 * folders, and only the ones you share go anywhere (Share › nearby, other apps, or your family).
 *
 * Albums are the phone's folders, so what Gallery keeps about an album is which of its photos are favourites. Each
 * album with favourites is one record, by its folder under the phone's storage ("DCIM/Camera"), so the same album on
 * both phones is one record. A favourite whose photo isn't on this phone is remembered here (not dropped), so it
 * comes back to the other phone, and shows here once the photo arrives. The settings are one record, the same
 * settings Plenty Connect keeps (nothing about this phone's folders or screen, nothing secret).
 */
object GalleryPhoneSync : PlentySyncSource {
    const val ALBUMS = "albums"
    const val SETTINGS = "settings"
    private const val SETTINGS_ID = "settings"
    private const val STORE = "gallery_album_sync.json"
    private val json = Json { ignoreUnknownKeys = true }
    private val lock = Any()

    override val collections = listOf(ALBUMS, SETTINGS)

    /** Albums: no files go with them (never photos). */
    override fun files(context: Context, collection: String, data: JsonObject) = emptyList<org.plentysoftware.sync.FileRef>()

    override fun records(context: Context, collection: String): Map<String, JsonObject> = when (collection) {
        ALBUMS -> synchronized(lock) {
            val root = root()
            val local = AlbumSync.byFolder(context.getFavoritePaths(), root)
            val merged = AlbumSync.merge(local, remembered(context)) { folder, name -> File(root, "$folder/$name").exists() }
            // a favourite's photo that has arrived since (it was only on the other phone): a favourite here too
            merged.arrived.forEach { (folder, names) -> names.forEach { favourite(context, File(root, "$folder/$it").path, true) } }
            remember(context, merged.kept)
            merged.names.mapValues { (folder, names) -> AlbumSync.record(folder, names) }
        }
        SETTINGS -> mapOf(SETTINGS_ID to json.parseToJsonElement(GallerySync.keepOnlyYours(PlentySettingsFile.toJson(context)).toString()).jsonObject)
        else -> emptyMap()
    }

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? = when (collection) {
        ALBUMS -> synchronized(lock) {
            val folder = AlbumSync.folderOf(data) ?: return null
            val names = AlbumSync.namesOf(data)
            val root = root()
            val here = AlbumSync.byFolder(context.getFavoritePaths(), root)[folder].orEmpty()
            val change = AlbumSync.changes(names, here) { name -> File(root, "$folder/$name").exists() }
            change.add.forEach { favourite(context, File(root, "$folder/$it").path, true) }
            change.remove.forEach { favourite(context, File(root, "$folder/$it").path, false) }
            // the ones whose photo isn't here yet are remembered (and ticked here when it arrives)
            remember(context, remembered(context) + (folder to AlbumSync.Kept(names, names.filter { !File(root, "$folder/$it").exists() }.toSet())))
            folder
        }
        SETTINGS -> {
            try {
                PlentySettingsFile.fromJson(context, GallerySync.keepOnlyYours(JSONObject(data.toString())))
            } catch (_: Exception) {
            }
            SETTINGS_ID
        }
        else -> null
    }

    /** An album's favourites were all taken off on the other phone: taken off here too (the photos stay). */
    override fun delete(context: Context, collection: String, localId: String) {
        if (collection != ALBUMS) return // settings are never deleted
        synchronized(lock) {
            val folder = AlbumSync.cleanFolder(localId) ?: return
            val root = root()
            AlbumSync.byFolder(context.getFavoritePaths(), root)[folder].orEmpty().forEach { favourite(context, File(root, "$folder/$it").path, false) }
            remember(context, remembered(context) - folder)
        }
    }

    /** The same album, or the settings, on both phones is one record. */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String =
        if (collection == SETTINGS) SETTINGS_ID else "album:$localId"

    private fun favourite(c: Context, path: String, on: Boolean) {
        c.updateFavorite(path, on)
        try {
            c.mediaDB.updateFavorite(path, on)
        } catch (_: Exception) {
        }
    }

    @Suppress("DEPRECATION")
    private fun root(): String = Environment.getExternalStorageDirectory().absolutePath.trimEnd('/')

    private fun storeFile(c: Context) = File(c.filesDir, STORE)

    /**
     * What each album's favourites were at the last sync ("f"), and which of those photos weren't on this phone then
     * ("m"), kept in the app's own files.
     */
    private fun remembered(c: Context): Map<String, AlbumSync.Kept> = try {
        val o = json.parseToJsonElement(storeFile(c).readText()).jsonObject
        fun names(v: Any?) = (v as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull?.let(AlbumSync::cleanName) }.toSet()
        o.mapNotNull { (k, v) ->
            val folder = AlbumSync.cleanFolder(k) ?: return@mapNotNull null
            val e = v as? JsonObject ?: return@mapNotNull null
            folder to AlbumSync.Kept(names(e["f"]), names(e["m"]))
        }.toMap()
    } catch (_: Exception) {
        emptyMap()
    }

    private fun remember(c: Context, all: Map<String, AlbumSync.Kept>) {
        val o = JsonObject(all.filterValues { it.favourites.isNotEmpty() }.toSortedMap().mapValues { (_, v) ->
            JsonObject(mapOf("f" to JsonArray(v.favourites.sorted().map { JsonPrimitive(it) }), "m" to JsonArray(v.missing.sorted().map { JsonPrimitive(it) })))
        })
        val f = storeFile(c)
        val tmp = File(f.parentFile, f.name + ".tmp")
        try {
            tmp.writeText(o.toString())
            if (!tmp.renameTo(f)) {
                f.writeText(o.toString())
                tmp.delete()
            }
        } catch (_: Exception) {
        }
    }
}

/** The album records' rules, apart from Android so they can be tested on their own. */
object AlbumSync {
    /** Most favourites one album record carries (a record stays well under the sync's size limits). */
    const val MAX_NAMES = 20_000

    class Changes(val add: List<String>, val remove: List<String>)

    /** A folder name from another phone: relative, under the phone's storage, no way out of it. */
    fun cleanFolder(folder: String?): String? {
        val f = folder?.trim()?.trim('/') ?: return null
        if (f.isEmpty() || f.length > 1000 || f.any { it.code < 0x20 }) return null
        val parts = f.split('/')
        if (parts.any { it.isEmpty() || it == "." || it == ".." }) return null
        return parts.joinToString("/")
    }

    /** A file name from another phone: just a name, no folders. */
    fun cleanName(name: String?): String? {
        val n = name ?: return null
        if (n.isEmpty() || n.length > 255 || n == "." || n == ".." || n.contains('/') || n.contains('\\') || n.any { it.code < 0x20 }) return null
        return n
    }

    /** Favourite paths on this phone, by album folder under [root] (paths elsewhere, like an SD card, stay on this phone). */
    fun byFolder(paths: Collection<String>, root: String): Map<String, Set<String>> {
        val prefix = root.trimEnd('/') + "/"
        val out = HashMap<String, MutableSet<String>>()
        for (p in paths) {
            if (!p.startsWith(prefix)) continue
            val rel = p.removePrefix(prefix)
            val folder = cleanFolder(rel.substringBeforeLast('/', "")) ?: continue
            val name = cleanName(rel.substringAfterLast('/')) ?: continue
            out.getOrPut(folder) { HashSet() }.add(name)
        }
        return out
    }

    /** An album as remembered: its favourites, and which of their photos weren't on this phone. */
    class Kept(val favourites: Set<String>, val missing: Set<String>)

    /**
     * [names]: each album's favourites as they're kept in step: this phone's, and the remembered ones whose photo isn't
     * here (taking a favourite off here only counts for a photo that's here). [arrived]: remembered favourites whose
     * photo wasn't here last time and is now: they become favourites here too. [kept]: what to remember.
     */
    class Merged(val names: Map<String, Set<String>>, val arrived: Map<String, Set<String>>, val kept: Map<String, Kept>)

    fun merge(local: Map<String, Set<String>>, remembered: Map<String, Kept>, exists: (String, String) -> Boolean): Merged {
        val names = HashMap<String, Set<String>>()
        val arrived = HashMap<String, Set<String>>()
        val kept = HashMap<String, Kept>()
        for (folder in local.keys + remembered.keys) {
            val mine = local[folder].orEmpty()
            val before = remembered[folder]
            val came = before?.favourites.orEmpty().filter { it in before!!.missing && it !in mine && exists(folder, it) }.toSet()
            val away = before?.favourites.orEmpty().filter { !exists(folder, it) }.toSet()
            val all = mine + came + away
            if (came.isNotEmpty()) arrived[folder] = came
            if (all.isNotEmpty()) {
                names[folder] = all
                kept[folder] = Kept(all, away)
            }
        }
        return Merged(names, arrived, kept)
    }

    /** What changes here for an album's favourites from another phone: photos that are here are ticked or unticked. */
    fun changes(incoming: Set<String>, here: Set<String>, exists: (String) -> Boolean) = Changes(
        add = incoming.filter { it !in here && exists(it) }.sorted(),
        remove = here.filter { it !in incoming }.sorted(),
    )

    fun record(folder: String, names: Set<String>): JsonObject = JsonObject(
        mapOf(
            "kind" to JsonPrimitive("album"),
            "path" to JsonPrimitive(folder),
            "favourites" to JsonArray(names.sorted().take(MAX_NAMES).map { JsonPrimitive(it) }),
        )
    )

    fun folderOf(data: JsonObject): String? = cleanFolder((data["path"] as? JsonPrimitive)?.contentOrNull)

    fun namesOf(data: JsonObject): Set<String> =
        (data["favourites"] as? JsonArray).orEmpty().asSequence().take(MAX_NAMES)
            .mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content?.let(::cleanName) }.toSet()
}
