package org.plentysoftware.gallery.plenty

import android.app.Activity
import android.graphics.Bitmap
import android.view.Gravity
import android.view.ViewGroup
import android.widget.CheckBox
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import org.fossify.commons.extensions.formatSize
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.extensions.shareMediaPaths
import org.plentysoftware.gallery.parcels.PhotoParcels
import org.plentysoftware.share.PlentyExport
import org.plentysoftware.share.PlentyFiles
import org.plentysoftware.share.PlentyLan
import org.plentysoftware.share.SendOnce
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.PlentyAlertBuilder
import org.plentysoftware.ui.PlentyDialogs
import java.io.File
import java.util.zip.CRC32
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/**
 * Sharing photos, the Plenty way: to your family through your own Plenty Connect server (sealed parcels, so big videos work), to someone next to you with a
 * QR code (phone to phone over the Wi-Fi), or to any other app. Always full quality; the location can be taken out.
 */
object ShareSheet {
    fun show(a: Activity, paths: List<String>) {
        if (paths.isEmpty()) return
        val prefs = PlentyPrefs(a)
        val dp = { v: Int -> PlentyUi.dp(a, v) }
        val ink = a.getProperTextColor()
        val size = paths.sumOf { File(it).length() }
        val box = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(dp(20), dp(4), dp(20), dp(8)) }
        var dialog: AlertDialog? = null
        fun label(t: String) = PlentyUi.text(a, t.uppercase(), 0.75f, bold = true).apply {
            alpha = 0.7f
            letterSpacing = 0.06f
            setPadding(dp(2), dp(16), 0, dp(8))
        }
        fun row(icon: Int, title: String, sub: String, onClick: () -> Unit) = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(56)
            setPadding(dp(4), dp(6), dp(4), dp(6))
            addView(ImageView(a).apply {
                setImageResource(icon)
                imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
            }, LinearLayout.LayoutParams(dp(26), dp(26)).apply { marginEnd = dp(16) })
            addView(LinearLayout(a).apply {
                orientation = LinearLayout.VERTICAL
                addView(PlentyUi.text(a, title, 1f, bold = true))
                addView(PlentyUi.text(a, sub, 0.85f).apply { alpha = 0.75f })
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            isClickable = true
            isFocusable = true
            val tv = android.util.TypedValue()
            a.theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
            foreground = a.getDrawable(tv.resourceId)
            contentDescription = "$title. $sub"
            setOnClickListener { onClick() }
        }

        box.addView(PlentyUi.text(a, a.getString(R.string.pg_share_size, size.formatSize()), 0.9f).apply { alpha = 0.8f })
        val strip = CheckBox(a).apply {
            text = a.getString(R.string.pg_strip_location)
            isChecked = prefs.stripLocation
            setTextColor(ink)
            setOnCheckedChangeListener { _, on -> prefs.stripLocation = on }
        }

        // your family, on your own server
        if (Connect.client(a).isJoined) {
            box.addView(label(a.getString(R.string.pg_share_family)))
            val people = PhotoShares.people(a)
            val picked = LinkedHashSet<String>()
            val sendBtn = TextView(a)
            val chips = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL }
            fun draw() {
                chips.removeAllViews()
                val everyone = picked.isEmpty()
                (listOf("" to a.getString(R.string.pg_everyone)) + people).forEach { (id, name) ->
                    val on = if (id.isEmpty()) everyone else id in picked
                    chips.addView(LinearLayout(a).apply {
                        orientation = LinearLayout.VERTICAL
                        gravity = Gravity.CENTER_HORIZONTAL
                        setPadding(dp(4), 0, dp(4), 0)
                        addView(PlentyUi.avatar(a, if (id.isEmpty()) "∗" else name, null, 48, ring = if (on) PlentyTheme.buttonColor(a) else 0))
                        addView(PlentyUi.text(a, name, 0.8f, bold = on).apply { gravity = Gravity.CENTER; maxLines = 1 })
                        contentDescription = name + if (on) ", " + a.getString(R.string.pg_selected) else ""
                        isSelected = on
                        isClickable = true
                        isFocusable = true
                        setOnClickListener {
                            if (id.isEmpty()) picked.clear() else if (!picked.remove(id)) picked.add(id)
                            draw()
                        }
                    })
                }
                sendBtn.text = a.getString(R.string.pg_send_to, if (picked.isEmpty()) a.getString(R.string.pg_everyone) else people.filter { it.first in picked }.joinToString(", ") { it.second })
            }
            box.addView(android.widget.HorizontalScrollView(a).apply { isHorizontalScrollBarEnabled = false; addView(chips) })
            sendBtn.apply {
                gravity = Gravity.CENTER
                textSize = 15f
                setTypeface(typeface, android.graphics.Typeface.BOLD)
                val accent = PlentyTheme.buttonColor(a)
                setTextColor(PlentyTheme.onColor(accent))
                background = PlentyUi.rounded(a, accent, 16)
                minHeight = dp(48)
                setPadding(dp(16), dp(8), dp(16), dp(8))
                setOnClickListener {
                    dialog?.dismiss()
                    sendFamily(a, paths, picked.toList(), strip.isChecked)
                }
            }
            draw()
            box.addView(sendBtn, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(10) })
            val familyInfo = PlentyUi.text(a, a.getString(R.string.pg_share_family_info), 0.8f).apply { alpha = 0.7f; setPadding(0, dp(6), 0, 0) }
            box.addView(familyInfo)
            // who can be sent sealed photos (and big videos) is asked of the server in the background
            ensureBackgroundThread {
                val sealed = PhotoParcels.sealedPeople(a)
                if (sealed != null && sealed.isNotEmpty()) a.runOnUiThread {
                    val without = people.filter { it.first !in sealed }.map { it.second }
                    familyInfo.text = a.getString(R.string.pg_parcel_family_info) +
                        if (without.isEmpty()) "" else "\n" + a.getString(R.string.pg_parcel_family_plain, without.joinToString(", "))
                }
            }
        }

        box.addView(label(a.getString(R.string.pg_share_nearby)))
        box.addView(row(R.drawable.pg_ic_qr, a.getString(R.string.pg_share_qr), a.getString(R.string.pg_share_qr_info)) {
            dialog?.dismiss()
            nearby(a, paths, strip.isChecked)
        })
        box.addView(label(a.getString(R.string.pg_share_other)))
        box.addView(row(R.drawable.pg_ic_share, a.getString(R.string.pg_share_apps), a.getString(R.string.pg_share_apps_info)) {
            dialog?.dismiss()
            otherApps(a, paths, strip.isChecked)
        })
        box.addView(strip, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(12) })
        box.addView(PlentyUi.text(a, a.getString(R.string.pg_full_quality), 0.8f).apply { alpha = 0.7f; setPadding(dp(4), dp(2), 0, 0) })

        dialog = PlentyAlertBuilder(a)
            .setTitle(a.resources.getQuantityString(R.plurals.pg_share_n, paths.size, paths.size))
            .setView(ScrollView(a).apply { addView(box) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .show()
    }

    private fun sendFamily(a: Activity, paths: List<String>, to: List<String>, strip: Boolean) {
        val progress = PlentyAlertBuilder(a).setTitle(R.string.pg_sending).setMessage(a.getString(R.string.pg_sending_n, 0, paths.size)).setCancelable(false).show()
        var shown = ""
        ensureBackgroundThread {
            val out = PhotoParcels.send(a, paths, to, strip) { text ->
                // only when the words change (sealing and sending report every few KB)
                if (text != shown) {
                    shown = text
                    a.runOnUiThread { progress.setMessage(text) }
                }
            }
            a.runOnUiThread {
                progress.dismiss()
                if (out.problem) PlentyDialogs.show(a, a.getString(R.string.pg_share_failed), out.message, a.getString(org.fossify.commons.R.string.ok), {})
                else a.toast(out.message)
            }
        }
    }

    /** The photos to another app (Messages, email...), the location taken out first if asked. */
    private fun otherApps(a: Activity, paths: List<String>, strip: Boolean) {
        if (!strip) {
            a.shareMediaPaths(ArrayList(paths))
            return
        }
        ensureBackgroundThread {
            File(a.cacheDir, "send").deleteRecursively()
            val copies = paths.map { Saver.withoutLocation(a, File(it)).path }
            a.runOnUiThread { a.shareMediaPaths(ArrayList(copies)) }
        }
    }

    /**
     * Phone to phone: the photos in one .zip (stored as they are, nothing squeezed), offered on this phone's Wi-Fi with a
     * one-time key in the QR code. The other phone scans it in Plenty Gallery (More › Receive photos) and the photos
     * land in Pictures/Plenty Gallery/Received.
     */
    private fun nearby(a: Activity, paths: List<String>, strip: Boolean) {
        a.toast(R.string.pg_preparing)
        ensureBackgroundThread {
            val zip = try {
                PlentyFiles.temp(a, ".zip").also { f -> pack(a, paths, strip, f) }
            } catch (e: Exception) {
                a.runOnUiThread { a.toast(e.message ?: a.getString(R.string.pg_share_failed)) }
                return@ensureBackgroundThread
            }
            val sender = PlentyLan.send(a.packageName, a.getString(R.string.pg_n_photos_from_gallery, paths.size), PlentyExport("photos.zip", "application/zip", zip)) {
                a.runOnUiThread { a.toast(R.string.pg_nearby_done) }
                zip.delete()
            }
            a.runOnUiThread {
                if (sender == null) {
                    a.toast(org.fossify.commons.R.string.plenty_move_no_wifi)
                    zip.delete()
                    return@runOnUiThread
                }
                val pad = PlentyUi.dp(a, 20)
                val qr: Bitmap? = SendOnce.qr(sender.offer.link(), PlentyUi.dp(a, 260))
                val box = LinearLayout(a).apply {
                    orientation = LinearLayout.VERTICAL
                    setPadding(pad, 0, pad, 0)
                    addView(ImageView(a).apply { setImageBitmap(qr); adjustViewBounds = true; contentDescription = a.getString(R.string.pg_qr_desc) })
                    addView(PlentyUi.text(a, a.getString(R.string.pg_nearby_hint), 0.9f).apply { setPadding(0, pad / 2, 0, 0) })
                }
                PlentyAlertBuilder(a).setTitle(R.string.pg_share_qr).setView(box)
                    .setPositiveButton(org.fossify.commons.R.string.plenty_done, null)
                    .setOnDismissListener { sender.stop() }
                    .show()
            }
        }
    }

    /** The photos as a .zip, each stored (not compressed: photos don't get smaller, and nothing is changed). */
    fun pack(a: Activity, paths: List<String>, strip: Boolean, dest: File) {
        val used = HashSet<String>()
        ZipOutputStream(dest.outputStream().buffered(256 * 1024)).use { zip ->
            zip.setMethod(ZipOutputStream.STORED)
            for (p in paths) {
                val src = File(p)
                if (!src.exists()) continue
                val f = if (strip) Saver.withoutLocation(a, src) else src
                var name = Saver.safe(src.name, "photo.jpg")
                var n = 2
                while (!used.add(name)) name = src.nameWithoutExtension + " ($n)." + src.extension.also { n++ }
                val crc = CRC32()
                f.inputStream().buffered().use { i ->
                    val buf = ByteArray(256 * 1024)
                    while (true) {
                        val r = i.read(buf)
                        if (r < 0) break
                        crc.update(buf, 0, r)
                    }
                }
                val e = ZipEntry(name).apply {
                    method = ZipEntry.STORED
                    size = f.length()
                    compressedSize = f.length()
                    this.crc = crc.value
                    time = src.lastModified()
                }
                zip.putNextEntry(e)
                f.inputStream().use { it.copyTo(zip, 256 * 1024) }
                zip.closeEntry()
                if (f != src) f.delete()
            }
        }
    }
}
