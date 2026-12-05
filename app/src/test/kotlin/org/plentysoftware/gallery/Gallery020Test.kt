package org.plentysoftware.gallery

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.gallery.plenty.Bin
import org.plentysoftware.gallery.plenty.Formats
import org.plentysoftware.gallery.plenty.GallerySync
import org.plentysoftware.gallery.plenty.Light
import org.plentysoftware.gallery.plenty.Motion
import org.plentysoftware.gallery.plenty.Recipe
import org.plentysoftware.gallery.plenty.Render
import org.plentysoftware.gallery.plenty.Saver
import org.plentysoftware.gallery.plenty.VideoEdit
import java.io.File

/** Live photos: finding the video inside the photo. */
class MotionTest {
    private fun mp4Head(brand: String = "isom"): ByteArray {
        val b = ByteArray(24)
        b[3] = 24
        "ftyp".toByteArray().copyInto(b, 4)
        brand.toByteArray().copyInto(b, 8)
        return b
    }

    private fun jpeg(xmp: String, size: Int = 4000) = ByteArray(size).also { b ->
        b[0] = 0xFF.toByte(); b[1] = 0xD8.toByte()
        xmp.toByteArray(Charsets.ISO_8859_1).copyInto(b, 20)
    }

    private fun file(vararg parts: ByteArray): File {
        val f = File.createTempFile("motion", ".jpg")
        f.deleteOnExit()
        f.outputStream().use { o -> parts.forEach { o.write(it) } }
        return f
    }

    @Test
    fun anMp4BoxIsKnown() {
        assertTrue(Motion.isMp4Head(mp4Head(), 0))
        assertTrue(Motion.isMp4Head(mp4Head("mp42"), 0))
        // a HEIC's own box at the start of the file isn't a video
        assertFalse(Motion.isMp4Head(mp4Head("heic"), 0))
        assertFalse(Motion.isMp4Head(ByteArray(24), 0))
    }

