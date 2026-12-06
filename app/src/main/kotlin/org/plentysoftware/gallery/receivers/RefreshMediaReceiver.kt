package org.plentysoftware.gallery.receivers

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import org.fossify.commons.helpers.REFRESH_PATH
import org.plentysoftware.gallery.extensions.addPathToDB

class RefreshMediaReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val path = try {
            intent.getStringExtra(REFRESH_PATH)
        } catch (_: Exception) {
            null
        } ?: return
        // Plenty: other apps (a file manager) say a photo changed; only a photo or video in shared storage, never one
        // of Gallery's own files (the recycle bin, its settings)
        if (!path.startsWith("/") || path.length > 4096 || !org.plentysoftware.security.PlentyInbound.allowedPath(context, path)) return
        val p = org.plentysoftware.gallery.plenty.Formats
        if (!p.isPhoto(path) && !p.isVideo(path) && !p.isRaw(path) && !path.endsWith(".gif", true) && !path.endsWith(".svg", true)) return
        context.addPathToDB(path)
    }
}
