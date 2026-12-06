package org.plentysoftware.gallery.plenty

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.provider.MediaStore
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.REAL_FILE_PATH
import org.plentysoftware.gallery.helpers.PATH
import org.plentysoftware.security.PlentyInbound
import org.plentysoftware.security.PlentyInside

/**
 * The doors other apps can open (view, edit, crop, set as wallpaper): a link or path handed in by another app must
 * never point at Plenty Gallery's own files (its settings, the recycle bin, what it keeps for Plenty Connect), or the
 * app would show, change or send them on that app's behalf. Gallery's own screens mark their intents
 * ([PlentyInside.mark]), so the recycle bin still opens in the viewer.
 */
object Inbound {
    /** Whether [intent]'s link, paths and save-to link are all fine to use. Shows a short note and returns false if not. */
    fun check(a: Activity, intent: Intent? = a.intent): Boolean {
        if (intent == null || PlentyInside.isMarked(intent)) return true
        val ok = try {
            PlentyInbound.allowed(a, intent.data) &&
                PlentyInbound.allowedPath(a, intent.getStringExtra(PATH)) &&
                PlentyInbound.allowedPath(a, intent.getStringExtra(REAL_FILE_PATH)) &&
                outputOk(a, intent)
        } catch (_: Exception) {
            false
        }
        if (!ok) a.toast(org.fossify.commons.R.string.unknown_error_occurred)
        return ok
    }

    /** Whether a path worked out from another app's link (its file on the phone) may be opened. */
    fun pathOk(a: Activity, path: String?): Boolean = PlentyInside.isMarked(a.intent) || PlentyInbound.allowedPath(a, path)

    /** Where a crop is saved (MediaStore.EXTRA_OUTPUT): never into Gallery's own files or its own provider. */
    private fun outputOk(a: Activity, intent: Intent): Boolean {
        @Suppress("DEPRECATION")
        val out = intent.extras?.get(MediaStore.EXTRA_OUTPUT) as? Uri ?: return true
        return PlentyInbound.allowed(a, out)
    }
}
