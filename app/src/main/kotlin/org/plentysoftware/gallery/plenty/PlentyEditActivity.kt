package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Matrix
import android.graphics.PointF
import android.graphics.Rect
import android.graphics.RectF
import android.net.Uri
import android.os.Bundle
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.SeekBar
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import androidx.exifinterface.media.ExifInterface
import com.canhub.cropper.CropImageView
import com.zomato.photofilters.FilterPack
import com.zomato.photofilters.imageprocessors.Filter
import org.fossify.commons.extensions.getFileOutputStream
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.fossify.commons.models.FileDirItem
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.helpers.PATH
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.showPlenty
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.max

/**
 * Plenty Gallery's editor: Crop (turn, flip, the shape you want), Adjust (light and colour), Filters, and Markup (pen,
 * highlighter, arrows, shapes, text, and blur to hide a number plate or a face). Undo and redo, hold Compare to see the
 * original. Saves a copy beside the original unless you choose to change the original (Settings › Editing).
 */
class PlentyEditActivity : SimpleActivity() {
    companion object {
        init {
            System.loadLibrary("NativeImageProcessor")
        }

        private const val PREVIEW = 1600
        private const val BG = 0xFF14171B.toInt()
        private const val PANEL = 0xFF1E2228.toInt()
        private const val INK = 0xFFF2F3F5.toInt()
        private const val MUTED = 0xFF9AA1AB.toInt()
        private val COLOURS = listOf(0xFFE0412E, 0xFFF5D33C, 0xFF3E9B5B, 0xFF1D5FA6, 0xFFFFFFFF, 0xFF14171B).map { it.toInt() }
    }

    private val accent get() = 0xFFF2795B.toInt()
    private val work = Executors.newSingleThreadExecutor()
    private val ticket = AtomicInteger()
    private var uri: Uri? = null
    private var path: String? = null
    /** The photo, smaller, the right way up: what every preview starts from. */
    private var base: Bitmap? = null
    private var shown: Bitmap? = null
    private var recipe = Recipe()
    private val undo = ArrayList<Recipe>()
    private val redo = ArrayList<Recipe>()
    private var tab = "adjust"
    private var lightKey = "exposure"
    private var lightGroup = "light"
    private var tool = "pen"
    private var colour = COLOURS[0]
    private var size = 0.008f
    private val filters: List<Filter> by lazy { FilterPack.getFilterPack(this) }

