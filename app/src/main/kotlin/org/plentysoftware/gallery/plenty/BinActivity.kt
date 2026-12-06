package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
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
import org.fossify.commons.extensions.recycleBinPath
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.models.FileDirItem
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.activities.ViewPagerActivity
import org.plentysoftware.gallery.asynctasks.GetMediaAsynctask
import org.plentysoftware.gallery.extensions.config
import org.plentysoftware.gallery.extensions.deleteDBPath
import org.plentysoftware.gallery.extensions.directoryDB
import org.plentysoftware.gallery.extensions.emptyTheRecycleBin
import org.plentysoftware.gallery.extensions.mediaDB
import org.plentysoftware.gallery.extensions.restoreRecycleBinPaths
import org.plentysoftware.gallery.helpers.PATH
import org.plentysoftware.gallery.helpers.RECYCLE_BIN
import org.plentysoftware.gallery.helpers.SHOW_RECYCLE_BIN
import org.plentysoftware.gallery.models.Medium
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyMenu
import org.plentysoftware.ui.PlentyTopBar
import org.plentysoftware.ui.PlentyUi
import java.io.File

/**
 * The recycle bin, in the Plenty style: what you deleted, newest first, each with the days it has left. Tap one to see
 * it, hold to pick several, then put them back or delete them for good. More has Put everything back, Empty the bin,
 * and turning the bin off. Things are kept for 30 days, then deleted for good on their own.
 */
