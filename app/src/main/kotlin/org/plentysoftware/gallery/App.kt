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
        // (and to keep your look and settings, so a new phone gets the same Plenty Gallery)
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(
            org.plentysoftware.gallery.plenty.PhotoShares.KIND to getString(R.string.pg_sync_kind),
            org.plentysoftware.gallery.plenty.GallerySync.SETTINGS to getString(R.string.pg_sync_settings_kind),
        )
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done ->
            org.plentysoftware.gallery.plenty.PhotoShares.maybeSync(c, force) { problem ->
                org.fossify.commons.helpers.ensureBackgroundThread {
                    // sealed photos and videos waiting for this phone (and this phone's inbox key given to the server)
                    org.plentysoftware.gallery.parcels.PhotoParcels.checkQuietly(c, force)
                    val settings = org.plentysoftware.gallery.plenty.GallerySync.syncOnce(c, force)
                    done(problem ?: settings)
                }
            }
        }
        org.plentysoftware.connect.Connect.onLeft = { c ->
            org.plentysoftware.gallery.plenty.GallerySync.forget(c)
            org.plentysoftware.gallery.parcels.PhotoParcels.forget(c)
        }
        // Gallery's own settings (in the shared "Prefs" file) with their defaults, so a settings file, Move your data
        // and phone sync give a new phone every one of them, not only the ones it has already set
        org.plentysoftware.settings.PlentySettingsFile.addDefaults(org.plentysoftware.settings.PlentySettingsFile.MAIN_FILE, org.plentysoftware.gallery.plenty.PlentyPrefs.DEFAULTS)
        // this phone's own, in Move and phone sync too (not only Plenty Connect, see GallerySync): its folders, what it
        // shows for now, and the hidden-folder lock (its password lives here only; a file turning the lock on with no
        // password here would lock folders for good)
        org.plentysoftware.settings.PlentySettingsFile.phoneOnly(
            org.plentysoftware.settings.PlentySettingsFile.MAIN_FILE,
            org.plentysoftware.gallery.helpers.TEMP_FOLDER_PATH, org.plentysoftware.gallery.helpers.LAST_FILEPICKER_PATH,
            org.plentysoftware.gallery.helpers.TEMPORARILY_SHOW_HIDDEN, org.plentysoftware.gallery.helpers.TEMPORARILY_SHOW_EXCLUDED,
            org.plentysoftware.gallery.helpers.EXCLUDED_PASSWORD_PROTECTION, org.plentysoftware.gallery.helpers.EXCLUDED_PASSWORD_HASH,
            org.plentysoftware.gallery.helpers.EXCLUDED_PROTECTION_TYPE, org.plentysoftware.gallery.helpers.HIDE_FOLDER_TOOLTIP_SHOWN,
        )
        // Other ways to sync (your other phone, a folder): albums and settings, never the photos themselves
        org.plentysoftware.sync.PlentySync.register(this, org.plentysoftware.gallery.plenty.GalleryPhoneSync)
        org.plentysoftware.gallery.plenty.GallerySync.watch(this)
        // the recycle bin is Gallery's own (photos keep their place on the phone until it's emptied): the shared
        // "It's in the recycle bin" notice opens and empties this one
        org.plentysoftware.bin.PlentyBin.opener = { a -> a.startActivity(android.content.Intent(a, org.plentysoftware.gallery.plenty.BinActivity::class.java)) }
        org.plentysoftware.bin.PlentyBin.emptier = { c -> org.plentysoftware.gallery.plenty.Bin.emptyAll(c) }
        org.plentysoftware.gallery.plenty.PhotoShares.channels(this)
        org.plentysoftware.gallery.parcels.PhotoParcels.channels(this)
    }
}
