package org.plentysoftware.gallery.plenty

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.connect.Connect
import org.plentysoftware.gallery.BuildConfig
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.ExcludedFoldersActivity
import org.plentysoftware.gallery.activities.HiddenFoldersActivity
import org.plentysoftware.gallery.activities.IncludedFoldersActivity
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.extensions.config
import org.plentysoftware.gallery.helpers.ROTATE_BY_ASPECT_RATIO
import org.plentysoftware.gallery.helpers.ROTATE_BY_DEVICE_ROTATION
import org.plentysoftware.gallery.helpers.ROTATE_BY_SYSTEM_SETTING
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose

/**
 * Plenty Gallery's settings: the same pages, names and order as every Plenty app, with Gallery's own first, each in
 * the order you'd look for them (what you see, then videos, then editing, then where photos come from).
 */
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
        VIEWING -> viewing()
        VIDEOS -> videos()
        EDITING -> editing()
        FOLDERS -> folders()
        NOTIFY -> notify()
        DATA -> yourData()
        HELP -> help()
        ABOUT -> about()
        ConnectPage.ID -> connect()
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        val page = SharedPages.main(
            context = this,
            icon = R.drawable.pg_ic_photos,
            description = s(R.string.pg_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.pg_gallery), listOf(
                        SettingsRow.Page(s(R.string.pg_s_viewing), R.drawable.pg_ic_photos, VIEWING, summary = { resources.getQuantityString(R.plurals.pg_n_across, prefs.columns, prefs.columns) }),
                        SettingsRow.Page(s(R.string.pg_s_videos), R.drawable.pg_ic_video, VIDEOS, summary = { s(if (prefs.livePhotos) R.string.pg_s_videos_live_on else R.string.pg_s_videos_live_off) }),
                        SettingsRow.Page(s(R.string.pg_s_editing), R.drawable.pg_ic_edit, EDITING, summary = { s(if (prefs.editCopy) R.string.pg_s_edit_copy else R.string.pg_s_edit_original) }),
                        SettingsRow.Page(s(R.string.pg_s_folders), R.drawable.pg_ic_albums, FOLDERS, summary = {
                            val n = config.excludedFolders.size
                            if (n == 0) null else resources.getQuantityString(R.plurals.pg_n_left_out, n, n)
                        }),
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
            dataPage = DATA,
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
            openBin = { a -> a.startActivity(Intent(a, BinActivity::class.java)) },
        )
        // Help is a page in the app, Send feedback asks how (email or GitHub), and the settings file lives in Your
        // data (Advanced had nothing else in it). Workarounds until the shared code does these for every app (asked
        // of the Plenty Connect chat, 5 Dec 2026): then pass helpPage and drop this.
        val help = s(org.fossify.commons.R.string.plenty_help)
        val feedback = s(org.fossify.commons.R.string.plenty_send_feedback)
        val advanced = s(org.fossify.commons.R.string.plenty_advanced)
        val sections = page.sections.map { sec ->
            SettingsSection(sec.label, sec.rows.mapNotNull { row ->
                when (row.title) {
                    help -> SettingsRow.Page(help, org.fossify.commons.R.drawable.plenty_ic_help, HELP)
                    feedback -> SettingsRow.Action(feedback, icon = org.fossify.commons.R.drawable.plenty_ic_feedback) { a -> Feedback.ask(a) }
                    advanced -> if (row is SettingsRow.Page) null else row
                    else -> row
                }
            })
        }
        return SettingsPage(page.id, page.title, page.icon, page.description, sections, page.shape)
    }

    // ---------------------------------------------------------------------------------------------- Gallery's own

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
                    SettingsRow.Toggle(s(R.string.pg_s_black_background), s(R.string.pg_s_black_background_info), { config.blackBackground }, { config.blackBackground = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_max_brightness), s(R.string.pg_s_max_brightness_info), { config.maxBrightness }, { config.maxBrightness = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_hide_bars), s(R.string.pg_s_hide_bars_info), { config.hideSystemUI }, { config.hideSystemUI = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_details), s(R.string.pg_s_details_info), { config.showExtendedDetails }, { config.showExtendedDetails = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_keep_on), s(R.string.pg_s_keep_on_info), { config.keepScreenOn }, { config.keepScreenOn = it }),
                    SettingsRow.Choice(s(R.string.pg_s_rotation), s(R.string.pg_s_rotation_info), {
                        listOf(
                            ROTATE_BY_SYSTEM_SETTING to s(R.string.pg_s_rotation_system),
                            ROTATE_BY_DEVICE_ROTATION to s(R.string.pg_s_rotation_phone),
                            ROTATE_BY_ASPECT_RATIO to s(R.string.pg_s_rotation_photo),
                        )
                    }, { config.screenRotation }, { config.screenRotation = it }),
                )
            ),
            SettingsSection(
                s(R.string.pg_s_zoom), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_sharpest), s(R.string.pg_s_sharpest_info), { config.showHighestQuality }, { config.showHighestQuality = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_one_to_one), s(R.string.pg_s_one_to_one_info), { config.allowOneToOneZoom }, { config.allowOneToOneZoom = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_swipe_down), s(R.string.pg_s_swipe_down_info), { config.allowDownGesture }, { config.allowDownGesture = it }),
                )
            ),
        )
    )

    private fun videos() = SettingsPage(
        VIDEOS, s(R.string.pg_s_videos), R.drawable.pg_ic_video, s(R.string.pg_s_videos_desc), listOf(
            SettingsSection(
                s(R.string.pg_s_videos_label), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_autoplay), null, { config.autoplayVideos }, { config.autoplayVideos = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_loop), null, { config.loopVideos }, { config.loopVideos = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_remember), s(R.string.pg_s_remember_info), { config.rememberLastVideoPosition }, { config.rememberLastVideoPosition = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_video_gestures), s(R.string.pg_s_video_gestures_info), { config.allowVideoGestures }, { config.allowVideoGestures = it }),
                    SettingsRow.Note(s(R.string.pg_s_clips_note)),
                )
            ),
            SettingsSection(
                s(R.string.pg_s_live_label), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_live_play), s(R.string.pg_s_live_play_info), { prefs.livePhotos }, { prefs.livePhotos = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_live_hide), s(R.string.pg_s_live_hide_info), { prefs.hideLiveVideos }, { prefs.hideLiveVideos = it }),
                )
            ),
            SettingsSection(s(R.string.pg_s_formats_label), listOf(SettingsRow.Note(s(R.string.pg_s_formats_note)))),
        )
    )

    private fun editing() = SettingsPage(
        EDITING, s(R.string.pg_s_editing), R.drawable.pg_ic_edit, s(R.string.pg_s_editing_desc), listOf(
            SettingsSection(
                s(R.string.pg_s_editing_photos), listOf(
                    SettingsRow.Choice(s(R.string.pg_s_edit_save), s(R.string.pg_s_edit_save_info), {
                        listOf(true to s(R.string.pg_s_edit_copy), false to s(R.string.pg_s_edit_original))
                    }, { prefs.editCopy }, { prefs.editCopy = it }),
                )
            ),
            SettingsSection(s(R.string.pg_s_editing_videos), listOf(SettingsRow.Note(s(R.string.pg_s_edit_video_note)))),
        )
    )

    private fun folders() = SettingsPage(
        FOLDERS, s(R.string.pg_s_folders), R.drawable.pg_ic_albums, s(R.string.pg_s_folders_desc), listOf(
            SettingsSection(
                s(R.string.pg_s_which_folders), listOf(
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
                s(R.string.pg_s_files_label), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_keep_dates), s(R.string.pg_s_keep_dates_info), { config.keepLastModified }, { config.keepLastModified = it }),
                    SettingsRow.Toggle(s(R.string.pg_s_delete_empty), s(R.string.pg_s_delete_empty_info), { config.deleteEmptyFolders }, { config.deleteEmptyFolders = it }),
                )
            ),
            SettingsSection(
                s(R.string.pg_recycle_bin), listOf(
                    SettingsRow.Toggle(s(R.string.pg_s_use_bin), s(R.string.pg_s_use_bin_info), { config.useRecycleBin }, { config.useRecycleBin = it }),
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

    // ---------------------------------------------------------------------------------------------- Plenty Connect and your data

    /** The shared Plenty Connect page, with what it does (and doesn't do) for Plenty Gallery at the top. */
    private fun connect(): SettingsPage {
        val page = ConnectPage.page(
            activity = this,
            kinds = listOf(PhotoShares.KIND to s(R.string.pg_sync_kind), GallerySync.SETTINGS to s(R.string.pg_sync_settings_kind)),
            syncNow = {
                toast(org.fossify.commons.R.string.plenty_connect_syncing)
                PhotoShares.maybeSync(this, force = true) { problem ->
                    ensureBackgroundThread {
                        val settings = GallerySync.syncOnce(this, force = true)
                        runOnUiThread {
                            toast(problem ?: settings ?: s(org.fossify.commons.R.string.plenty_connect_sync_done))
                            if (!isDestroyed) screen.draw()
                        }
                    }
                }
            },
            redraw = { screen.draw() },
        )
        val note = SettingsSection(s(R.string.pg_connect_label), listOf(SettingsRow.Note(s(R.string.pg_connect_note))))
        return SettingsPage(page.id, page.title, page.icon, s(R.string.pg_connect_desc), listOf(note) + page.sections, page.shape)
    }

    /**
     * Your data: what it's for in Plenty Gallery (photos are just files on the phone), moving it (the shared rows), then
     * the settings file and what's kept on this phone.
     */
    private fun yourData() = SettingsPage(
        DATA, s(org.fossify.commons.R.string.plenty_your_data), org.fossify.commons.R.drawable.plenty_ic_data, s(R.string.pg_data_desc), listOf(
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.pg_data_note))) + SharedPages.moveSection(this).rows.filter { it !is SettingsRow.Note }),
            SettingsSection(
                s(org.fossify.commons.R.string.plenty_settings_file_label), listOf(
                    SettingsRow.Action(title = s(org.fossify.commons.R.string.plenty_export_settings), info = s(org.fossify.commons.R.string.plenty_export_settings_info), icon = org.fossify.commons.R.drawable.plenty_ic_backup) { a ->
                        PlentySettingsFile.export(a)
                    },
                    SettingsRow.Action(title = s(org.fossify.commons.R.string.plenty_import_settings), info = s(org.fossify.commons.R.string.plenty_import_settings_info), icon = org.fossify.commons.R.drawable.plenty_ic_import) { a ->
                        PlentySettingsFile.import(a)
                    },
                )
            ),
            SettingsSection(
                s(org.fossify.commons.R.string.plenty_storage_label), listOf(
                    SettingsRow.Action(title = s(org.fossify.commons.R.string.plenty_whats_stored), info = s(org.fossify.commons.R.string.plenty_whats_stored_info)) { a ->
                        PlentySettingsFile.showStored(a)
                    },
                    SettingsRow.Action(title = s(org.fossify.commons.R.string.plenty_reset_settings), info = s(org.fossify.commons.R.string.plenty_reset_settings_info), danger = true) { a ->
                        PlentySettingsFile.reset(a)
                    },
                )
            ),
        ),
    )

    // ---------------------------------------------------------------------------------------------- help and about

    private fun help() = SettingsPage(
        HELP, s(org.fossify.commons.R.string.plenty_help), org.fossify.commons.R.drawable.plenty_ic_help, s(R.string.pg_help_desc), listOf(
            SettingsSection(s(R.string.pg_help_photos_q), listOf(SettingsRow.Note(s(R.string.pg_help_photos_a)))),
            SettingsSection(s(R.string.pg_help_edit_q), listOf(SettingsRow.Note(s(R.string.pg_help_edit_a)))),
            SettingsSection(s(R.string.pg_help_video_q), listOf(SettingsRow.Note(s(R.string.pg_help_video_a)))),
            SettingsSection(s(R.string.pg_help_live_q), listOf(SettingsRow.Note(s(R.string.pg_help_live_a)))),
            SettingsSection(s(R.string.pg_help_share_q), listOf(SettingsRow.Note(s(R.string.pg_help_share_a)))),
            SettingsSection(s(R.string.pg_help_connect_q), listOf(SettingsRow.Note(s(R.string.pg_help_connect_a)))),
            SettingsSection(s(R.string.pg_help_bin_q), listOf(SettingsRow.Note(s(R.string.pg_help_bin_a)))),
            SettingsSection(s(R.string.pg_help_missing_q), listOf(SettingsRow.Note(s(R.string.pg_help_missing_a)))),
            SettingsSection(
                s(R.string.pg_help_more_q), listOf(
                    SettingsRow.Note(s(R.string.pg_help_more_a)),
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_send_feedback), icon = org.fossify.commons.R.drawable.plenty_ic_feedback) { a -> Feedback.ask(a) },
                    SettingsRow.Action(s(R.string.pg_help_readme), icon = org.fossify.commons.R.drawable.plenty_ic_help) { a -> link(a, "$REPO#readme") },
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.pg_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.pg_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.pg_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.pg_whats_new)) { link(it, "$REPO/releases/tag/v${BuildConfig.VERSION_NAME}") },
                    SettingsRow.Action(s(R.string.pg_made_by), value = { "Plenty Software" }) { link(it, "https://apps.plentysoftware.org") },
                    SettingsRow.Action(s(R.string.pg_licence), value = { "GPL-3.0" }) { link(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.pg_source_code), value = { REPO.removePrefix("https://") }) { link(it, REPO) },
                    SettingsRow.Action(s(R.string.pg_privacy_policy)) { link(it, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                )
            ),
            SettingsSection(s(R.string.pg_thanks), listOf(SettingsRow.Note(s(R.string.pg_credits)))),
            SettingsSection(s(R.string.pg_privacy_title), listOf(SettingsRow.Note(s(R.string.pg_privacy)))),
        )
    )

    private fun link(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val VIEWING = "viewing"
        const val VIDEOS = "videos"
        const val EDITING = "editing"
        const val FOLDERS = "folders"
        const val NOTIFY = "notify"
        const val DATA = "gallery_data"
        const val HELP = "help"
        const val ABOUT = "about"
        const val REPO = "https://github.com/plentysoftware/plenty-gallery"
    }
}