class BinActivity : SimpleActivity() {
    private lateinit var topBar: PlentyTopBar
    private lateinit var list: RecyclerView
    private lateinit var empty: LinearLayout
    private var items: List<Medium> = emptyList()
    private val picked = LinkedHashSet<String>()
    private var loaded = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        topBar = PlentyTopBar(this)
        list = RecyclerView(this).apply {
            clipToPadding = false
            setPadding(PlentyUi.dp(context, 4), PlentyUi.dp(context, 4), PlentyUi.dp(context, 4), PlentyUi.dp(context, 24))
            itemAnimator = null
        }
        empty = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(PlentyUi.dp(context, 32), 0, PlentyUi.dp(context, 32), 0)
            visibility = View.GONE
        }
        val content = FrameLayout(this)
        content.addView(list, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        content.addView(empty, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)
        androidx.core.view.WindowCompat.setDecorFitsSystemWindows(window, false)
        // the last row clear of the navigation bar and a tablet's taskbar
        PlentyUi.padForBottomBar(list)
        topBar.showBack { onBackPressedDispatcher.onBackPressed() }
        onBackPressedDispatcher.addCallback(this, object : androidx.activity.OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                if (picked.isNotEmpty()) {
                    picked.clear()
                    draw()
                } else finish()
            }
        })
    }

    override fun onResume() {
        super.onResume()
        topBar.colour()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
        list.setBackgroundColor(getProperBackgroundColor())
        load()
        draw()
    }

    private fun load() {
        GetMediaAsynctask(applicationContext, RECYCLE_BIN, isPickImage = false, isPickVideo = false, showAll = false) { found ->
            val media = found.filterIsInstance<Medium>().sortedByDescending { it.deletedTS }
            runOnUiThread {
                loaded = true
                items = media
                picked.retainAll(media.map { it.path }.toSet())
                draw()
            }
        }.also {
            @Suppress("DEPRECATION")
            it.execute()
        }
    }

    private fun draw() {
        if (isFinishing || isDestroyed) return
        topBar.clearActions()
        if (picked.isNotEmpty()) {
            topBar.setTitle(resources.getQuantityString(R.plurals.pg_picked, picked.size, picked.size))
            topBar.setSubtitle(null)
            topBar.addAction(R.drawable.pg_ic_restore, getString(R.string.pg_bin_restore)) { restore(picked.toList()) }
            topBar.addAction(org.fossify.commons.R.drawable.ic_delete_vector, getString(R.string.pg_bin_delete)) { deleteForGood(picked.toList()) }
        } else {
            topBar.setTitle(getString(R.string.pg_recycle_bin))
            topBar.setSubtitle(if (items.isEmpty()) null else resources.getQuantityString(R.plurals.pg_n_items, items.size, items.size))
            // the same as every Plenty app's bin: Empty bin on the bar, the rest under ⋮
            if (items.isNotEmpty()) topBar.addAction(org.fossify.commons.R.drawable.plenty_ic_bin, getString(org.fossify.commons.R.string.plenty_bin_empty)) { emptyBin() }
            topBar.addAction(R.drawable.pg_ic_more, getString(R.string.pg_more)) { v -> more(v) }
        }
        topBar.colour()
        if (items.isEmpty()) {
            list.beGone()
            empty.removeAllViews()
            if (!loaded) return
            empty.addView(ImageView(this).apply {
                setImageResource(org.fossify.commons.R.drawable.plenty_ic_bin)
                imageTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(this@BinActivity))
                alpha = 0.8f
                contentDescription = null
            }, LinearLayout.LayoutParams(PlentyUi.dp(this, 64), PlentyUi.dp(this, 64)))
            empty.addView(PlentyUi.text(this, getString(R.string.pg_bin_empty), 1.05f, bold = true).apply { gravity = Gravity.CENTER; setPadding(0, PlentyUi.dp(context, 14), 0, 0) })
            empty.addView(PlentyUi.text(this, getString(R.string.pg_bin_empty_info), 0.92f).apply { gravity = Gravity.CENTER; setPadding(0, PlentyUi.dp(context, 6), 0, 0) })
            empty.beVisible()
            return
        }
        empty.beGone()
        list.beVisible()
        val cols = PlentyPrefs(this).columns.coerceAtMost(4)
        val glm = (list.layoutManager as? GridLayoutManager)?.takeIf { it.spanCount == cols } ?: GridLayoutManager(this, cols).also { list.layoutManager = it }
        val headers = 1
        glm.spanSizeLookup = object : GridLayoutManager.SpanSizeLookup() {
            override fun getSpanSize(position: Int) = if (position < headers) cols else 1
        }
        (list.adapter as? Adapter ?: Adapter().also { list.adapter = it }).notifyDataSetChanged()
    }

    private fun more(anchor: View) {
        val items = ArrayList<PlentyListItem>()
        if (this.items.isNotEmpty()) items.add(PlentyListItem(getString(R.string.pg_bin_restore_all), icon = R.drawable.pg_ic_restore) { restore(this.items.map { it.path }) })
        items.add(PlentyListItem(getString(R.string.pg_bin_turn_off), getString(R.string.pg_bin_turn_off_info), danger = true) {
            PlentyDialogs.show(this, getString(R.string.pg_bin_turn_off_q), getString(R.string.pg_bin_turn_off_more), getString(R.string.pg_bin_turn_off), {
                emptyTheRecycleBin {
                    config.useRecycleBin = false
                    runOnUiThread {
                        toast(R.string.pg_bin_turned_off)
                        finish()
                    }
                }
            }, getString(org.fossify.commons.R.string.cancel))
        })
        PlentyMenu.show(anchor, items)
    }

    private fun restore(paths: List<String>) {
        if (paths.isEmpty()) return
        restoreRecycleBinPaths(ArrayList(paths)) {
            runOnUiThread {
                toast(resources.getQuantityString(R.plurals.pg_bin_restored, paths.size, paths.size))
                picked.clear()
                items = items.filter { it.path !in paths }
                draw()
                load()
            }
        }
    }

    private fun deleteForGood(paths: List<String>) {
        if (paths.isEmpty()) return
        PlentyDialogs.show(this, resources.getQuantityString(R.plurals.pg_bin_delete_q, paths.size, paths.size), getString(R.string.pg_bin_delete_info),
            getString(R.string.pg_bin_delete), {
                deleteFiles(paths.map { FileDirItem(it, it.substringAfterLast('/')) }) { ok ->
                    ensureBackgroundThread { paths.forEach { deleteDBPath(it) } }
                    runOnUiThread {
                        if (!ok) toast(org.fossify.commons.R.string.unknown_error_occurred)
                        picked.clear()
                        items = items.filter { it.path !in paths }
                        draw()
                    }
                }
            }, getString(org.fossify.commons.R.string.cancel))
    }

    /** "Empty bin": the shared question, then only what's in the bin goes. */
    private fun emptyBin() {
        org.plentysoftware.bin.PlentyBin.askEmpty(this) {
            items = emptyList()
            picked.clear()
            draw()
        }
    }

    private fun open(m: Medium) {
        startActivity(org.plentysoftware.security.PlentyInside.mark(Intent(this, ViewPagerActivity::class.java).putExtra(PATH, m.path).putExtra(SHOW_RECYCLE_BIN, true)))
    }

    private fun pick(m: Medium) {
        if (!picked.remove(m.path)) picked.add(m.path)
        draw()
    }

    @SuppressLint("NotifyDataSetChanged")
    private inner class Adapter : RecyclerView.Adapter<RecyclerView.ViewHolder>() {
        override fun getItemCount() = items.size + 1
        override fun getItemViewType(position: Int) = if (position == 0) 0 else 1

        override fun onCreateViewHolder(parent: ViewGroup, viewType: Int): RecyclerView.ViewHolder {
            val c = parent.context
            val v: View = if (viewType == 0) PlentyUi.text(c, "", 0.92f).apply {
                setPadding(PlentyUi.dp(c, 10), PlentyUi.dp(c, 8), PlentyUi.dp(c, 10), PlentyUi.dp(c, 10))
            } else BinTile(c)
            v.layoutParams = RecyclerView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            return object : RecyclerView.ViewHolder(v) {}
        }

        override fun onBindViewHolder(holder: RecyclerView.ViewHolder, position: Int) {
            if (position == 0) {
                (holder.itemView as TextView).text = getString(if (picked.isEmpty()) R.string.pg_bin_explain else R.string.pg_bin_note_picking)
                return
            }
            val m = items[position - 1]
            (holder.itemView as BinTile).bind(m, m.path in picked, picked.isNotEmpty())
        }
    }

    private inner class BinTile(c: Context) : FrameLayout(c) {
        private val img = ImageView(c).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
        private val badge = TextView(c).apply {
            textSize = 12f
            setTextColor(0xFFFFFFFF.toInt())
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            background = PlentyUi.rounded(c, 0xB3000000.toInt(), 10)
            setPadding(PlentyUi.dp(c, 7), PlentyUi.dp(c, 2), PlentyUi.dp(c, 7), PlentyUi.dp(c, 2))
        }
        private val tick = ImageView(c).apply { setImageResource(org.fossify.commons.R.drawable.ic_check_circle_vector) }
        private var m: Medium? = null

        init {
            val gap = PlentyUi.dp(c, 2)
            setPadding(gap, gap, gap, gap)
            img.background = PlentyUi.rounded(c, PlentyTheme.mix(getProperTextColor(), getProperBackgroundColor(), 0.9f), 6)
            img.clipToOutline = true
            addView(img, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT))
            addView(badge, LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.START).apply { setMargins(PlentyUi.dp(c, 6), 0, 0, PlentyUi.dp(c, 6)) })
            addView(tick, LayoutParams(PlentyUi.dp(c, 24), PlentyUi.dp(c, 24), Gravity.TOP or Gravity.END).apply { setMargins(0, PlentyUi.dp(c, 6), PlentyUi.dp(c, 6), 0) })
            isClickable = true
            isFocusable = true
            setOnClickListener { m?.let { if (picked.isNotEmpty()) pick(it) else open(it) } }
            setOnLongClickListener { m?.let { pick(it) }; true }
        }

        override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) = super.onMeasure(widthMeasureSpec, widthMeasureSpec)

        fun bind(medium: Medium, isPicked: Boolean, picking: Boolean) {
            m = medium
            Glide.with(img).load(medium.path).signature(ObjectKey("${medium.path}-${medium.modified}")).diskCacheStrategy(DiskCacheStrategy.RESOURCE)
                .override(resources.displayMetrics.widthPixels / 3).centerCrop().into(img)
            val days = Bin.daysLeft(medium.deletedTS)
            badge.text = resources.getQuantityString(R.plurals.pg_bin_days_left, days, days)
            tick.visibility = if (picking) View.VISIBLE else View.GONE
            tick.alpha = if (isPicked) 1f else 0.45f
            tick.imageTintList = android.content.res.ColorStateList.valueOf(if (isPicked) PlentyTheme.buttonColor(context) else 0xFFFFFFFF.toInt())
            img.scaleX = if (isPicked) 0.86f else 1f
            img.scaleY = if (isPicked) 0.86f else 1f
            contentDescription = listOfNotNull(
                getString(if (medium.isVideo()) R.string.pg_video else R.string.pg_photo),
                badge.text,
                if (isPicked) getString(R.string.pg_selected) else null,
            ).joinToString(", ")
        }
    }
}

