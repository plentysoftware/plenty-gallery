package org.plentysoftware.gallery

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.gallery.plenty.AlbumSync
import org.plentysoftware.gallery.plenty.Formats
import org.plentysoftware.gallery.plenty.PlentyPrefs

/** Albums kept in step with your other phone: favourites by album, never the photos. */
class AlbumSyncTest {
    private val root = "/storage/emulated/0"

    @Test
    fun favouritesGoByAlbumUnderTheStorage() {
        val by = AlbumSync.byFolder(
            listOf("$root/DCIM/Camera/a.jpg", "$root/DCIM/Camera/b.jpg", "$root/Pictures/Trip/c.heic", "/storage/1234-ABCD/DCIM/d.jpg", "$root/top.jpg"),
            root,
        )
        assertEquals(mapOf("DCIM/Camera" to setOf("a.jpg", "b.jpg"), "Pictures/Trip" to setOf("c.heic")), by)
    }

    @Test
    fun foldersAndNamesFromAnotherPhoneStayInside() {
        assertEquals("DCIM/Camera", AlbumSync.cleanFolder("/DCIM/Camera/"))
        assertNull(AlbumSync.cleanFolder("../data/data/org.plentysoftware.gallery"))
        assertNull(AlbumSync.cleanFolder("DCIM/../../x"))
        assertNull(AlbumSync.cleanFolder("DCIM//x"))
        assertNull(AlbumSync.cleanFolder(""))
        assertNull(AlbumSync.cleanName("../a.jpg"))
        assertNull(AlbumSync.cleanName("a/b.jpg"))
        assertNull(AlbumSync.cleanName(".."))
        assertEquals("a.jpg", AlbumSync.cleanName("a.jpg"))
    }

    @Test
    fun aFavouriteWhosePhotoIsntHereIsKept() {
        // the other phone's favourite b.jpg isn't on this phone: it stays in the record, so it isn't taken off there
        val m = AlbumSync.merge(
            local = mapOf("DCIM/Camera" to setOf("a.jpg")),
            remembered = mapOf("DCIM/Camera" to AlbumSync.Kept(setOf("a.jpg", "b.jpg"), setOf("b.jpg"))),
        ) { _, name -> name == "a.jpg" }
        assertEquals(setOf("a.jpg", "b.jpg"), m.names["DCIM/Camera"])
        assertEquals(setOf("b.jpg"), m.kept["DCIM/Camera"]!!.missing)
        assertTrue(m.arrived.isEmpty())
    }

    @Test
    fun takingOffAFavouriteHereCounts() {
        val m = AlbumSync.merge(
            local = emptyMap(),
            remembered = mapOf("DCIM/Camera" to AlbumSync.Kept(setOf("a.jpg"), emptySet())),
        ) { _, _ -> true }
        assertTrue(m.names.isEmpty())
        assertTrue(m.kept.isEmpty())
    }

    @Test
    fun aPhotoThatArrivesBecomesAFavouriteHere() {
        val m = AlbumSync.merge(
            local = emptyMap(),
            remembered = mapOf("DCIM/Camera" to AlbumSync.Kept(setOf("b.jpg"), setOf("b.jpg"))),
        ) { _, _ -> true }
        assertEquals(setOf("b.jpg"), m.arrived["DCIM/Camera"])
        assertEquals(setOf("b.jpg"), m.names["DCIM/Camera"])
        assertTrue(m.kept["DCIM/Camera"]!!.missing.isEmpty())
    }

    @Test
    fun changesFromAnotherPhoneOnlyTouchPhotosThatAreHere() {
        val c = AlbumSync.changes(incoming = setOf("a.jpg", "b.jpg", "gone.jpg"), here = setOf("b.jpg", "c.jpg")) { it != "gone.jpg" }
        assertEquals(listOf("a.jpg"), c.add)
        assertEquals(listOf("c.jpg"), c.remove)
    }

    @Test
    fun aRecordCarriesNamesOnly() {
        val r = AlbumSync.record("DCIM/Camera", setOf("b.jpg", "a.jpg"))
        assertEquals(setOf("kind", "path", "favourites"), r.keys)
        assertEquals("DCIM/Camera", AlbumSync.folderOf(r))
        assertEquals(setOf("a.jpg", "b.jpg"), AlbumSync.namesOf(r))
        // anything odd from another phone is dropped
        val odd = JsonObject(mapOf("path" to JsonPrimitive("../x"), "favourites" to JsonArray(listOf(JsonPrimitive("../a"), JsonPrimitive(3), JsonPrimitive("ok.jpg")))))
        assertNull(AlbumSync.folderOf(odd))
        assertEquals(setOf("ok.jpg"), AlbumSync.namesOf(odd))
    }
}

/** 0.20.0: the shared lists have Gallery's extra kinds, and its settings reach a new phone. */
class Gallery0200Test {
    @Test
    fun theSharedListsHaveEveryKind() {
        assertTrue(Formats.extraPhoto.isEmpty() && Formats.extraVideo.isEmpty() && Formats.extraRaw.isEmpty())
        listOf(".mts", ".m2ts", ".mpg", ".flv", ".ogv", ".vob").forEach { assertTrue(it, Formats.isVideo("/x/a$it")) }
        listOf(".raf", ".pef", ".srw", ".iiq").forEach { assertTrue(it, Formats.isRaw("/x/a$it")) }
        listOf(".jfif", ".heics", ".hif", ".wbmp").forEach { assertTrue(it, Formats.isPhoto("/x/a$it")) }
        assertEquals(Formats.video.size, Formats.video.distinct().size)
    }

    @Test
    fun everySettingHasADefault() {
        val d = PlentyPrefs.DEFAULTS
        assertEquals(4, d[PlentyPrefs.COLUMNS])
        assertEquals(true, d[PlentyPrefs.EDIT_COPY])
        assertEquals(true, d["use_recycle_bin"])
        assertEquals(true, d["dark_background"])
        assertTrue(d.values.all { it is Boolean || it is Int })
    }
}