    @Test
    fun googleSaysWhereTheVideoStarts() {
        assertEquals(1000L, Motion.fromXmp("""GCamera:MicroVideoOffset="500"""", 1500))
        assertEquals(800L, Motion.fromXmp("<GCamera:MicroVideoOffset>700</GCamera:MicroVideoOffset>", 1500))
        val dir = """<Container:Directory><rdf:Seq>
            <rdf:li rdf:parseType="Resource"><Container:Item Item:Mime="image/jpeg" Item:Semantic="Primary" Item:Length="0" Item:Padding="0"/></rdf:li>
            <rdf:li rdf:parseType="Resource"><Container:Item Item:Mime="video/mp4" Item:Semantic="MotionPhoto" Item:Length="2000" Item:Padding="0"/></rdf:li>
            </rdf:Seq></Container:Directory>"""
        assertEquals(3000L, Motion.fromXmp(dir, 5000))
        assertNull(Motion.fromXmp("nothing here", 5000))
    }

    @Test
    fun aPixelMotionPhotoIsFound() {
        val video = mp4Head() + ByteArray(1000)
        val f = file(jpeg("""<x:xmpmeta Camera:MotionPhoto="1" GCamera:MicroVideoOffset="${video.size}" />"""), video)
        val clip = Motion.inside(f)
        assertNotNull(clip)
        assertEquals(4000L, clip!!.start)
        assertEquals(f.length(), clip.end)
    }

    @Test
    fun aSamsungMotionPhotoIsFound() {
        val f = file(jpeg("no xmp"), "MotionPhoto_Data".toByteArray(), mp4Head("mp42"), ByteArray(800))
        val clip = Motion.inside(f)
        assertNotNull(clip)
        assertEquals(4000L + "MotionPhoto_Data".length, clip!!.start)
    }

    @Test
    fun aPlainPhotoIsJustAPhoto() {
        assertNull(Motion.inside(file(jpeg("<x:xmpmeta/>"))))
        // an MP4 box in a photo that doesn't say it's a motion photo doesn't count
        assertNull(Motion.inside(file(jpeg("<x:xmpmeta/>"), mp4Head(), ByteArray(100))))
    }

    @Test
    fun anIphoneLivePhotoIsThePairBesideIt() {
        val dir = File(System.getProperty("java.io.tmpdir"), "live-" + System.nanoTime()).apply { mkdirs(); deleteOnExit() }
        val photo = File(dir, "IMG_1234.HEIC").apply { writeBytes(ByteArray(10)) }
        val mov = File(dir, "IMG_1234.MOV").apply { writeBytes(ByteArray(10)) }
        assertEquals(mov.path, Motion.pairOf(photo.path)?.path)
        assertEquals(photo.path, Motion.photoOf(mov.path)?.path)
        assertNull(Motion.pairOf(File(dir, "IMG_9999.HEIC").path))
    }
}

class FormatsTest {
    @Test
    fun shortSilentVideosAreClips() {
        assertTrue(Formats.isClip(3000, hasAudio = false))
        assertFalse(Formats.isClip(3000, hasAudio = true))
        assertFalse(Formats.isClip(5 * 60_000, hasAudio = false))
        assertFalse(Formats.isClip(0, hasAudio = false))
    }

    @Test
    fun moreVideosAndRawFilesShow() {
        assertTrue(Formats.isVideo("/x/00012.MTS"))
        assertTrue(Formats.isVideo("/x/film.mpg"))
        assertTrue(Formats.isVideo("/x/clip.MP4"))
        assertFalse(Formats.isVideo("/x/code.ts"))
        assertTrue(Formats.isRaw("/x/DSCF0001.RAF"))
        assertTrue(Formats.isRaw("/x/IMG_0001.CR3"))
        assertTrue(Formats.isPhoto("/x/a.jfif"))
    }

    @Test
    fun receivedFilesKeepTheirKind() {
        assertEquals("video/mpeg", Saver.mimeOf("a.MPG"))
        assertEquals("video/mp2t", Saver.mimeOf("a.m2ts"))
        assertEquals("image/jxl", Saver.mimeOf("a.jxl"))
        assertTrue(Saver.isMedia("a.flv"))
    }
}

class Edits020Test {
    @Test
    fun straighteningZoomsInJustEnough() {
        assertEquals(1f, Render.straightenScale(4000f, 3000f, 0f), 0.0001f)
        val s = Render.straightenScale(4000f, 3000f, 10f)
        assertTrue(s < 1f && s > 0.7f)
        // the same either way
        assertEquals(s, Render.straightenScale(4000f, 3000f, -10f), 0.0001f)
        // the zoomed picture, turned back, fits inside the original
        val r = Math.toRadians(10.0)
        assertTrue(s * (4000 * Math.cos(r) + 3000 * Math.sin(r)) <= 4000.5)
        assertTrue(s * (4000 * Math.sin(r) + 3000 * Math.cos(r)) <= 3000.5)
    }

    @Test
    fun newSlidersStayInRange() {
        val l = Light().with("sharpen", -1f).with("grain", 2f).with("vibrance", -3f).with("clarity", 0.4f)
        assertEquals(0f, l.sharpen)
        assertEquals(1f, l.grain)
        assertEquals(-1f, l.vibrance)
        assertTrue(l.needsDetail)
        assertFalse(Light().with("brightness", 0.2f).needsDetail)
    }

    @Test
    fun autoBrightensADarkPhotoAndLeavesAGoodOneAlone() {
        val dark = IntArray(256).also { h -> for (i in 0 until 60) h[i] = 100 }
        val a = Render.autoFrom(dark, 6000)
        assertTrue(a.exposure > 0.2f)
        assertTrue(a.shadows > 0f)
        val good = IntArray(256).also { h -> for (i in 10 until 250) h[i] = 10 }
        val b = Render.autoFrom(good, 2400)
        assertTrue(kotlin.math.abs(b.exposure) < 0.1f)
        assertEquals(0f, b.contrast)
        assertEquals(Light(), Render.autoFrom(IntArray(256), 0))
    }

    @Test
    fun aStraightenedPhotoIsAnEdit() {
        assertFalse(Recipe(angle = 2.5f).isEmpty)
        assertFalse(Recipe(filter = 1, filterStrength = 0.5f).isEmpty)
    }

    @Test
    fun grainIsTheSameEachTime() {
        assertEquals(Render.noise(10, 20), Render.noise(10, 20))
        assertTrue((0 until 100).map { Render.noise(it, 7) }.all { it >= -0.5f && it <= 0.5f })
    }
}

class VideoEditTest {
    @Test
    fun timesReadNaturally() {
        assertEquals("0:04.5", VideoEdit.time(4500))
        assertEquals("0:12", VideoEdit.time(12_400))
        assertEquals("1:23", VideoEdit.time(83_000))
        assertEquals("1:02:03", VideoEdit.time(3_723_000))
        assertEquals("0:00.0", VideoEdit.time(-5))
    }

    @Test
    fun theKeptPartStaysInOrderAndInside() {
        assertEquals(1000L to 5000L, VideoEdit.clampRange(1000, 5000, 10_000))
        // ends crossed: kept half a second apart
        assertEquals(4000L to 4500L, VideoEdit.clampRange(4000, 3000, 10_000))
        assertEquals(9500L to 10_000L, VideoEdit.clampRange(12_000, 20_000, 10_000))
        assertEquals(0L to 400L, VideoEdit.clampRange(0, 0, 400))
    }

    @Test
    fun anUntouchedVideoIsntSaved() {
        assertTrue(VideoEdit(0, 10_000).isEmpty(10_000))
        assertTrue(VideoEdit(0, 0).isEmpty(10_000))
        assertFalse(VideoEdit(0, 8000).isEmpty(10_000))
        assertFalse(VideoEdit(0, 10_000, mute = true).isEmpty(10_000))
        assertFalse(VideoEdit(0, 10_000, turns = 1).isEmpty(10_000))
        assertTrue(VideoEdit(0, 10_000).onlyCut)
    }
}

class BinAndSyncTest {
    @Test
    fun theBinCountsDown() {
        val day = 24 * 60 * 60 * 1000L
        val now = 100 * day
        assertEquals(30, Bin.daysLeft(now, now))
        assertEquals(20, Bin.daysLeft(now - 10 * day, now))
        assertEquals(1, Bin.daysLeft(now - 40 * day, now))
        assertEquals(30, Bin.daysLeft(0, now))
    }

    @Test
    fun onlyYourSettingsGoToTheServer() {
        val all = JSONObject().put("plenty_settings", 1).put("Prefs", JSONObject()
            .put("plenty_accent_color", 123)
            .put("loop_videos", true)
            .put("plenty_gallery_live_photos", false)
            .put("plenty_gallery_columns", 3)
            .put("media_column_cnt", 4)
            .put("temp_folder_path", "/x")
            .put("last_bin_check", 5L)
            .put("app_password_hash", "secret")
            .put("was_plenty_gallery_prefs_moved", true)
            .put("default_folder", "/storage/emulated/0/DCIM"))
        val kept = GallerySync.keepOnlyYours(all).getJSONObject("Prefs")
        assertTrue(kept.has("plenty_accent_color"))
        assertTrue(kept.has("loop_videos"))
        assertTrue(kept.has("plenty_gallery_live_photos"))
        for (k in listOf("plenty_gallery_columns", "media_column_cnt", "temp_folder_path", "last_bin_check", "app_password_hash", "was_plenty_gallery_prefs_moved", "default_folder")) {
            assertFalse(k, kept.has(k))
        }
        // the file it came from is left as it was
        assertTrue(all.getJSONObject("Prefs").has("temp_folder_path"))
    }
}