/** The recycle bin's 30 days. */
object Bin {
    const val DAYS = 30
    private const val DAY = 24 * 60 * 60 * 1000L

    /** Days left before something deleted at [deletedAt] goes for good (at least 1 while it's still there). */
    fun daysLeft(deletedAt: Long, now: Long = System.currentTimeMillis()): Int {
        if (deletedAt <= 0) return DAYS
        val left = DAYS - ((now - deletedAt) / DAY).toInt()
        return left.coerceIn(1, DAYS)
    }

    /**
     * Empties the bin: every photo and video in it is deleted for good, and nothing else. The bin keeps them in the
     * app's files folder, in a copy of where they were (storage/emulated/0/DCIM/...), beside the app's own files, which
     * stay. Call away from the main thread.
     */
    fun emptyAll(context: Context) {
        val inBin = try {
            context.mediaDB.getDeletedMedia()
        } catch (_: Exception) {
            emptyList()
        }
        val tops = HashSet(MIRRORS)
        inBin.forEach { m ->
            val rel = m.path.removePrefix(RECYCLE_BIN).trimStart('/')
            File(context.recycleBinPath, rel).delete()
            rel.substringBefore('/').takeIf { MIRROR.matches(it) }?.let { tops.add(it) }
        }
        // what's left in those folders is the bin's too (a put-back copy from before 0.20.0)
        tops.forEach { File(context.filesDir, it).deleteRecursively() }
        try {
            context.mediaDB.clearRecycleBin()
            context.directoryDB.deleteRecycleBin()
        } catch (_: Exception) {
        }
    }

    /** The folders the bin's copies are kept in, inside the app's files folder (never the app's own files). */
    private val MIRRORS = setOf("storage", "mnt", "sdcard")
    private val MIRROR = Regex("^(storage|mnt|sdcard|otg.*)$")

    /** Once a day: what's been in the bin over 30 days is deleted for good. */
    fun cleanOld(context: Context) {
        val c = context.config
        if (!c.useRecycleBin || c.lastBinCheck > System.currentTimeMillis() - DAY) return
        c.lastBinCheck = System.currentTimeMillis()
        ensureBackgroundThread {
            try {
                val old = context.mediaDB.getOldRecycleBinItems(System.currentTimeMillis() - DAYS * DAY)
                old.forEach {
                    if (File(it.path.replaceFirst(RECYCLE_BIN, context.recycleBinPath)).delete()) context.mediaDB.deleteMediumPath(it.path)
                }
            } catch (_: Exception) {
            }
        }
    }
}
