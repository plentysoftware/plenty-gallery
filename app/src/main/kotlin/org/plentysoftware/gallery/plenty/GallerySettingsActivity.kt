package org.plentysoftware.gallery.plenty

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import org.fossify.commons.extensions.toast
import org.plentysoftware.connect.Connect
import org.plentysoftware.gallery.BuildConfig
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.ExcludedFoldersActivity
import org.plentysoftware.gallery.activities.HiddenFoldersActivity
import org.plentysoftware.gallery.activities.IncludedFoldersActivity
import org.plentysoftware.gallery.activities.MediaActivity
import org.plentysoftware.gallery.activities.SettingsActivity
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.extensions.config
import org.plentysoftware.gallery.helpers.DIRECTORY
import org.plentysoftware.gallery.helpers.RECYCLE_BIN
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages

/** Plenty Gallery's settings: the same pages, names and order as every Plenty app, with Gallery's own first. */
class GallerySettingsActivity : SimpleActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { PlentyPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        FOLDERS -> folders()
        VIEWING -> viewing()
        EDITING -> editing()
        NOTIFY -> notify()
        ABOUT -> about()
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(PhotoShares.KIND to s(R.string.pg_sync_kind)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                PhotoShares.maybeSync(this, force = true) { problem ->
                    runOnUiThread {
                        toast(problem ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                        if (!isDestroyed) screen.draw()
                    }
                }
            },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.pg_ic_photos,
            description = s(R.string.pg_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.pg_gallery), listOf(
                        SettingsRow.Page(s(R.string.pg_s_folders), R.drawable.pg_ic_albums, FOLDERS, summary = {
                            val n = config.excludedFolders.size
                            if (n == 0) null else resources.getQuantityString(R.plurals.pg_n_left_out, n, n)
                        }),
                        SettingsRow.Page(s(R.string.pg_s_viewing), R.drawable.pg_ic_photos, VIEWING, summary = { resources.getQuantityString(R.plurals.pg_n_across, prefs.columns, prefs.columns) }),
                        SettingsRow.Page(s(R.string.pg_s_editing), R.drawable.pg_ic_edit, EDITING, summary = { s(if (prefs.editCopy) R.string.pg_s_edit_copy else R.string.pg_s_edit_original) }),
                        SettingsRow.Action(s(R.string.pg_s_hidden), s(R.string.pg_s_hidden_info), icon = org.fossify.commons.R.drawable.plenty_ic_lock) { a ->
                            a.startActivity(Intent(a, HiddenFoldersActivity::class.java))
                        },
                    )
                ),
            ),
            notificationRows = listOf(
                SettingsRow.Page(s(R.string.pg_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, NOTIFY),
            ),
            notifications = false,
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
            openBin = { a -> a.startActivity(Intent(a, MediaActivity::class.java).putExtra(DIRECTORY, RECYCLE_BIN)) },
        )
    }

    private fun folders() = SettingsPage(
        FOLDERS, s(R.string.pg_s_folders), R.drawable.pg_ic_albums, s(R.string.pg_s_folders_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.pg_s_exclude), s(R.string.pg_s_exclude_info), value = { config.excludedFolders.size.toString() }) { a ->
                        a.startActivity(Intent(a, ExcludedFoldersActivity::class.java))
                    },
                    SettingsRow.Action(s(R.string.pg_s_include), s(R.string.pg_s_include_info), value = { config.includedFolders.size.toString() }) { a ->
                        a.startActivity(Intent(a, IncludedFoldersActivity::class.java))
                    },
                    SettingsRow.Toggle(s(R.string.pg_s_show_hidden), s(R.string.pg_s_show_hidden_info), { config.showHiddenMedia }, { config.showHiddenMedia = it }),
                )
            ),
            SettingsSection(
                s(R.string.pg_recycle_bin), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_use_bin), s(R.string.pg_s_use_bin_info), { config.useRecycleBin }, { config.useRecycleBin = it }),
                    SettingsRow.Action(s(R.string.pg_s_open_bin), visible = { config.useRecycleBin }) { a ->
                        a.startActivity(Intent(a, MediaActivity::class.java).putExtra(DIRECTORY, RECYCLE_BIN))
                    },
                )
            ),
        )
    )

    private fun viewing() = SettingsPage(
        VIEWING, s(R.string.pg_s_viewing), R.drawable.pg_ic_photos, s(R.string.pg_s_viewing_desc), listOf(
            SettingsSection(
                s(R.string.pg_photos), listOf(
                    SettingsRow.Choice(s(R.string.pg_columns), null, { (2..6).map { it to resources.getQuantityString(R.plurals.pg_n_across, it, it) } }, { prefs.columns }, { prefs.columns = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_memories), s(R.string.pg_s_memories_info), { prefs.memories }, { prefs.memories = it }),
                )
            ),
            SettingsSection(
                s(R.string.pg_s_viewer), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_max_brightness), null, { config.maxBrightness }, { config.maxBrightness = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_black_background), null, { config.blackBackground }, { config.blackBackground = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_autoplay), null, { config.autoplayVideos }, { config.autoplayVideos = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_loop), null, { config.loopVideos }, { config.loopVideos = it }),
                    SettingsRow.Action(s(R.string.pg_s_all_options), s(R.string.pg_s_all_options_info)) { a -> a.startActivity(Intent(a, SettingsActivity::class.java)) },
                )
            ),
        )
    )

    private fun editing() = SettingsPage(
        EDITING, s(R.string.pg_s_editing), R.drawable.pg_ic_edit, s(R.string.pg_s_editing_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Choice(s(R.string.pg_s_edit_save), s(R.string.pg_s_edit_save_info), {
                        listOf(true to s(R.string.pg_s_edit_copy), false to s(R.string.pg_s_edit_original))
                    }, { prefs.editCopy }, { prefs.editCopy = it }),
                )
            ),
        )
    )

    private fun notify() = SettingsPage(
        NOTIFY, s(R.string.pg_notification_settings), org.fossify.commons.R.drawable.plenty_ic_bell, s(R.string.pg_notify_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Note(s(if (Connect.client(this).isJoined) R.string.pg_notify_note else R.string.pg_notify_note_not_joined)),
                    SettingsRow.Action(s(R.string.pg_android_notifications), s(R.string.pg_android_notifications_info), icon = org.fossify.commons.R.drawable.plenty_ic_bell) { a ->
                        SharedPages.openNotificationSettings(a)
                    },
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.pg_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.pg_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.pg_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.pg_licence), value = { "GPL-3.0" }) { link(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.pg_source_code), value = { REPO.removePrefix("https://") }) { link(it, REPO) },
                    SettingsRow.Action(s(R.string.pg_privacy_policy)) { link(it, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                )
            ),
            SettingsSection(s(R.string.pg_thanks), listOf(SettingsRow.Note(s(R.string.pg_credits)))),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.pg_privacy)))),
        )
    )

    private fun link(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val FOLDERS = "folders"
        const val VIEWING = "viewing"
        const val EDITING = "editing"
        const val NOTIFY = "notify"
        const val ABOUT = "about"
        const val REPO = "https://github.com/plentysoftware/plenty-gallery"
    }
}