    private lateinit var image: ImageView
    private lateinit var markup: MarkupView
    private lateinit var cropper: CropImageView
    private lateinit var panel: LinearLayout
    private lateinit var tabs: LinearLayout
    private lateinit var undoBtn: ImageView
    private lateinit var redoBtn: ImageView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        uri = intent.data
        path = intent.getStringExtra(PATH) ?: uri?.takeIf { it.scheme == "file" }?.path ?: uri?.let { realPath(it) }
        if (uri == null && path != null) uri = Uri.fromFile(File(path!!))
        if (uri == null) {
            toast(org.fossify.commons.R.string.unknown_error_occurred)
            finish()
            return
        }
        window.statusBarColor = BG
        window.navigationBarColor = BG
        buildLayout()
        ensureBackgroundThread {
            val b = try {
                decode(uri!!, PREVIEW)
            } catch (e: Throwable) {
                null
            }
            runOnUiThread {
                if (b == null) {
                    toast(org.fossify.commons.R.string.unknown_error_occurred)
                    finish()
                    return@runOnUiThread
                }
                base = b
                refresh()
                drawPanel()
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        work.shutdownNow()
    }

    private fun realPath(u: Uri): String? = try {
        contentResolver.query(u, arrayOf(android.provider.MediaStore.MediaColumns.DATA), null, null, null)?.use { c -> if (c.moveToFirst()) c.getString(0) else null }
    } catch (_: Exception) {
        null
    }

    // ---------------------------------------------------------------------------------------------- loading

    /** The photo at most [maxSide] across (0 for full size, up to 40 megapixels), turned the way its EXIF says. */
    private fun decode(u: Uri, maxSide: Int): Bitmap {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        contentResolver.openInputStream(u)!!.use { BitmapFactory.decodeStream(it, null, bounds) }
        var sample = 1
        val side = max(bounds.outWidth, bounds.outHeight)
        if (maxSide > 0) while (side / (sample * 2) >= maxSide) sample *= 2
        else while (bounds.outWidth.toLong() * bounds.outHeight / (sample.toLong() * sample) > 40_000_000L) sample *= 2
        val opts = BitmapFactory.Options().apply { inSampleSize = sample; inMutable = true; inPreferredConfig = Bitmap.Config.ARGB_8888 }
        var b = contentResolver.openInputStream(u)!!.use { BitmapFactory.decodeStream(it, null, opts) } ?: throw IllegalStateException("decode")
        val orientation = try {
            contentResolver.openInputStream(u)!!.use { ExifInterface(it).getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL) }
        } catch (_: Exception) {
            ExifInterface.ORIENTATION_NORMAL
        }
        val m = Matrix()
        when (orientation) {
            ExifInterface.ORIENTATION_ROTATE_90 -> m.postRotate(90f)
            ExifInterface.ORIENTATION_ROTATE_180 -> m.postRotate(180f)
            ExifInterface.ORIENTATION_ROTATE_270 -> m.postRotate(270f)
            ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> m.postScale(-1f, 1f)
            ExifInterface.ORIENTATION_FLIP_VERTICAL -> m.postScale(1f, -1f)
            ExifInterface.ORIENTATION_TRANSPOSE -> { m.postRotate(90f); m.postScale(-1f, 1f) }
            ExifInterface.ORIENTATION_TRANSVERSE -> { m.postRotate(270f); m.postScale(-1f, 1f) }
        }
        if (!m.isIdentity) b = Bitmap.createBitmap(b, 0, 0, b.width, b.height, m, true)
        return if (b.isMutable) b else b.copy(Bitmap.Config.ARGB_8888, true)
    }

    /** Everything but the marks (they're drawn live on top while you edit). */
    private fun develop(src: Bitmap, r: Recipe): Bitmap {
        var b = Render.geometry(src, r)
        if (b === src) b = src.copy(Bitmap.Config.ARGB_8888, true)
        if (r.filter in filters.indices) {
            if (!b.isMutable) b = b.copy(Bitmap.Config.ARGB_8888, true)
            b = filters[r.filter].processFilter(b) ?: b
        }
        return Render.light(b, r.light)
    }

    /** Draws the preview again (away from the screen; only the newest one is shown). */
    private fun refresh() {
        val b = base ?: return
        val r = recipe
        val n = ticket.incrementAndGet()
        work.execute {
            val out = try {
                develop(b, r)
            } catch (_: Throwable) {
                null
            }
            runOnUiThread {
                if (n != ticket.get() || out == null || isDestroyed) return@runOnUiThread
                shown = out
                image.setImageBitmap(out)
                markup.marks = r.marks
                markup.invalidate()
                undoBtn.alpha = if (undo.isEmpty()) 0.35f else 1f
                redoBtn.alpha = if (redo.isEmpty()) 0.35f else 1f
            }
        }
    }

    /** A change worth undoing. */
    private fun change(r: Recipe) {
        if (r == recipe) return
        undo.add(recipe)
        if (undo.size > 60) undo.removeAt(0)
        redo.clear()
        recipe = r
        refresh()
    }

    // ---------------------------------------------------------------------------------------------- the screen

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    private fun text(t: String, scale: Float = 1f, colour: Int = INK, bold: Boolean = false) = PlentyUi.text(this, t, scale, colour, bold)

    private fun iconBtn(icon: Int, label: String, onClick: () -> Unit) = ImageView(this).apply {
        setImageResource(icon)
        imageTintList = android.content.res.ColorStateList.valueOf(INK)
        contentDescription = label
        setPadding(dp(10), dp(10), dp(10), dp(10))
        isClickable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(dp(44), dp(44))
    }

