package org.plentysoftware.gallery

import com.github.ajalt.reprint.core.Reprint
import com.squareup.picasso.Downloader
import com.squareup.picasso.Picasso
import okhttp3.Request
import okhttp3.Response
import org.fossify.commons.FossifyApp

class App : FossifyApp() {

    override val isAppLockFeatureAvailable = true

    override fun onCreate() {
        super.onCreate()
        Reprint.initialize(this)
        Picasso.setSingletonInstance(Picasso.Builder(this).downloader(object : Downloader {
            override fun load(request: Request) = Response.Builder().build()

            override fun shutdown() {}
        }).build())
        // Plenty: Settings › Your data, and photos from another phone
        org.plentysoftware.share.PlentyData.app = org.plentysoftware.gallery.plenty.GalleryData
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.pg_privacy_title) to getString(R.string.pg_privacy)
        // Plenty Connect is only for sharing photos with your family: nothing is backed up there
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(org.plentysoftware.gallery.plenty.PhotoShares.KIND to getString(R.string.pg_sync_kind))
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> org.plentysoftware.gallery.plenty.PhotoShares.maybeSync(c, force, done) }
        // the recycle bin is Gallery's own (photos keep their place on the phone until it's emptied)
        org.plentysoftware.bin.PlentyBin.opener = { a ->
            a.startActivity(android.content.Intent(a, org.plentysoftware.gallery.activities.MediaActivity::class.java)
                .putExtra(org.plentysoftware.gallery.helpers.DIRECTORY, org.plentysoftware.gallery.helpers.RECYCLE_BIN))
        }
        org.plentysoftware.gallery.plenty.PhotoShares.channels(this)
    }
}
