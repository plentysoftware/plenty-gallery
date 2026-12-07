package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.graphics.Typeface
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.recyclerview.widget.GridLayoutManager
import androidx.recyclerview.widget.RecyclerView
import com.bumptech.glide.Glide
import com.bumptech.glide.load.engine.DiskCacheStrategy
import com.bumptech.glide.signature.ObjectKey
import org.fossify.commons.extensions.beGone
import org.fossify.commons.extensions.beVisible
import org.fossify.commons.extensions.deleteFiles
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.isAccessibleWithSAFSdk30
import org.fossify.commons.extensions.needsStupidWritePermissions
import org.fossify.commons.extensions.recycleBinPath
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.helpers.SORT_BY_DATE_TAKEN
import org.fossify.commons.helpers.SORT_DESCENDING
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.MediaActivity
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.activities.ViewPagerActivity
import org.plentysoftware.gallery.asynctasks.GetMediaAsynctask
import org.plentysoftware.gallery.extensions.config
import org.plentysoftware.gallery.extensions.deleteDBPath
import org.plentysoftware.gallery.extensions.getCachedMedia
import org.plentysoftware.gallery.extensions.getFavoritePaths
import org.plentysoftware.gallery.extensions.mediaDB
import org.plentysoftware.gallery.extensions.movePathsInRecycleBin
import org.plentysoftware.gallery.extensions.updateFavorite
import org.plentysoftware.gallery.helpers.DIRECTORY
import org.fossify.commons.helpers.FAVORITES
import org.plentysoftware.gallery.helpers.PATH
import org.plentysoftware.gallery.helpers.RECYCLE_BIN
import org.plentysoftware.gallery.helpers.SHOW_ALL
import org.plentysoftware.gallery.helpers.SHOW_FAVORITES
import org.plentysoftware.gallery.helpers.SHOW_RECYCLE_BIN
import org.plentysoftware.gallery.helpers.getPermissionsToRequest
import org.fossify.commons.extensions.hasAllPermissions
import org.plentysoftware.gallery.models.Medium
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import java.io.File

/**
 * Plenty Gallery: Photos (every photo and video, newest first, by day, with memories at the top), Albums (each
 * folder, and Favourites and the recycle bin), Favourites, and Settings along the bottom bar. Everything stays on the
 * phone. Tapping a photo opens it in the full viewer; holding one starts picking several.
 */
