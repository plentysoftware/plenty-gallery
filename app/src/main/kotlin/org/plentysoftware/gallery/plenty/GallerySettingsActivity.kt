package org.plentysoftware.gallery.plenty

import android.content.Intent
import android.os.Bundle
import org.plentysoftware.connect.Connect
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
import org.plentysoftware.settings.PlentyPermissions
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages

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
        // Your data with Gallery's own note (Plenty Connect keeps only its settings); an old link to Advanced opens it too
        SharedPages.YOUR_DATA, SharedPages.ADVANCED, OLD_DATA -> SharedPages.yourData(this, note = s(R.string.pg_data_note), description = s(R.string.pg_data_desc))
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, listOf(SettingsSection(s(R.string.pg_privacy_title), listOf(SettingsRow.Note(s(R.string.pg_privacy))))))
        HELP -> help()
        ConnectPage.ID -> connect()
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        SharedPages.makeItYoursExtras = { c -> GalleryWidgets.sections(c) }
        return SharedPages.main(
            context = this,
            icon = R.drawable.pg_ic_photos,
            description = s(R.string.pg_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.pg_gallery), listOf(
                        SettingsRow.Page(s(R.string.pg_s_viewing), R.drawable.pg_ic_photos, VIEWING),
                        SettingsRow.Page(s(R.string.pg_s_videos), R.drawable.pg_ic_video, VIDEOS),
                        SettingsRow.Page(s(R.string.pg_s_editing), R.drawable.pg_ic_edit, EDITING),
                        SettingsRow.Page(s(R.string.pg_s_folders), R.drawable.pg_ic_albums, FOLDERS),
                        SettingsRow.Action(s(R.string.pg_s_hidden), icon = org.fossify.commons.R.drawable.plenty_ic_lock) { a ->
                            a.startActivity(Intent(a, HiddenFoldersActivity::class.java))
                        },
                    )
                ),
            ),
            notificationsPage = NOTIFY,
            permissions = permissions(),
            helpUrl = "$REPO#help",
            helpPage = HELP,
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                whatsNewUrl = "$REPO/releases",
                credits = listOf(
                    "Fossify Gallery" to "https://github.com/FossifyOrg/Gallery",
                    "AndroidX Media3" to "https://developer.android.com/media/media3",
                    "NextLib (FFmpeg)" to "https://github.com/anilbeesetti/nextlib",
                    "Android Image Cropper" to "https://github.com/CanHub/Android-Image-Cropper",
                    "Image Toolbox" to "https://github.com/T8RIN/ImageToolbox",
                ),
                extra = listOf(
                    SettingsRow.Action(s(R.string.pg_privacy_policy)) { a -> SharedPages.openLink(a, org.plentysoftware.welcome.PlentyWelcome.PRIVACY_URL) },
                ),
            ),
            openBin = { a -> a.startActivity(Intent(a, BinActivity::class.java)) },
        )
    }

    /**
     * The Permissions page: what the manifest asks for, in Gallery's words, and the two Gallery needs that Android
     * keeps elsewhere: where photos were taken, and changing photos without asking each time.
     */
    private fun permissions(): List<PlentyPermissions.Need> {
        PlentyPermissions.why = mapOf(
            PlentyPermissions.PHOTOS to s(R.string.pg_perm_photos_why),
            PlentyPermissions.ALL_FILES to s(R.string.pg_perm_all_files_why),
            PlentyPermissions.NOTIFICATIONS to s(R.string.pg_perm_notifications_why),
        )
        val out = ArrayList(PlentyPermissions.declared(this))
        if (android.os.Build.VERSION.SDK_INT >= 29) out.add(
            PlentyPermissions.runtime(this, "media_location", listOf(android.Manifest.permission.ACCESS_MEDIA_LOCATION), s(R.string.pg_perm_location), s(R.string.pg_perm_location_why))
        )
        if (android.os.Build.VERSION.SDK_INT >= 31) out.add(
            PlentyPermissions.Need(
                "manage_media", s(R.string.pg_perm_manage_media), s(R.string.pg_perm_manage_media_why),
                { c -> android.provider.MediaStore.canManageMedia(c) },
            ) { a ->
                try {
                    a.startActivity(Intent(android.provider.Settings.ACTION_REQUEST_MANAGE_MEDIA, android.net.Uri.fromParts("package", a.packageName, null)))
                } catch (_: Exception) {
                    SharedPages.openAppDetails(a)
                }
            }
        )
        return out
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

    /** Notifications: what Gallery tells you about (photos from your family), then Android's settings for it. */
    private fun notify() = SharedPages.notifications(
        this, NOTIFY, s(R.string.pg_notify_desc), listOf(
            SettingsSection(null, listOf(SettingsRow.Note(s(if (Connect.client(this).isJoined) R.string.pg_notify_note else R.string.pg_notify_note_not_joined)))),
        ),
    )

    // ---------------------------------------------------------------------------------------------- Plenty Connect and your data

    /**
     * The shared Plenty Connect page, with what it does (and doesn't do) for Plenty Gallery: it never backs up photos,
     * it only sends the ones you share to your family, and keeps your look and settings. Sync now runs the sync the
     * app registered with ConnectSync (photos sent to you, then your settings) and shows how it went.
     */
    private fun connect(): SettingsPage = ConnectPage.page(
        activity = this,
        kinds = listOf(PhotoShares.KIND to s(R.string.pg_sync_kind), GallerySync.SETTINGS to s(R.string.pg_sync_settings_kind)),
        // only if the shared Sync now can't start this time: a sync a few seconds from now
        syncNow = { org.plentysoftware.connect.ConnectSync.soon(this) },
        redraw = { screen.draw() },
        description = s(R.string.pg_connect_desc),
        note = s(R.string.pg_connect_note),
    )

    // ---------------------------------------------------------------------------------------------- help

    /** Help: questions and answers, then Send feedback (email or GitHub, the shared one) and the README. */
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
                    SettingsRow.Action(s(org.fossify.commons.R.string.plenty_send_feedback), icon = org.fossify.commons.R.drawable.plenty_ic_feedback) { a -> SharedPages.sendFeedback(a) },
                    SettingsRow.Action(s(R.string.pg_help_readme), icon = org.fossify.commons.R.drawable.plenty_ic_help) { a -> SharedPages.openLink(a, "$REPO#readme") },
                )
            ),
        )
    )

    companion object {
        const val VIEWING = "viewing"
        const val VIDEOS = "videos"
        const val EDITING = "editing"
        const val FOLDERS = "folders"
        const val NOTIFY = "notify"
        /** Gallery's own Your data page before 0.20.0: an old link opens the shared one. */
        const val OLD_DATA = "gallery_data"
        const val HELP = "help"
        const val REPO = "https://github.com/plentysoftware/plenty-gallery"
    }
}

/** Make it yours › Widgets: the folder widget, put on the home screen from here (or from the home screen's own list). */
object GalleryWidgets {
    fun sections(c: android.content.Context): List<SettingsSection> = listOf(
        SettingsSection(
            c.getString(R.string.pg_widgets), listOf(
                SettingsRow.Action(c.getString(R.string.pg_widget_add), c.getString(R.string.pg_widget_add_info), icon = R.drawable.pg_ic_albums) { a -> add(a) },
            )
        )
    )

    private fun add(a: android.app.Activity) {
        val manager = android.appwidget.AppWidgetManager.getInstance(a)
        val provider = android.content.ComponentName(a, org.plentysoftware.gallery.helpers.MyWidgetProvider::class.java)
        val asked = try {
            manager.isRequestPinAppWidgetSupported && manager.requestPinAppWidget(provider, null, null)
        } catch (_: Exception) {
            false
        }
        if (!asked) org.plentysoftware.ui.PlentyDialogs.show(a, a.getString(R.string.pg_widget_add), a.getString(R.string.pg_widget_by_hand), a.getString(org.fossify.commons.R.string.plenty_got_it), {})
    }
}