/** Send feedback: an email (what most people have) or a GitHub issue (for people with an account). */
object Feedback {
    const val EMAIL = "support@plentysoftware.org"

    fun ask(a: Activity) {
        PlentyDialogs.choose(a, a.getString(org.fossify.commons.R.string.plenty_send_feedback), a.getString(R.string.pg_feedback_how), listOf(
            PlentyChoice(a.getString(R.string.pg_feedback_email), EMAIL) { email(a) },
            PlentyChoice(a.getString(R.string.pg_feedback_github), a.getString(R.string.pg_feedback_github_info)) {
                try {
                    a.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(GallerySettingsActivity.REPO + "/issues/new")))
                } catch (_: Exception) {
                    a.toast(org.fossify.commons.R.string.no_app_found)
                }
            },
        ))
    }

    /** What helps with a problem: which version, which phone, which Android. Nothing else is added. */
    fun details() = "Plenty Gallery ${BuildConfig.VERSION_NAME} · ${Build.MANUFACTURER} ${Build.MODEL} · Android ${Build.VERSION.RELEASE}"

    private fun email(a: Activity) {
        val i = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:")).apply {
            putExtra(Intent.EXTRA_EMAIL, arrayOf(EMAIL))
            putExtra(Intent.EXTRA_SUBJECT, a.getString(R.string.pg_feedback_subject, BuildConfig.VERSION_NAME))
            putExtra(Intent.EXTRA_TEXT, "\n\n\n— " + details())
        }
        try {
            a.startActivity(i)
        } catch (_: Exception) {
            // no email app: the address, ready to paste
            val cm = a.getSystemService(android.content.ClipboardManager::class.java)
            cm?.setPrimaryClip(android.content.ClipData.newPlainText(EMAIL, EMAIL))
            PlentyDialogs.show(a, a.getString(R.string.pg_feedback_no_app), a.getString(R.string.pg_feedback_no_app_info, EMAIL), a.getString(org.fossify.commons.R.string.ok), {})
        }
    }
}
