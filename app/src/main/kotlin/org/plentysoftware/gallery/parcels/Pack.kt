package org.plentysoftware.gallery.parcels

/**
 * What goes in a parcel: every photo and video of one send in a single zip (nothing squeezed), so a whole album is
 * one parcel for the server, not one for each photo. The sealed name says how many of each are inside, so the
 * pickup notice can say so before anything is downloaded ("gallery-p12-v2.zip"). Pure code: no Android in here.
 */
object Pack {
    /** The most one parcel may hold: the server's usual limit (an admin can set it lower, and the server says so). */
    const val MAX_BYTES = 2L * 1024 * 1024 * 1024

    /** The most files unpacked from one parcel. */
    const val MAX_FILES = 1000

    private val NAME = Regex("^gallery-p(\\d{1,6})-v(\\d{1,6})\\.zip$")

    data class Counts(val photos: Int, val videos: Int) {
        val total get() = photos + videos
    }

    fun name(photos: Int, videos: Int) = "gallery-p$photos-v$videos.zip"

    /** The counts in a parcel's name, or null if it isn't one sent by Plenty Gallery (it's then left alone). */
    fun parse(name: String): Counts? = NAME.matchEntire(name)?.let { Counts(it.groupValues[1].toInt(), it.groupValues[2].toInt()) }

    /** A name for a file inside the zip: no folders, and one that isn't used yet ("a.jpg", then "a (2).jpg"). */
    fun entryName(wanted: String, used: MutableSet<String>): String {
        val clean = Parcel.safeName(wanted.substringAfterLast('/').substringAfterLast('\\'), "photo.jpg")
        var name = clean
        val dot = clean.lastIndexOf('.').takeIf { it > 0 }
        val base = if (dot != null) clean.substring(0, dot) else clean
        val ext = if (dot != null) clean.substring(dot) else ""
        var n = 2
        while (!used.add(name.lowercase())) name = "$base ($n)$ext".also { n++ }
        return name
    }

    /** A zip's size is a little over the files' (each entry's header, and a few bytes for each block): room to say no early. */
    fun zipSizeFor(total: Long, files: Int): Long = total + total / 1000 + files * 512L + 1024

    fun fits(total: Long, files: Int): Boolean = Parcel.sealedSize(zipSizeFor(total, files)) <= MAX_BYTES
}
