package org.plentysoftware.gallery

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.plentysoftware.gallery.parcels.Pack
import org.plentysoftware.gallery.parcels.Parcel
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.util.zip.Deflater
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/** What goes in a sealed photo parcel: the zip, its name, and what's allowed to come out of it. */
class PackTest {
    @Test
    fun theNameSaysWhatIsInside() {
        assertEquals("gallery-p12-v2.zip", Pack.name(12, 2))
        assertEquals(Pack.Counts(12, 2), Pack.parse("gallery-p12-v2.zip"))
        assertEquals(14, Pack.parse("gallery-p12-v2.zip")!!.total)
    }

    @Test
    fun otherParcelsAreLeftAlone() {
        assertNull(Pack.parse("Report.pdf"))
        assertNull(Pack.parse("gallery-p1-v1.zip.exe"))
        assertNull(Pack.parse("../gallery-p1-v1.zip"))
        assertNull(Pack.parse("gallery-p-v.zip"))
        assertNull(Pack.parse("gallery-p99999999-v1.zip"))
    }

    @Test
    fun namesInsideStayInsideAndDontClash() {
        val used = HashSet<String>()
        assertEquals("a.jpg", Pack.entryName("a.jpg", used))
        assertEquals("a (2).jpg", Pack.entryName("a.jpg", used))
        assertEquals("a (3).jpg", Pack.entryName("A.JPG".lowercase(), used))
        assertEquals("passwd", Pack.entryName("../../etc/passwd", HashSet()))
        assertEquals("x.jpg", Pack.entryName("C:\\Users\\me\\x.jpg", HashSet()))
        assertEquals("photo.jpg", Pack.entryName("..", HashSet()))
        assertTrue(!Pack.entryName("/abs/path/y.mp4", HashSet()).contains('/'))
    }

    @Test
    fun oneSendMustFitOneParcel() {
        assertTrue(Pack.fits(1_000_000_000L, 20))
        assertTrue(Pack.fits(1_900_000_000L, 5))
        assertFalse(Pack.fits(2_147_000_000L, 5))
        assertFalse(Pack.fits(3L * 1024 * 1024 * 1024, 1))
        // the sealed copy is a little bigger than the zip, which is a little bigger than the files
        assertTrue(Pack.zipSizeFor(1000, 1) > 1000)
        assertTrue(Parcel.sealedSize(Pack.zipSizeFor(1_000_000, 3)) > 1_000_000)
    }

    /** What the sender makes: a zip with nothing squeezed, sealed; what the receiver does: opens, then reads the zip. */
    @Test
    fun aZipSurvivesSealingAndOpening() {
        val photo = ByteArray(300_000) { (it * 31).toByte() }
        val video = ByteArray(Parcel.PIECE * 3 + 7) { (it % 251).toByte() }
        val zipBytes = ByteArrayOutputStream().also { out ->
            ZipOutputStream(out).use { zip ->
                zip.setLevel(Deflater.NO_COMPRESSION)
                zip.putNextEntry(ZipEntry("a.jpg")); zip.write(photo); zip.closeEntry()
                zip.putNextEntry(ZipEntry("b.mp4")); zip.write(video); zip.closeEntry()
            }
        }.toByteArray()
        val key = Parcel.newFileKey()
        val sealed = ByteArrayOutputStream().also { Parcel.sealStream(key, ByteArrayInputStream(zipBytes), it) }.toByteArray()
        assertEquals(Parcel.sealedSize(zipBytes.size.toLong()), sealed.size.toLong())
        val opened = ByteArrayOutputStream().also { Parcel.openStream(key, ByteArrayInputStream(sealed), it) }.toByteArray()
        val got = LinkedHashMap<String, ByteArray>()
        ZipInputStream(ByteArrayInputStream(opened)).use { zin ->
            while (true) {
                val e = zin.nextEntry ?: break
                got[e.name] = zin.readBytes()
            }
        }
        assertEquals(listOf("a.jpg", "b.mp4"), got.keys.toList())
        assertTrue(photo.contentEquals(got["a.jpg"]))
        assertTrue(video.contentEquals(got["b.mp4"]))
        // stored, not squeezed: a little over the size of the files
        assertTrue(zipBytes.size < photo.size + video.size + 2000)
    }
}