    private fun pill(t: String, on: Boolean, onClick: () -> Unit) = TextView(this).apply {
        text = t
        textSize = 14f
        gravity = Gravity.CENTER
        setTextColor(if (on) BG else INK)
        if (on) setTypeface(typeface, android.graphics.Typeface.BOLD)
        background = PlentyUi.rounded(this@PlentyEditActivity, if (on) accent else 0xFF2A2F36.toInt(), 18)
        setPadding(dp(14), dp(7), dp(14), dp(7))
        minHeight = dp(40)
        contentDescription = t + if (on) ", " + getString(R.string.pg_selected) else ""
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun buildLayout() {
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(BG) }
        androidx.core.view.ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.systemBars())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            insets
        }
        // top: Cancel, undo, redo, compare, Save
        val top = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(6), dp(4), dp(6), dp(4))
        }
        top.addView(text(getString(org.fossify.commons.R.string.cancel), 1f, INK).apply {
            setPadding(dp(12), dp(10), dp(12), dp(10))
            setOnClickListener { leave() }
        })
        top.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        undoBtn = iconBtn(R.drawable.pg_ic_undo, getString(R.string.pg_undo)) {
            if (undo.isNotEmpty()) {
                redo.add(recipe)
                recipe = undo.removeAt(undo.size - 1)
                refresh()
                drawPanel()
            }
        }
        redoBtn = iconBtn(R.drawable.pg_ic_redo, getString(R.string.pg_redo)) {
            if (redo.isNotEmpty()) {
                undo.add(recipe)
                recipe = redo.removeAt(redo.size - 1)
                refresh()
                drawPanel()
            }
        }
        val compare = iconBtn(R.drawable.pg_ic_compare, getString(R.string.pg_compare)) {}
        compare.setOnTouchListener { _, e ->
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    base?.let { image.setImageBitmap(it); markup.visibility = View.INVISIBLE }
                    true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    image.setImageBitmap(shown)
                    markup.visibility = View.VISIBLE
                    true
                }
                else -> true
            }
        }
        top.addView(undoBtn)
        top.addView(redoBtn)
        top.addView(compare)
        top.addView(text(getString(R.string.pg_save), 1f, accent, bold = true).apply {
            setPadding(dp(14), dp(10), dp(12), dp(10))
            setOnClickListener { save() }
        })
        root.addView(top)

        // the picture
        val stage = FrameLayout(this)
        image = ImageView(this).apply { scaleType = ImageView.ScaleType.FIT_CENTER; contentDescription = getString(R.string.pg_photo) }
        markup = MarkupView(this)
        cropper = CropImageView(this).apply {
            visibility = View.GONE
            guidelines = CropImageView.Guidelines.ON
        }
        stage.addView(image, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        stage.addView(markup, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        stage.addView(cropper, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        root.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f).apply { setMargins(dp(8), dp(4), dp(8), dp(8)) })

        // the tool's own controls, then the tabs
        panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(PANEL)
            setPadding(dp(12), dp(10), dp(12), dp(6))
        }
        root.addView(panel, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        tabs = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setBackgroundColor(PANEL)
            setPadding(dp(4), dp(2), dp(4), dp(8))
        }
        root.addView(tabs, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        setContentView(root)
        drawTabs()
    }

    private fun drawTabs() {
        tabs.removeAllViews()
        listOf(
            Triple("crop", R.drawable.pg_ic_crop, R.string.pg_tab_crop),
            Triple("adjust", R.drawable.pg_ic_adjust, R.string.pg_tab_adjust),
            Triple("filters", R.drawable.pg_ic_filters, R.string.pg_tab_filters),
            Triple("markup", R.drawable.pg_ic_edit, R.string.pg_tab_markup),
        ).forEach { (id, icon, label) ->
            val on = id == tab
            tabs.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(0, dp(6), 0, dp(4))
                addView(ImageView(this@PlentyEditActivity).apply {
                    setImageResource(icon)
                    imageTintList = android.content.res.ColorStateList.valueOf(if (on) accent else 0xFFC9CDD3.toInt())
                }, LinearLayout.LayoutParams(dp(24), dp(24)))
                addView(text(getString(label), 0.8f, if (on) accent else 0xFFC9CDD3.toInt(), bold = on).apply { gravity = Gravity.CENTER })
                contentDescription = getString(label) + if (on) ", " + getString(R.string.pg_selected) else ""
                isClickable = true
                setOnClickListener { pickTab(id) }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
    }

    private fun pickTab(id: String) {
        if (tab == "crop" && id != "crop") commitCrop()
        tab = id
        val cropping = id == "crop"
        cropper.visibility = if (cropping) View.VISIBLE else View.GONE
        image.visibility = if (cropping) View.INVISIBLE else View.VISIBLE
        markup.visibility = if (cropping) View.INVISIBLE else View.VISIBLE
        markup.drawing = id == "markup"
        if (cropping) startCrop()
        drawTabs()
        drawPanel()
    }

    private fun drawPanel() {
        panel.removeAllViews()
        when (tab) {
            "crop" -> cropPanel()
            "filters" -> filterPanel()
            "markup" -> markupPanel()
            else -> adjustPanel()
        }
    }

    private fun row(vararg v: View) = HorizontalScrollView(this).apply {
        isHorizontalScrollBarEnabled = false
        addView(LinearLayout(this@PlentyEditActivity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            v.forEach { addView(it) }
        })
    }

    // ---------------------------------------------------------------------------------------------- crop

    private var cropAspect = "free"

    /** The turned picture without its crop, for picking a new one. */
    private fun startCrop() {
        val b = base ?: return
        val uncropped = Render.geometry(b, recipe.copy(crop = null))
        cropper.setImageBitmap(uncropped)
        applyAspect()
        recipe.crop?.let { c ->
            cropper.post {
                cropper.cropRect = Rect((c.left * uncropped.width).toInt(), (c.top * uncropped.height).toInt(), (c.right * uncropped.width).toInt(), (c.bottom * uncropped.height).toInt())
            }
        }
    }

    private fun applyAspect() {
        when (cropAspect) {
            "square" -> cropper.setAspectRatio(1, 1)
            "4:3" -> cropper.setAspectRatio(4, 3)
            "3:4" -> cropper.setAspectRatio(3, 4)
            "16:9" -> cropper.setAspectRatio(16, 9)
            "9:16" -> cropper.setAspectRatio(9, 16)
            else -> cropper.clearAspectRatio()
        }
    }

    private fun commitCrop() {
        val b = base ?: return
        val whole = Render.geometry(b, recipe.copy(crop = null))
        val r = cropper.cropRect ?: return
        val c = RectF(r.left / whole.width.toFloat(), r.top / whole.height.toFloat(), r.right / whole.width.toFloat(), r.bottom / whole.height.toFloat())
        val all = c.left <= 0.002f && c.top <= 0.002f && c.right >= 0.998f && c.bottom >= 0.998f
        // marks were placed on the old crop: they'd move, so a new crop keeps them only if the crop didn't change
        val newCrop = if (all) null else c
        if (newCrop == recipe.crop) return
        if (recipe.marks.isNotEmpty()) toast(R.string.pg_crop_cleared_marks)
        change(recipe.copy(crop = newCrop, marks = emptyList()))
    }

    private fun cropPanel() {
        val turn = { by: Int ->
            commitCrop()
            change(recipe.copy(turns = (recipe.turns + by + 4) % 4, crop = null, marks = emptyList()))
            startCrop()
        }
        panel.addView(row(
            pill(getString(R.string.pg_turn_left), false) { turn(3) },
            pill(getString(R.string.pg_turn_right), false) { turn(1) },
            pill(getString(R.string.pg_flip), false) {
                commitCrop()
                change(recipe.copy(flipH = !recipe.flipH, crop = null, marks = emptyList()))
                startCrop()
            },
            pill(getString(R.string.pg_reset), false) {
                change(recipe.copy(turns = 0, flipH = false, flipV = false, crop = null))
                startCrop()
            },
        ))
        panel.addView(View(this), LinearLayout.LayoutParams(1, dp(8)))
        panel.addView(row(*listOf("free" to R.string.pg_aspect_free, "square" to R.string.pg_aspect_square, "4:3" to null, "3:4" to null, "16:9" to null, "9:16" to null).map { (k, l) ->
            pill(l?.let { getString(it) } ?: k, k == cropAspect) {
                cropAspect = k
                applyAspect()
                drawPanel()
            }
        }.toTypedArray()))
    }

    // ---------------------------------------------------------------------------------------------- adjust

    private val groups = linkedMapOf(
        "light" to listOf("exposure", "contrast", "highlights", "shadows"),
        "colour" to listOf("saturation", "warmth", "tint"),
        "effects" to listOf("fade", "vignette"),
    )

    private fun lightName(k: String) = getString(when (k) {
        "exposure" -> R.string.pg_l_exposure
        "contrast" -> R.string.pg_l_contrast
        "highlights" -> R.string.pg_l_highlights
        "shadows" -> R.string.pg_l_shadows
        "saturation" -> R.string.pg_l_saturation
        "warmth" -> R.string.pg_l_warmth
        "tint" -> R.string.pg_l_tint
        "fade" -> R.string.pg_l_fade
        else -> R.string.pg_l_vignette
    })

    private fun adjustPanel() {
        panel.addView(row(*groups.keys.map { g ->
            pill(getString(when (g) {
                "light" -> R.string.pg_g_light
                "colour" -> R.string.pg_g_colour
                else -> R.string.pg_g_effects
            }), g == lightGroup) {
                lightGroup = g
                lightKey = groups.getValue(g).first()
                drawPanel()
            }
        }.toTypedArray()))
        panel.addView(row(*groups.getValue(lightGroup).map { k ->
            val v = recipe.light.get(k)
            pill(lightName(k) + if (v != 0f) "  " + signed(v) else "", k == lightKey) {
                lightKey = k
                drawPanel()
            }
        }.toTypedArray()).apply { setPadding(0, dp(8), 0, 0) })
        val value = text("", 0.9f, MUTED)
        val start = recipe.light.get(lightKey)
        val bar = SeekBar(this).apply {
            max = 200
            progress = ((start + 1) * 100).toInt()
            contentDescription = lightName(lightKey)
            progressTintList = android.content.res.ColorStateList.valueOf(accent)
            thumbTintList = android.content.res.ColorStateList.valueOf(accent)
        }
        val before = recipe
        value.text = getString(R.string.pg_l_value, lightName(lightKey), signed(start))
        bar.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(s: SeekBar, p: Int, fromUser: Boolean) {
                if (!fromUser) return
                // the middle sticks, so it's easy to go back to none
                val v = ((p - 100) / 100f).let { if (kotlin.math.abs(it) < 0.03f) 0f else it }
                value.text = getString(R.string.pg_l_value, lightName(lightKey), signed(v))
                recipe = recipe.copy(light = recipe.light.with(lightKey, v))
                refresh()
            }

            override fun onStartTrackingTouch(s: SeekBar) {}
            override fun onStopTrackingTouch(s: SeekBar) {
                // one undo step for the whole slide
                val now = recipe
                recipe = before
                change(now)
                drawPanel()
            }
        })
        panel.addView(value.apply { setPadding(dp(4), dp(10), 0, 0) })
        panel.addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(44)))
        if (!recipe.light.isNeutral) panel.addView(text(getString(R.string.pg_l_reset), 0.85f, accent, bold = true).apply {
            setPadding(dp(4), dp(2), 0, dp(4))
            setOnClickListener { change(recipe.copy(light = Light())); drawPanel() }
        })
    }

    private fun signed(v: Float) = (v * 100).toInt().let { if (it > 0) "+$it" else "$it" }

    // ---------------------------------------------------------------------------------------------- filters

    private fun filterPanel() {
        val b = base ?: return
        val strip = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        panel.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(strip) })
        val thumb = dp(64)
        val small = Render.geometry(b, recipe).let { g ->
            val s = thumb * 2f / max(g.width, g.height)
            Bitmap.createScaledBitmap(g, max(1, (g.width * s).toInt()), max(1, (g.height * s).toInt()), true)
        }
        (-1 until filters.size).forEach { i ->
            val on = recipe.filter == i
            val cell = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER_HORIZONTAL
                setPadding(dp(4), 0, dp(4), 0)
            }
            val img = ImageView(this).apply {
                scaleType = ImageView.ScaleType.CENTER_CROP
                background = PlentyUi.rounded(this@PlentyEditActivity, if (on) accent else 0xFF2A2F36.toInt(), 10)
                setPadding(dp(3), dp(3), dp(3), dp(3))
            }
            cell.addView(img, LinearLayout.LayoutParams(thumb, thumb))
            val name = if (i < 0) getString(R.string.pg_filter_none) else filters[i].name ?: "${i + 1}"
            cell.addView(text(name, 0.75f, if (on) accent else INK, on).apply { gravity = Gravity.CENTER; maxLines = 1 })
            cell.contentDescription = name + if (on) ", " + getString(R.string.pg_selected) else ""
            cell.isClickable = true
            cell.setOnClickListener {
                change(recipe.copy(filter = i))
                drawPanel()
            }
            strip.addView(cell)
            ensureBackgroundThread {
                val t = try {
                    val m = small.copy(Bitmap.Config.ARGB_8888, true)
                    if (i >= 0) FilterPack.getFilterPack(this)[i].processFilter(m) else m
                } catch (_: Throwable) {
                    null
                }
                runOnUiThread { if (t != null) img.setImageBitmap(t) }
            }
        }
    }

    // ---------------------------------------------------------------------------------------------- markup

    private fun toolName(t: String) = getString(when (t) {
        "pen" -> R.string.pg_m_pen
        "highlighter" -> R.string.pg_m_highlighter
        "arrow" -> R.string.pg_m_arrow
        "box" -> R.string.pg_m_box
        "circle" -> R.string.pg_m_circle
        "text" -> R.string.pg_m_text
        "blur" -> R.string.pg_m_blur
        else -> R.string.pg_m_eraser
    })

    private fun markupPanel() {
        panel.addView(row(*listOf("pen", "highlighter", "arrow", "box", "circle", "text", "blur", "eraser").map { t ->
            pill(toolName(t), t == tool) {
                tool = t
                drawPanel()
            }
        }.toTypedArray()))
        if (tool != "blur" && tool != "eraser") panel.addView(row(*COLOURS.map { c ->
            View(this).apply {
                background = PlentyUi.rounded(this@PlentyEditActivity, c, 16, stroke = if (c == colour) 0xFFFFFFFF.toInt() else 0xFF3A3F47.toInt())
                layoutParams = LinearLayout.LayoutParams(dp(32), dp(32)).apply { marginEnd = dp(10) }
                contentDescription = getString(R.string.pg_colour) + if (c == colour) ", " + getString(R.string.pg_selected) else ""
                setOnClickListener {
                    colour = c
                    drawPanel()
                }
            }
        }.toTypedArray()).apply { setPadding(0, dp(10), 0, 0) })
        val bar = SeekBar(this).apply {
            max = 100
            progress = ((size - 0.002f) / 0.03f * 100).toInt().coerceIn(0, 100)
            contentDescription = getString(R.string.pg_size)
            progressTintList = android.content.res.ColorStateList.valueOf(accent)
            thumbTintList = android.content.res.ColorStateList.valueOf(accent)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(s: SeekBar, p: Int, fromUser: Boolean) {
                    if (fromUser) size = 0.002f + p / 100f * 0.03f
                }
                override fun onStartTrackingTouch(s: SeekBar) {}
                override fun onStopTrackingTouch(s: SeekBar) {}
            })
        }
        panel.addView(text(getString(R.string.pg_size), 0.85f, MUTED).apply { setPadding(dp(4), dp(8), 0, 0) })
        panel.addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(40)))
        panel.addView(text(getString(R.string.pg_markup_hint), 0.8f, MUTED).apply { setPadding(dp(4), 0, 0, dp(4)) })
    }

    /** What you draw: the marks so far, and the one under your finger. */
    inner class MarkupView(c: Context) : View(c) {
        var marks: List<Mark> = emptyList()
        var drawing = false
        private var current: MutableList<PointF>? = null

        /** Where the picture is on the screen (it's fitted into the middle). */
        private fun picture(): RectF? {
            val d = image.drawable ?: return null
            val r = RectF(0f, 0f, d.intrinsicWidth.toFloat(), d.intrinsicHeight.toFloat())
            image.imageMatrix.mapRect(r)
            r.offset(image.left.toFloat() + image.paddingLeft, image.top.toFloat() + image.paddingTop)
            return r
        }

        override fun onDraw(canvas: Canvas) {
            val r = picture() ?: return
            canvas.save()
            canvas.translate(r.left, r.top)
            canvas.clipRect(0f, 0f, r.width(), r.height())
            val src = shown
            for (m in marks) Render.draw(canvas, src, m, r.width(), r.height())
            current?.let { pts -> Render.draw(canvas, src, Mark(tool, colour, size, pts), r.width(), r.height()) }
            canvas.restore()
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            if (!drawing) return false
            val r = picture() ?: return false
            val p = PointF(((e.x - r.left) / r.width()).coerceIn(0f, 1f), ((e.y - r.top) / r.height()).coerceIn(0f, 1f))
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    when (tool) {
                        "eraser" -> {
                            erase(p)
                            return true
                        }
                        "text" -> {
                            askText(p)
                            return true
                        }
                    }
                    current = mutableListOf(p)
                }
                MotionEvent.ACTION_MOVE -> {
                    val pts = current ?: return true
                    if (tool in setOf("arrow", "box", "circle", "line")) {
                        if (pts.size > 1) pts[1] = p else pts.add(p)
                    } else pts.add(p)
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    val pts = current ?: return true
                    current = null
                    if (pts.isNotEmpty()) change(recipe.copy(marks = recipe.marks + Mark(tool, colour, size, pts.toList())))
                }
            }
            invalidate()
            return true
        }

        /** The newest mark near the finger goes. */
        private fun erase(p: PointF) {
            val near = recipe.marks.indexOfLast { m -> m.points.any { kotlin.math.hypot((it.x - p.x).toDouble(), (it.y - p.y).toDouble()) < 0.04 } }
            if (near >= 0) change(recipe.copy(marks = recipe.marks.filterIndexed { i, _ -> i != near }))
        }
    }

    private fun askText(p: PointF) {
        val field = EditText(this).apply {
            hint = getString(R.string.pg_text_hint)
            setTextColor(getProperTextColor())
            isSingleLine = true
        }
        val box = LinearLayout(this).apply { setPadding(dp(24), dp(8), dp(24), 0); addView(field, LinearLayout.LayoutParams(-1, -2)) }
        AlertDialog.Builder(this).setTitle(R.string.pg_m_text).setView(box)
            .setPositiveButton(org.fossify.commons.R.string.ok) { _, _ ->
                val t = field.text.toString().trim()
                if (t.isNotEmpty()) change(recipe.copy(marks = recipe.marks + Mark("text", colour, size, listOf(p), t.take(200))))
            }
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    // ---------------------------------------------------------------------------------------------- saving

    private fun leave() {
        if (tab == "crop") commitCrop()
        if (recipe.isEmpty) {
            finish()
            return
        }
        PlentyDialogs.choose(this, getString(R.string.pg_unsaved), null, listOf(
            PlentyChoice(getString(R.string.pg_save)) { save() },
            PlentyChoice(getString(R.string.pg_discard), danger = true) { finish() },
        ))
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() = leave()

    private fun save() {
        if (tab == "crop") commitCrop()
        if (recipe.isEmpty) {
            finish()
            return
        }
        val copy = PlentyPrefs(this).editCopy || path == null
        toast(org.fossify.commons.R.string.saving)
        val r = recipe
        ensureBackgroundThread {
            val full = try {
                val src = decode(uri!!, 0)
                val out = develop(src, r)
                val mutable = if (out.isMutable) out else out.copy(Bitmap.Config.ARGB_8888, true)
                Render.marks(mutable, r.marks)
                mutable
            } catch (e: OutOfMemoryError) {
                runOnUiThread { toast(org.fossify.commons.R.string.out_of_memory_error) }
                return@ensureBackgroundThread
            } catch (e: Exception) {
                runOnUiThread { toast(R.string.pg_edit_failed) }
                return@ensureBackgroundThread
            }
            val name = (path?.substringAfterLast('/') ?: "photo.jpg")
            val png = name.endsWith(".png", true)
            val format = if (png) Bitmap.CompressFormat.PNG else Bitmap.CompressFormat.JPEG
            if (copy) {
                val newName = name.substringBeforeLast('.') + "_edited." + if (png) "png" else "jpg"
                val src = path?.let { File(it) }
                // beside the original when the phone allows it, otherwise in Pictures/Plenty Gallery/Edited
                val beside = src?.parentFile?.let { dir -> uniqueFile(dir, newName) }
                val saved = beside?.let { f ->
                    try {
                        f.outputStream().use { full.compress(format, 95, it) }
                        copyExif(src, f)
                        android.media.MediaScannerConnection.scanFile(this, arrayOf(f.path), null, null)
                        f.path
                    } catch (_: Exception) {
                        f.delete()
                        null
                    }
                } ?: run {
                    val bytes = java.io.ByteArrayOutputStream().also { full.compress(format, 95, it) }.toByteArray()
                    Saver.save(this, bytes.inputStream(), newName, getString(R.string.pg_edited_album))
                }
                runOnUiThread {
                    toast(if (saved != null) R.string.pg_saved_copy else R.string.pg_edit_failed)
                    if (saved != null) {
                        setResult(RESULT_OK)
                        finish()
                    }
                }
            } else {
                val p = path!!
                runOnUiThread {
                    getFileOutputStream(FileDirItem(p, p.substringAfterLast('/')), true) { out ->
                        if (out == null) {
                            toast(R.string.pg_edit_failed)
                            return@getFileOutputStream
                        }
                        ensureBackgroundThread {
                            val exif = keepExif(File(p))
                            out.use { full.compress(format, 95, it) }
                            exif?.let { putExif(File(p), it) }
                            android.media.MediaScannerConnection.scanFile(this, arrayOf(p), null, null)
                            runOnUiThread {
                                toast(org.fossify.commons.R.string.file_saved)
                                setResult(RESULT_OK)
                                finish()
                            }
                        }
                    }
                }
            }
        }
    }

    private fun uniqueFile(dir: File, name: String): File? {
        if (!dir.canWrite()) return null
        var f = File(dir, name)
        var n = 2
        while (f.exists()) f = File(dir, name.substringBeforeLast('.') + " ($n)." + name.substringAfterLast('.')).also { n++ }
        return f
    }

    /** The photo's details (date, camera, location) carried to the edited one, upright now so without its turn. */
    private val kept = listOf(
        ExifInterface.TAG_DATETIME, ExifInterface.TAG_DATETIME_ORIGINAL, ExifInterface.TAG_DATETIME_DIGITIZED, ExifInterface.TAG_OFFSET_TIME,
        ExifInterface.TAG_OFFSET_TIME_ORIGINAL, ExifInterface.TAG_MAKE, ExifInterface.TAG_MODEL, ExifInterface.TAG_F_NUMBER, ExifInterface.TAG_EXPOSURE_TIME,
        ExifInterface.TAG_PHOTOGRAPHIC_SENSITIVITY, ExifInterface.TAG_FOCAL_LENGTH, ExifInterface.TAG_GPS_LATITUDE, ExifInterface.TAG_GPS_LATITUDE_REF,
        ExifInterface.TAG_GPS_LONGITUDE, ExifInterface.TAG_GPS_LONGITUDE_REF, ExifInterface.TAG_GPS_ALTITUDE, ExifInterface.TAG_GPS_ALTITUDE_REF,
    )

    private fun keepExif(f: File): Map<String, String>? = try {
        val e = ExifInterface(f.path)
        kept.mapNotNull { k -> e.getAttribute(k)?.let { k to it } }.toMap()
    } catch (_: Exception) {
        null
    }

    private fun putExif(f: File, m: Map<String, String>) {
        try {
            val e = ExifInterface(f.path)
            m.forEach { (k, v) -> e.setAttribute(k, v) }
            e.setAttribute(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL.toString())
            e.saveAttributes()
        } catch (_: Exception) {
        }
    }

    private fun copyExif(from: File?, to: File) {
        from ?: return
        keepExif(from)?.let { putExif(to, it) }
    }
}