class HomeActivity : SimpleActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var bottomBar: PlentyBottomBar
    private lateinit var list: RecyclerView
    private lateinit var empty: LinearLayout
    private val prefs by lazy { PlentyPrefs(this) }
    private var tab = PHOTOS
    private var all: List<Medium> = emptyList()
    /** iPhone live photos' videos, by their photo's path without its extension (lower case). */
    private var livePairs: Map<String, Medium> = emptyMap()
    private var favourites: Set<String> = emptySet()
    private var query = ""
    private var kind = "all"
    private val picked = LinkedHashSet<String>()
    private var loading = false
    private var fetching: GetMediaAsynctask? = null
    private var asked = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Settings was a tab before 0.20.0: it's the cog at the top now
        tab = savedInstanceState?.getString("tab")?.takeIf { it in setOf(PHOTOS, ALBUMS, FAVOURITES) } ?: PHOTOS
        Plenty.firstRun(this)
        Bin.cleanOld(this)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        bottomBar = PlentyBottomBar(this)
        val content = FrameLayout(this)
        list = RecyclerView(this).apply {
            clipToPadding = false
            setPadding(Plenty.dp(this@HomeActivity, 4), Plenty.dp(this@HomeActivity, 4), Plenty.dp(this@HomeActivity, 4), Plenty.dp(this@HomeActivity, 8))
            itemAnimator = null
        }
        empty = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(Plenty.dp(this@HomeActivity, 32), 0, Plenty.dp(this@HomeActivity, 32), 0)
            visibility = View.GONE
        }
        content.addView(list, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        content.addView(empty, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(bottomBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        bottomBar.setTabs(
            listOf(
                PlentyBottomBar.Tab(PHOTOS, R.drawable.pg_ic_photos, getString(R.string.pg_photos)),
                PlentyBottomBar.Tab(ALBUMS, R.drawable.pg_ic_albums, getString(R.string.pg_albums)),
                PlentyBottomBar.Tab(FAVOURITES, R.drawable.pg_ic_heart, getString(R.string.pg_favourites)),
            ),
            tab,
        )
        bottomBar.onSelect = { id ->
            picked.clear()
            tab = id
            draw()
        }
        // the last photos clear of the bottom bar, the navigation bar and a tablet's taskbar
        PlentyUi.padForBottomBar(list, bottomBar)
        bottomBar.onReselect = { list.smoothScrollToPosition(0) }
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab)
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        bottomBar.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        list.setBackgroundColor(getProperBackgroundColor())
        // asked once each time the app opens (Android's own prompt, then a note on how to allow it); never in a loop
        if (hasAllPermissions(getPermissionsToRequest())) load()
        else if (!asked) {
            asked = true
            requestMediaPermissions(enableRationale = true) { load() }
        }
        draw()
        PhotoShares.maybeSync(this)
        // opened from "… sent you photos": show what's waiting
        if (intent.getBooleanExtra(org.plentysoftware.gallery.parcels.PhotoParcels.EXTRA_PICK_UP, false)) {
            intent.removeExtra(org.plentysoftware.gallery.parcels.PhotoParcels.EXTRA_PICK_UP)
            org.plentysoftware.gallery.parcels.PhotoParcels.pickUp(this)
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }

    override fun onDestroy() {
        super.onDestroy()
        fetching?.stopFetching()
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        when {
            picked.isNotEmpty() -> {
                picked.clear()
                draw()
            }
            topBar.isSearching -> topBar.clearSearch()
            tab != PHOTOS -> {
                tab = PHOTOS
                bottomBar.select(PHOTOS)
                draw()
            }
            else -> @Suppress("DEPRECATION") super.onBackPressed()
        }
    }

    // ---------------------------------------------------------------------------------------------- loading

    /** What's on the phone: the copy kept from last time straight away, then a fresh look. */
    private fun load() {
        if (loading) return
        loading = true
        getCachedMedia("", callback = { cached ->
            val media = cached.filterIsInstance<Medium>()
            runOnUiThread {
                if (all.isEmpty() && media.isNotEmpty()) shown(media)
                fetch()
            }
        })
    }

    private fun fetch() {
        fetching?.stopFetching()
        fetching = GetMediaAsynctask(applicationContext, "", isPickImage = false, isPickVideo = false, showAll = true) { items ->
            val media = items.filterIsInstance<Medium>()
            ensureBackgroundThread {
                try {
                    mediaDB.insertAll(ArrayList(media))
                } catch (_: Exception) {
                }
            }
            runOnUiThread {
                loading = false
                shown(media)
            }
        }
        @Suppress("DEPRECATION")
        fetching?.execute()
    }

    private fun shown(media: List<Medium>) {
        val kept = media.filter { !it.path.startsWith(recycleBinPath) }
        // an iPhone live photo's video plays with its photo, so it isn't shown on its own as well
        val paths = kept.mapTo(HashSet()) { it.path.lowercase() }
        livePairs = if (prefs.hideLiveVideos) kept.filter { m ->
            m.isVideo() && m.path.endsWith(".mov", true) && m.size < 60_000_000L &&
                listOf(".heic", ".jpg", ".jpeg").any { paths.contains(m.path.substring(0, m.path.length - 4).lowercase() + it) }
        }.associateBy { it.path.substring(0, it.path.length - 4).lowercase() } else emptyMap()
        val hidden = livePairs.values.mapTo(HashSet()) { it.path }
        all = kept.filter { it.path !in hidden }.sortedByDescending { Plenty.whenTaken(it) }
        ensureBackgroundThread {
            val fav = getFavoritePaths().toSet()
            runOnUiThread {
                favourites = fav
                draw()
            }
        }
        draw()
    }

    // ---------------------------------------------------------------------------------------------- drawing

    private fun draw() {
        if (isFinishing || isDestroyed) return
        if (picked.isEmpty() && backShown) remakeBar()
        topBar.clearActions()
        topBar.slot.removeAllViews()
        topBar.slot.setPadding(0, 0, 0, 0)
        if (picked.isNotEmpty()) {
            drawPicking()
        } else {
            topBar.setTitle(getString(when (tab) {
                ALBUMS -> R.string.pg_albums
                FAVOURITES -> R.string.pg_favourites
                else -> R.string.pg_photos
            }))
            topBar.setSubtitle(null)
            topBar.addAction(R.drawable.pg_ic_more, getString(R.string.pg_more)) { v -> more(v) }
            // Settings: the cog at the top right, as in every Plenty app
            topBar.addAction(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.pg_settings)) {
                startActivity(Intent(this, GallerySettingsActivity::class.java))
            }
            if (topBar.searchField == null) topBar.enableSearch(getString(R.string.pg_search)) { q -> if (q != query) { query = q; draw() } }.also { if (query.isNotEmpty()) it.setText(query) }
            if (tab == PHOTOS) topBar.setChips(listOf("all" to getString(R.string.pg_chip_all), "photos" to getString(R.string.pg_chip_photos), "videos" to getString(R.string.pg_chip_videos)), kind) { kind = it; draw() }
        }
        topBar.colour()
        when (tab) {
            ALBUMS -> drawAlbums()
            FAVOURITES -> drawGrid(visible().filter { it.path in favourites }, memories = false, emptyText = R.string.pg_no_favourites)
            else -> drawGrid(visible(), memories = query.isEmpty() && kind == "all", emptyText = R.string.pg_no_photos)
        }
    }

    /** Back on a main page after picking: a fresh top bar (the main pages have no back button). */
    private fun remakeBar() {
        val parent = topBar.parent as? ViewGroup ?: return
        val i = parent.indexOfChild(topBar)
        parent.removeView(topBar)
        topBar = PlentyTopBar(this)
        parent.addView(topBar, i, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        backShown = false
        topBar.post { androidx.core.view.ViewCompat.requestApplyInsets(topBar) }
    }

    private var backShown = false

    private fun drawPicking() {
        if (!backShown) {
            topBar.showBack {
                picked.clear()
                draw()
            }
            backShown = true
        }
        topBar.setTitle(resources.getQuantityString(R.plurals.pg_picked, picked.size, picked.size))
        topBar.setSubtitle(null)
        topBar.addAction(R.drawable.pg_ic_share, getString(R.string.pg_share)) { ShareSheet.show(this, picked.toList()) }
        val allFav = picked.all { it in favourites }
        topBar.addAction(if (allFav) R.drawable.pg_ic_heart_filled else R.drawable.pg_ic_heart, getString(if (allFav) R.string.pg_unfavourite else R.string.pg_favourite)) { toggleFavourite(!allFav) }
        topBar.addAction(org.fossify.commons.R.drawable.ic_delete_vector, getString(R.string.pg_delete)) { delete() }
    }

    private fun visible(): List<Medium> = all.filter { m ->
        (kind == "all" || (kind == "videos") == m.isVideo()) &&
            (query.isEmpty() || m.name.contains(query, true) || m.parentPath.substringAfterLast('/').contains(query, true) || Plenty.dayTitle(this, Plenty.whenTaken(m)).contains(query, true))
    }

    private fun showEmpty(text: Int, icon: Int) {
        list.beGone()
        empty.removeAllViews()
        empty.addView(ImageView(this).apply {
            setImageResource(icon)
            imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(this@HomeActivity))
            alpha = 0.8f
        }, LinearLayout.LayoutParams(Plenty.dp(this, 64), Plenty.dp(this, 64)))
        empty.addView(PlentyUi.text(this, getString(text), 1.05f).apply { gravity = Gravity.CENTER; setPadding(0, Plenty.dp(this@HomeActivity, 14), 0, 0) })
        empty.beVisible()
    }

    private fun drawGrid(media: List<Medium>, memories: Boolean, emptyText: Int) {
        if (media.isEmpty()) {
            if (!loading || all.isNotEmpty()) showEmpty(emptyText, if (tab == FAVOURITES) R.drawable.pg_ic_heart else R.drawable.pg_ic_photos)
            return
        }
        empty.beGone()
        list.beVisible()
        val cols = prefs.columns
        val rows = ArrayList<Row>()
        if (memories) Memories.find(this, all).takeIf { it.isNotEmpty() }?.let { rows.add(Row.Memories(it)) }
        var day = ""
        for (m in media) {
            val title = Plenty.dayTitle(this, Plenty.whenTaken(m))
            if (title != day) {
                day = title
                rows.add(Row.Header(title))
            }
            rows.add(Row.Photo(m))
        }
        val adapter = (list.adapter as? GridAdapter) ?: GridAdapter().also { list.adapter = it }
        val glm = (list.layoutManager as? GridLayoutManager)?.takeIf { it.spanCount == cols } ?: GridLayoutManager(this, cols).also { list.layoutManager = it }
        glm.spanSizeLookup = object : GridLayoutManager.SpanSizeLookup() {
            override fun getSpanSize(position: Int) = if (adapter.rows.getOrNull(position) is Row.Photo) 1 else cols
        }
        adapter.set(rows)
    }

    private fun drawAlbums() {
        val albums = Albums.from(this, all, favourites).filter { query.isEmpty() || it.name.contains(query, true) }
        if (albums.isEmpty()) {
            showEmpty(R.string.pg_no_photos, R.drawable.pg_ic_albums)
            return
        }
        empty.beGone()
        list.beVisible()
        val cols = (resources.configuration.screenWidthDp / 170).coerceIn(2, 5)
        val adapter = (list.adapter as? GridAdapter) ?: GridAdapter().also { list.adapter = it }
        val glm = (list.layoutManager as? GridLayoutManager)?.takeIf { it.spanCount == cols } ?: GridLayoutManager(this, cols).also { list.layoutManager = it }
        glm.spanSizeLookup = object : GridLayoutManager.SpanSizeLookup() {
            override fun getSpanSize(position: Int) = if (adapter.rows.getOrNull(position) is Row.Album) 1 else cols
        }
        adapter.set(albums.map { Row.Album(it) })
    }

    // ---------------------------------------------------------------------------------------------- actions

    private fun open(m: Medium) {
        val i = org.plentysoftware.security.PlentyInside.mark(Intent(this, ViewPagerActivity::class.java).putExtra(PATH, m.path))
        when (tab) {
            FAVOURITES -> i.putExtra(SHOW_FAVORITES, true)
            else -> i.putExtra(Plenty.ALL, true)
        }
        startActivity(i)
    }

    private fun openAlbum(a: Albums.Album) {
        if (a.path == RECYCLE_BIN) {
            startActivity(Intent(this, BinActivity::class.java))
            return
        }
        startActivity(Intent(this, MediaActivity::class.java).putExtra(DIRECTORY, a.path))
    }

    private fun pick(m: Medium) {
        if (!picked.remove(m.path)) picked.add(m.path)
        draw()
    }

    private fun toggleFavourite(on: Boolean) {
        val paths = picked.toList()
        ensureBackgroundThread {
            paths.forEach { p ->
                updateFavorite(p, on)
                try {
                    mediaDB.updateFavorite(p, on)
                } catch (_: Exception) {
                }
            }
            val fav = getFavoritePaths().toSet()
            // favourites are what's kept of an album on your other phone (Other ways to sync)
            org.plentysoftware.sync.PlentySync.soon(applicationContext)
            runOnUiThread {
                favourites = fav
                picked.clear()
                toast(if (on) R.string.pg_added_favourites else R.string.pg_removed_favourites)
                draw()
            }
        }
    }

    /** Into the recycle bin (Settings › Viewing and folders can turn it off), as Fossify's folder screen does it. */
    private fun delete() {
        val paths = ArrayList(picked)
        if (paths.isEmpty()) return
        // a live photo's video goes with it
        picked.forEach { p -> livePairs[p.substringBeforeLast('.').lowercase()]?.let { if (it.path !in paths) paths.add(it.path) } }
        val toBin = config.useRecycleBin
        val ask = if (toBin) R.plurals.pg_delete_bin_q else R.plurals.pg_delete_q
        PlentyDialogs.show(this, resources.getQuantityString(ask, picked.size, picked.size), getString(if (toBin) R.string.pg_delete_bin_info else R.string.pg_delete_info),
            getString(R.string.pg_delete), {
                val saf = paths.firstOrNull { needsStupidWritePermissions(it) } ?: paths.first()
                handleSAFDialog(saf) { ok ->
                    if (!ok) return@handleSAFDialog
                    val saf30 = paths.firstOrNull { isAccessibleWithSAFSdk30(it) } ?: paths.first()
                    checkManageMediaOrHandleSAFDialogSdk30(saf30) { ok30 ->
                        if (!ok30) return@checkManageMediaOrHandleSAFDialogSdk30
                        val items = paths.map { org.fossify.commons.models.FileDirItem(it, it.substringAfterLast('/')) }
                        val finish = {
                            deleteFiles(items) { done ->
                                ensureBackgroundThread { if (!toBin) paths.forEach { deleteDBPath(it) } }
                                runOnUiThread {
                                    if (!done) toast(org.fossify.commons.R.string.unknown_error_occurred)
                                    all = all.filter { it.path !in paths }
                                    picked.clear()
                                    draw()
                                    // the first time: where it went, for how long, and how to empty the bin
                                    if (toBin) org.plentysoftware.bin.PlentyBin.tellIfPending(this)
                                }
                            }
                        }
                        if (toBin) movePathsInRecycleBin(paths) { moved -> runOnUiThread { if (moved) finish() else toast(org.fossify.commons.R.string.unknown_error_occurred) } }
                        else finish()
                    }
                }
            }, getString(org.fossify.commons.R.string.cancel))
    }

    /** ⋮: the shared menu card under the button. */
    private fun more(anchor: View) {
        val items = ArrayList<PlentyListItem>()
        if (tab != ALBUMS) items.add(PlentyListItem(getString(R.string.pg_pick_several), getString(R.string.pg_pick_several_info)) {
            toast(R.string.pg_hold_to_pick)
        })
        items.add(PlentyListItem(getString(R.string.pg_columns), resources.getQuantityString(R.plurals.pg_n_across, prefs.columns, prefs.columns)) {
            PlentyDialogs.choose(this, getString(R.string.pg_columns), null, (2..6).map { n ->
                PlentyChoice(resources.getQuantityString(R.plurals.pg_n_across, n, n)) { prefs.columns = n; draw() }
            }, picked = prefs.columns - 2)
        })
        items.add(PlentyListItem(getString(R.string.pg_receive), getString(R.string.pg_receive_info), icon = R.drawable.pg_ic_qr) {
            org.plentysoftware.share.PlentyScanActivity.start(this, org.plentysoftware.share.PlentyScanActivity.RECEIVE)
        })
        if (org.plentysoftware.connect.Connect.client(this).isJoined) items.add(PlentyListItem(getString(R.string.pg_parcel_waiting), getString(R.string.pg_parcel_waiting_info), icon = R.drawable.pg_ic_photos) {
            org.plentysoftware.gallery.parcels.PhotoParcels.pickUp(this)
        })
        if (config.useRecycleBin) items.add(PlentyListItem(getString(R.string.pg_recycle_bin), icon = org.fossify.commons.R.drawable.plenty_ic_bin) {
            startActivity(Intent(this, BinActivity::class.java))
        })
        items.add(PlentyListItem(getString(R.string.pg_refresh)) { load() })
        PlentyMenu.show(anchor, items)
    }

    // ---------------------------------------------------------------------------------------------- the grid

    sealed class Row {
        class Header(val title: String) : Row()
        class Photo(val m: Medium) : Row()
        class Album(val a: Albums.Album) : Row()
        class Memories(val list: List<Memories.Memory>) : Row()
    }

    @SuppressLint("NotifyDataSetChanged")
    inner class GridAdapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        var rows: List<Row> = emptyList()
            private set

        fun set(r: List<Row>) {
            rows = r
            notifyDataSetChanged()
        }

        override fun getItemCount() = rows.size
        override fun getItemViewType(position: Int) = when (rows[position]) {
            is Row.Header -> 0
            is Row.Photo -> 1
            is Row.Album -> 2
            is Row.Memories -> 3
        }

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val c = parent.context
            val v: View = when (viewType) {
                0 -> TextView(c).apply {
                    textSize = 15f
                    setTypeface(typeface, Typeface.BOLD)
                    setTextColor(getProperTextColor())
                    setPadding(Plenty.dp(c, 10), Plenty.dp(c, 16), Plenty.dp(c, 10), Plenty.dp(c, 8))
                    androidx.core.view.ViewCompat.setAccessibilityHeading(this, true)
                }
                1 -> Tile(c)
                2 -> AlbumTile(c)
                else -> android.widget.HorizontalScrollView(c).apply {
                    isHorizontalScrollBarEnabled = false
                    addView(LinearLayout(c).apply { orientation = LinearLayout.HORIZONTAL; setPadding(Plenty.dp(c, 4), Plenty.dp(c, 6), Plenty.dp(c, 4), Plenty.dp(c, 4)) })
                }
            }
            v.layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            return object : RecyclerView.ViewHolder(v) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            when (val r = rows[position]) {
                is Row.Header -> (holder.itemView as TextView).text = r.title
                is Row.Photo -> (holder.itemView as Tile).bind(r.m, r.m.path in picked, r.m.path in favourites, picked.isNotEmpty())
                is Row.Album -> (holder.itemView as AlbumTile).bind(r.a)
                is Row.Memories -> {
                    val row = (holder.itemView as ViewGroup).getChildAt(0) as LinearLayout
                    row.removeAllViews()
                    r.list.forEach { mem -> row.addView(memoryCard(mem)) }
                }
            }
        }
    }

    private fun thumb(img: ImageView, m: Medium, size: Int) {
        Glide.with(img).load(m.path).signature(ObjectKey("${m.path}-${m.modified}")).diskCacheStrategy(DiskCacheStrategy.RESOURCE)
            .override(size).centerCrop().into(img)
    }

    /** One photo in the grid: square, softly rounded, a tick when picked, a heart for favourites, a video's length. */
    inner class Tile(c: Context) : FrameLayout(c) {
        private val img = ImageView(c).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
        // white on a dark pill, so it reads on any photo (WCAG 2.2: at least 4.5 to 1)
        private val badge = TextView(c).apply {
            textSize = 11f
            setTextColor(0xFFFFFFFF.toInt())
            setTypeface(typeface, Typeface.BOLD)
            background = PlentyUi.rounded(c, 0xB3000000.toInt(), 8)
            setPadding(Plenty.dp(c, 6), Plenty.dp(c, 1), Plenty.dp(c, 6), Plenty.dp(c, 1))
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        private val heart = ImageView(c).apply { setImageResource(R.drawable.pg_ic_heart_filled); imageTintList = android.content.res.ColorStateList.valueOf(0xFFFFFFFF.toInt()) }
        private val tick = ImageView(c).apply { setImageResource(org.fossify.commons.R.drawable.ic_check_circle_vector) }
        private var m: Medium? = null

        init {
            val gap = Plenty.dp(c, 2)
            setPadding(gap, gap, gap, gap)
            img.background = PlentyUi.rounded(c, PlentyTheme.mix(getProperTextColor(), getProperBackgroundColor(), 0.9f), 6)
            img.clipToOutline = true
            addView(img, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
            addView(badge, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, Plenty.dp(c, 5), Plenty.dp(c, 5)) })
            addView(heart, LayoutParams(Plenty.dp(c, 16), Plenty.dp(c, 16), Gravity.BOTTOM or Gravity.START).apply { setMargins(Plenty.dp(c, 6), 0, 0, Plenty.dp(c, 6)) })
            addView(tick, LayoutParams(Plenty.dp(c, 24), Plenty.dp(c, 24), Gravity.TOP or Gravity.END).apply { setMargins(0, Plenty.dp(c, 6), Plenty.dp(c, 6), 0) })
            isClickable = true
            isFocusable = true
            setOnClickListener { m?.let { if (picked.isNotEmpty()) pick(it) else open(it) } }
            setOnLongClickListener { m?.let { pick(it) }; true }
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) = super.onMeasure(widthMeasureSpec, widthMeasureSpec)

        private var pickingNow = false
        private var pickedNow = false

        // while picking, a screen reader hears a tick box (picked or not); otherwise a button that opens it
        override fun onInitializeAccessibilityNodeInfo(info: android.view.accessibility.AccessibilityNodeInfo) {
            super.onInitializeAccessibilityNodeInfo(info)
            if (pickingNow) {
                info.className = android.widget.CheckBox::class.java.name
                info.isCheckable = true
                info.isChecked = pickedNow
            } else info.className = android.widget.Button::class.java.name
            info.addAction(android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction(android.view.accessibility.AccessibilityNodeInfo.ACTION_LONG_CLICK, getString(R.string.pg_pick)))
        }

        fun bind(medium: Medium, isPicked: Boolean, isFav: Boolean, picking: Boolean) {
            m = medium
            thumb(img, medium, resources.displayMetrics.widthPixels / prefs.columns)
            badge.text = if (medium.isVideo() && medium.videoDuration > 0) Plenty.duration(medium.videoDuration) else if (medium.isVideo()) "▶" else if (medium.isGIF()) "GIF" else if (medium.path.substringBeforeLast('.').lowercase() in livePairs) getString(R.string.pg_live) else ""
            badge.visibility = if (badge.text.isEmpty()) View.GONE else View.VISIBLE
            pickingNow = picking
            pickedNow = isPicked
            heart.visibility = if (isFav) View.VISIBLE else View.GONE
            tick.visibility = if (picking) View.VISIBLE else View.GONE
            tick.alpha = if (isPicked) 1f else 0.45f
            tick.imageTintList = android.content.res.ColorStateList.valueOf(if (isPicked) PlentyTheme.buttonColor(context) else 0xFFFFFFFF.toInt())
            img.scaleX = if (isPicked) 0.86f else 1f
            img.scaleY = if (isPicked) 0.86f else 1f
            contentDescription = listOfNotNull(
                getString(if (medium.isVideo()) R.string.pg_video else R.string.pg_photo),
                if (medium.isVideo() && medium.videoDuration > 0) Plenty.duration(medium.videoDuration) else null,
                if (medium.isGIF()) "GIF" else null,
                if (medium.path.substringBeforeLast('.').lowercase() in livePairs) getString(R.string.pg_live) else null,
                Plenty.dayTitle(context, Plenty.whenTaken(medium)),
                if (isFav) getString(R.string.pg_favourite) else null,
                if (isPicked) getString(R.string.pg_selected) else null,
            ).joinToString(", ")
        }
    }

    /** An album: its newest photo, softly rounded, with its name and how many under it. */
    inner class AlbumTile(c: Context) : LinearLayout(c) {
        private val img = ImageView(c).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
        private val icon = ImageView(c)
        private val name = PlentyUi.text(c, "", 0.95f, bold = true).apply { maxLines = 1; ellipsize = android.text.TextUtils.TruncateAt.END }
        private val count = PlentyUi.text(c, "", 0.8f).apply { alpha = 0.7f }
        private var a: Albums.Album? = null

        init {
            orientation = VERTICAL
            setPadding(Plenty.dp(c, 6), Plenty.dp(c, 6), Plenty.dp(c, 6), Plenty.dp(c, 10))
            val frame = object : FrameLayout(c) {
                override fun onMeasure(w: Int, h: Int) = super.onMeasure(w, w)
            }
            frame.background = PlentyUi.rounded(c, PlentyTheme.mix(getProperTextColor(), getProperBackgroundColor(), 0.88f), 16)
            frame.clipToOutline = true
            frame.addView(img, FrameLayout.LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
            frame.addView(icon, FrameLayout.LayoutParams(Plenty.dp(c, 40), Plenty.dp(c, 40), Gravity.CENTER))
            addView(frame, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
            addView(name.apply { setPadding(Plenty.dp(c, 4), Plenty.dp(c, 8), 0, 0) })
            addView(count.apply { setPadding(Plenty.dp(c, 4), 0, 0, 0) })
            isClickable = true
            isFocusable = true
            setOnClickListener { a?.let { openAlbum(it) } }
        }

        fun bind(album: Albums.Album) {
            a = album
            name.text = album.name
            count.text = resources.getQuantityString(R.plurals.pg_n_items, album.count, album.count)
            val cover = album.cover
            if (cover != null) {
                icon.visibility = View.GONE
                thumb(img, cover, resources.displayMetrics.widthPixels / 2)
            } else {
                Glide.with(img).clear(img)
                img.setImageDrawable(null)
                icon.visibility = View.VISIBLE
                icon.setImageResource(album.icon)
                icon.imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(context))
            }
            contentDescription = "${album.name}, ${count.text}"
        }
    }

    /** A memory at the top of Photos: "1 year ago" on a picture from that day. */
    private fun memoryCard(mem: Memories.Memory): View {
        val c = this
        val w = Plenty.dp(c, 132)
        val card = FrameLayout(c).apply {
            background = PlentyUi.rounded(c, 0xFF333333.toInt(), 18)
            clipToOutline = true
            layoutParams = LinearLayout.LayoutParams(w, Plenty.dp(c, 176)).apply { setMargins(Plenty.dp(c, 4), 0, Plenty.dp(c, 4), 0) }
        }
        val img = ImageView(c).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
        card.addView(img, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        thumb(img, mem.cover, w * 2)
        card.addView(View(c).apply {
            background = android.graphics.drawable.GradientDrawable(android.graphics.drawable.GradientDrawable.Orientation.BOTTOM_TOP, intArrayOf(0xAA000000.toInt(), 0x00000000))
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, Plenty.dp(c, 80), Gravity.BOTTOM))
        card.addView(TextView(c).apply {
            text = mem.title
            textSize = 15f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(0xFFFFFFFF.toInt())
            setPadding(Plenty.dp(c, 12), 0, Plenty.dp(c, 12), Plenty.dp(c, 12))
        }, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        card.contentDescription = getString(R.string.pg_memory_x, mem.title, mem.items.size)
        card.isClickable = true
        card.setOnClickListener { open(mem.items.first()) }
        return card
    }

    companion object {
        const val PHOTOS = "photos"
        const val ALBUMS = "albums"
        const val FAVOURITES = "favourites"
        const val SETTINGS = "settings"
    }
}

/** Things every Plenty Gallery screen uses. */
object Plenty {
    /** An intent extra: open the viewer on every photo, not just the folder's. */
    const val ALL = "plenty_all"

    fun dp(c: Context, v: Int) = PlentyUi.dp(c, v)

    /** When it was taken (or, without that, when the file last changed). */
    fun whenTaken(m: Medium): Long = if (m.taken > 0) m.taken else m.modified

    /** "Today", "Yesterday", "Thursday 3 December", "3 December 2025". */
    fun dayTitle(c: Context, ms: Long): String {
        val zone = java.time.ZoneId.systemDefault()
        val d = java.time.Instant.ofEpochMilli(ms).atZone(zone).toLocalDate()
        val today = java.time.LocalDate.now(zone)
        return when {
            d == today -> c.getString(R.string.pg_today)
            d == today.minusDays(1) -> c.getString(R.string.pg_yesterday)
            d.isAfter(today.minusDays(7)) -> d.format(java.time.format.DateTimeFormatter.ofPattern("EEEE d MMMM"))
            d.year == today.year -> d.format(java.time.format.DateTimeFormatter.ofPattern("EEE d MMMM"))
            else -> d.format(java.time.format.DateTimeFormatter.ofPattern("d MMMM yyyy"))
        }
    }

    fun duration(seconds: Int): String = if (seconds >= 3600) "%d:%02d:%02d".format(seconds / 3600, seconds / 60 % 60, seconds % 60) else "%d:%02d".format(seconds / 60, seconds % 60)

    /**
     * The first time Plenty Gallery opens: every photo together sorted newest first (so the viewer's order matches
     * Photos), and Fossify's own sort left as it was for folders.
     */
    fun firstRun(c: Context) {
        val p = c.getSharedPreferences("plenty_gallery", Context.MODE_PRIVATE)
        if (p.getBoolean("set_up", false)) return
        c.config.saveCustomSorting(SHOW_ALL, SORT_BY_DATE_TAKEN or SORT_DESCENDING)
        c.config.saveFolderGrouping(SHOW_ALL, 0)
        p.edit().putBoolean("set_up", true).apply()
    }
}

/**
 * Plenty Gallery's own settings. They live in the same settings file as everything else (named plenty_gallery_…), so a
 * settings file, Move your data and Plenty Connect take them along with the rest; Fossify's own are in its config.
 */
class PlentyPrefs(c: Context) {
    private val p = c.getSharedPreferences("Prefs", Context.MODE_PRIVATE)

    init {
        // before 0.2.0 they had a file of their own: moved over once
        val old = c.getSharedPreferences("plenty_gallery", Context.MODE_PRIVATE)
        if (!p.getBoolean(MOVED, false)) {
            val e = p.edit()
            if (old.contains("columns")) e.putInt(COLUMNS, old.getInt("columns", 4))
            if (old.contains("edit_copy")) e.putBoolean(EDIT_COPY, old.getBoolean("edit_copy", true))
            if (old.contains("memories")) e.putBoolean(MEMORIES, old.getBoolean("memories", true))
            if (old.contains("strip_location")) e.putBoolean(STRIP_LOCATION, old.getBoolean("strip_location", true))
            e.putBoolean(MOVED, true).apply()
        }
    }

    var columns: Int
        get() = p.getInt(COLUMNS, 4).coerceIn(2, 6)
        set(v) = p.edit().putInt(COLUMNS, v.coerceIn(2, 6)).apply()
    /** Edits: a new copy beside the original (true), or the original changed. */
    var editCopy: Boolean
        get() = p.getBoolean(EDIT_COPY, true)
        set(v) = p.edit().putBoolean(EDIT_COPY, v).apply()
    var memories: Boolean
        get() = p.getBoolean(MEMORIES, true)
        set(v) = p.edit().putBoolean(MEMORIES, v).apply()
    var stripLocation: Boolean
        get() = p.getBoolean(STRIP_LOCATION, true)
        set(v) = p.edit().putBoolean(STRIP_LOCATION, v).apply()
    /** Live photos play once, without sound, when you open them. */
    var livePhotos: Boolean
        get() = p.getBoolean(LIVE, true)
        set(v) = p.edit().putBoolean(LIVE, v).apply()
    /** An iPhone live photo's video (IMG_1234.MOV beside IMG_1234.HEIC) is kept out of Photos: it plays with the photo. */
    var hideLiveVideos: Boolean
        get() = p.getBoolean(HIDE_LIVE_VIDEOS, true)
        set(v) = p.edit().putBoolean(HIDE_LIVE_VIDEOS, v).apply()

    companion object {
        const val COLUMNS = "plenty_gallery_columns"
        const val EDIT_COPY = "plenty_gallery_edit_copy"
        const val MEMORIES = "plenty_gallery_memories"
        const val STRIP_LOCATION = "plenty_gallery_strip_location"
        const val LIVE = "plenty_gallery_live_photos"
        const val HIDE_LIVE_VIDEOS = "plenty_gallery_hide_live_videos"
        // "was_" keeps it on this phone (never in a settings file or synced)
        private const val MOVED = "was_plenty_gallery_prefs_moved"

        /**
         * Every setting people can change in Plenty Gallery's own Settings pages, with its default (Gallery's own and
         * Fossify's, all in the shared "Prefs" file). Registered at start, so a new phone gets each one.
         */
        val DEFAULTS: Map<String, Any> = mapOf(
            COLUMNS to 4, EDIT_COPY to true, MEMORIES to true, STRIP_LOCATION to true, LIVE to true, HIDE_LIVE_VIDEOS to true,
            // Viewing photos
            org.plentysoftware.gallery.helpers.BLACK_BACKGROUND to true,
            org.plentysoftware.gallery.helpers.MAX_BRIGHTNESS to false,
            org.plentysoftware.gallery.helpers.HIDE_SYSTEM_UI to false,
            org.plentysoftware.gallery.helpers.SHOW_EXTENDED_DETAILS to false,
            org.plentysoftware.gallery.helpers.KEEP_SCREEN_ON to true,
            org.plentysoftware.gallery.helpers.SCREEN_ROTATION to org.plentysoftware.gallery.helpers.ROTATE_BY_SYSTEM_SETTING,
            org.plentysoftware.gallery.helpers.SHOW_HIGHEST_QUALITY to false,
            org.plentysoftware.gallery.helpers.ALLOW_ONE_TO_ONE_ZOOM to false,
            org.plentysoftware.gallery.helpers.ALLOW_DOWN_GESTURE to true,
            // Videos
            org.plentysoftware.gallery.helpers.AUTOPLAY_VIDEOS to false,
            org.plentysoftware.gallery.helpers.LOOP_VIDEOS to false,
            org.plentysoftware.gallery.helpers.REMEMBER_LAST_VIDEO_POSITION to false,
            org.plentysoftware.gallery.helpers.ALLOW_VIDEO_GESTURES to true,
            // Folders and albums
            org.plentysoftware.gallery.helpers.SHOW_HIDDEN_MEDIA to false,
            org.fossify.commons.helpers.KEEP_LAST_MODIFIED to true,
            org.plentysoftware.gallery.helpers.DELETE_EMPTY_FOLDERS to false,
            org.plentysoftware.gallery.helpers.USE_RECYCLE_BIN to true,
        )
    }
}

/** The albums: each folder with photos in it, newest first, after Favourites and the recycle bin. */
object Albums {
    class Album(val path: String, val name: String, val count: Int, val cover: Medium?, val icon: Int, val newest: Long)

    fun from(c: Context, all: List<Medium>, favourites: Set<String>): List<Album> {
        val out = ArrayList<Album>()
        val favs = all.filter { it.path in favourites }
        out.add(Album(FAVORITES, c.getString(R.string.pg_favourites), favs.size, favs.firstOrNull(), R.drawable.pg_ic_heart, Long.MAX_VALUE))
        val folders = all.groupBy { it.parentPath }.map { (path, list) ->
            val name = File(path).name.ifEmpty { path }
            Album(path, name, list.size, list.first(), R.drawable.pg_ic_albums, list.maxOf { Plenty.whenTaken(it) })
        }
        // the camera's own folder first, then by newest photo
        out.addAll(folders.sortedWith(compareBy<Album>({ !it.path.endsWith("/DCIM/Camera", true) }, { -it.newest })))
        if (c.config.useRecycleBin) out.add(Album(RECYCLE_BIN, c.getString(R.string.pg_recycle_bin), 0, null, org.fossify.commons.R.drawable.plenty_ic_bin, 0))
        return out
    }
}

/** Memories: photos from this day in earlier years ("1 year ago"), at the top of Photos. */
object Memories {
    class Memory(val title: String, val cover: Medium, val items: List<Medium>)

    fun find(c: Context, all: List<Medium>): List<Memory> {
        if (!PlentyPrefs(c).memories) return emptyList()
        val zone = java.time.ZoneId.systemDefault()
        val today = java.time.LocalDate.now(zone)
        val byYear = all.mapNotNull { m ->
            val d = java.time.Instant.ofEpochMilli(Plenty.whenTaken(m)).atZone(zone).toLocalDate()
            // this day (or the day either side), in an earlier year
            if (d.year < today.year && kotlin.math.abs(d.withYear(today.year).toEpochDay() - today.toEpochDay()) <= 1) d.year to m else null
        }.groupBy({ it.first }, { it.second })
        return byYear.entries.sortedByDescending { it.key }.take(6).map { (year, list) ->
            val n = today.year - year
            Memory(c.resources.getQuantityString(R.plurals.pg_years_ago, n, n), list.firstOrNull { !it.isVideo() } ?: list.first(), list)
        }
    }
}
