package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.PointF
import android.graphics.Rect
import android.graphics.RectF
import android.net.Uri
import android.os.Bundle
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.SeekBar
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import androidx.exifinterface.media.ExifInterface
import com.canhub.cropper.CropImageView
import com.zomato.photofilters.FilterPack
import com.zomato.photofilters.imageprocessors.Filter
import org.fossify.commons.extensions.getFileOutputStream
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
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger
import kotlin.math.abs
import kotlin.math.max

/**
 * Plenty Gallery's photo editor, five tools along the bottom:
 *  - Crop: turn, flip either way, straighten (a wonky horizon), and the shape you want.
 *  - Adjust: Auto, then Light (brightness, exposure, contrast, highlights, shadows), Colour (saturation, vibrance,
 *    warmth, tint), Detail (sharpen, clarity) and Effects (fade, vignette, grain).
 *  - Filters, with how strong.
 *  - Draw: pen, highlighter, arrow, line, box, circle, blur (to hide a number plate or a face) and an eraser you drag
 *    over what you want gone.
 *  - Text: tap the photo to write on it; drag it to move it, pinch to size it, tap it to change it. Fonts, colours,
 *    and plain, shadow, outline or a box behind it.
 * Undo and redo, hold Compare to see the original. Saves a copy beside the original unless you chose to change the
 * original (Settings › Editing).
 */
class PlentyEditActivity : SimpleActivity() {
    companion object {
        init {
            System.loadLibrary("NativeImageProcessor")
        }

        private const val PREVIEW = 1600
        private const val BG = 0xFF14171B.toInt()
        private const val PANEL = 0xFF1E2228.toInt()
        private const val CHIP = 0xFF2C323A.toInt()
        private const val INK = 0xFFF2F3F5.toInt()
        private const val MUTED = 0xFFA9B0BA.toInt()
        val COLOURS = listOf(
            0xFFFFFFFF, 0xFF14171B, 0xFFE0412E, 0xFFF28C28, 0xFFF5D33C, 0xFF3E9B5B, 0xFF2BB3A8, 0xFF1D5FA6, 0xFF7B4FC9, 0xFFE76BA8,
        ).map { it.toInt() }
        val TABS = listOf("crop", "adjust", "filters", "draw", "text")
        val DRAW_TOOLS = listOf("pen", "highlighter", "arrow", "line", "box", "circle", "blur", "eraser")
        val FONTS = listOf("sans", "serif", "round", "mono", "hand", "thin")
        val TEXT_STYLES = listOf("shadow", "outline", "box", "plain")
    }

    /** The accent, made readable on the dark editor if the chosen one is too dark. */
    private val accent by lazy {
        val a = PlentyTheme.buttonColor(this)
        if (PlentyTheme.contrastRatio(a, PANEL) >= 4.5) a else PlentyTheme.mix(a, 0xFFFFFFFF.toInt(), 0.45f)
    }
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
    private var lightKey = "brightness"
    private var lightGroup = "light"
    private var tool = "pen"
    private var colour = COLOURS[2]
    private var size = 0.008f
    private var textColour = COLOURS[0]
    private var textFont = "sans"
    private var textStyle = "shadow"
    /** The text being written or changed (its place in the marks), or -1. */
    private var editing = -1
    /** The recipe before this text was started or changed (one undo for the whole thing). */
    private var textBefore: Recipe? = null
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
        // another app's link or path never opens (or overwrites) Gallery's own files
        if (!Inbound.check(this)) {
            finish()
            return
        }
        uri = intent.data
        path = intent.getStringExtra(PATH) ?: uri?.takeIf { it.scheme == "file" }?.path ?: uri?.let { realPath(it) }
        if (!Inbound.pathOk(this, path)) {
            finish()
            return
        }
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
        var b = contentResolver.openInputStream(u)!!.use { BitmapFactory.decodeStream(it, null, opts) }
        // formats BitmapFactory can't read (some HEIC, AVIF, RAW previews): Android's ImageDecoder
        if (b == null && android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.P) {
            b = android.graphics.ImageDecoder.decodeBitmap(android.graphics.ImageDecoder.createSource(contentResolver, u)) { d, info, _ ->
                d.allocator = android.graphics.ImageDecoder.ALLOCATOR_SOFTWARE
                d.isMutableRequired = true
                val s = max(info.size.width, info.size.height)
                if (maxSide in 1 until s) d.setTargetSampleSize(max(1, s / maxSide))
            }
        }
        b ?: throw IllegalStateException("decode")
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
        return if (b.isMutable && b.config == Bitmap.Config.ARGB_8888) b else b.copy(Bitmap.Config.ARGB_8888, true)
    }

    /** Everything but the marks (they're drawn live on top while you edit). */
    private fun develop(src: Bitmap, r: Recipe): Bitmap {
        var b = Render.geometry(src, r)
        if (b === src) b = src.copy(Bitmap.Config.ARGB_8888, true)
        if (r.filter in filters.indices) {
            if (!b.isMutable) b = b.copy(Bitmap.Config.ARGB_8888, true)
            val before = if (r.filterStrength < 0.999f) b.copy(Bitmap.Config.ARGB_8888, false) else null
            b = filters[r.filter].processFilter(b) ?: b
            if (before != null) {
                if (!b.isMutable) b = b.copy(Bitmap.Config.ARGB_8888, true)
                b = Render.blend(before, b, r.filterStrength)
                before.recycle()
            }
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
                updateUndo()
            }
        }
    }

    private fun updateUndo() {
        undoBtn.alpha = if (undo.isEmpty()) 0.35f else 1f
        redoBtn.alpha = if (redo.isEmpty()) 0.35f else 1f
        undoBtn.isEnabled = undo.isNotEmpty()
        redoBtn.isEnabled = redo.isNotEmpty()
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

    /** Only the marks changed: no need to develop the photo again. */
    private fun marksChanged(r: Recipe) {
        recipe = r
        markup.marks = r.marks
        markup.invalidate()
        updateUndo()
    }

    // ---------------------------------------------------------------------------------------------- the screen

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    private fun text(t: String, scale: Float = 1f, colour: Int = INK, bold: Boolean = false) = PlentyUi.text(this, t, scale, colour, bold)

    private fun iconBtn(icon: Int, label: String, onClick: () -> Unit) = ImageView(this).apply {
        setImageResource(icon)
        imageTintList = ColorStateList.valueOf(INK)
        contentDescription = label
        setPadding(dp(12), dp(12), dp(12), dp(12))
        isClickable = true
        isFocusable = true
        background = PlentyUi.rounded(this@PlentyEditActivity, 0x00000000, 24)
        setOnClickListener { onClick() }
        setOnLongClickListener { toast(label); true }
        layoutParams = LinearLayout.LayoutParams(dp(48), dp(48))
    }

    /** A chip: picked ones filled with the accent. Read out as a button that's selected or not. */
    private fun pill(t: String, on: Boolean, icon: Int = 0, onClick: () -> Unit) = TextView(this).apply {
        text = t
        textSize = 14f
        gravity = Gravity.CENTER
        setTextColor(if (on) Render.onColour(accent) else INK)
        if (on) setTypeface(typeface, android.graphics.Typeface.BOLD)
        background = PlentyUi.rounded(this@PlentyEditActivity, if (on) accent else CHIP, 20)
        setPadding(dp(if (icon != 0) 12 else 16), dp(8), dp(16), dp(8))
        minHeight = dp(44)
        if (icon != 0) {
            val d = androidx.core.content.ContextCompat.getDrawable(context, icon)?.mutate()
            d?.setTint(if (on) Render.onColour(accent) else INK)
            d?.setBounds(0, 0, dp(18), dp(18))
            setCompoundDrawablesRelative(d, null, null, null)
            compoundDrawablePadding = dp(6)
        }
        selectedState(this, on)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
    }

    private fun selectedState(v: View, on: Boolean) {
        v.isSelected = on
        ViewCompat.setAccessibilityDelegate(v, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = android.widget.Button::class.java.name
                info.isSelected = on
            }
        })
    }

    /** A tool with its picture and name under it (Draw's and Crop's tools), all the same width. */
    private fun toolCell(icon: Int, label: String, on: Boolean, onClick: () -> Unit) = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER
        background = PlentyUi.rounded(this@PlentyEditActivity, if (on) accent else CHIP, 16)
        setPadding(dp(4), dp(8), dp(4), dp(6))
        minimumHeight = dp(64)
        val tint = if (on) Render.onColour(accent) else INK
        addView(ImageView(this@PlentyEditActivity).apply {
            setImageResource(icon)
            imageTintList = ColorStateList.valueOf(tint)
        }, LinearLayout.LayoutParams(dp(22), dp(22)))
        addView(text(label, 0.74f, tint, on).apply {
            gravity = Gravity.CENTER
            maxLines = 2
            ellipsize = android.text.TextUtils.TruncateAt.END
            setPadding(0, dp(3), 0, 0)
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        contentDescription = label
        selectedState(this, on)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(dp(72), ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(6) }
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun buildLayout() {
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(BG) }
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.systemBars() or androidx.core.view.WindowInsetsCompat.Type.ime())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            // while typing, only the text box shows (fonts and colours come back when the keyboard goes), so the photo
            // stays big enough to see what you're writing on
            val typing = insets.isVisible(androidx.core.view.WindowInsetsCompat.Type.ime())
            if (typing != this.typing) {
                this.typing = typing
                textExtras.forEach { it.visibility = if (typing) View.GONE else View.VISIBLE }
                if (::tabs.isInitialized) tabs.visibility = if (typing) View.GONE else View.VISIBLE
                if (::panel.isInitialized) panel.minimumHeight = if (typing) 0 else dp(164)
            }
            insets
        }
        // top: close, undo, redo, compare, Save
        val top = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(4), dp(10), dp(4))
        }
        top.addView(iconBtn(R.drawable.pg_ic_close, getString(org.fossify.commons.R.string.cancel)) { leave() })
        top.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        undoBtn = iconBtn(R.drawable.pg_ic_undo, getString(R.string.pg_undo)) {
            finishText()
            if (undo.isNotEmpty()) {
                redo.add(recipe)
                recipe = undo.removeAt(undo.size - 1)
                editing = -1
                refresh()
                if (tab == "crop") startCrop()
                drawPanel()
            }
        }
        redoBtn = iconBtn(R.drawable.pg_ic_redo, getString(R.string.pg_redo)) {
            finishText()
            if (redo.isNotEmpty()) {
                undo.add(recipe)
                recipe = redo.removeAt(redo.size - 1)
                editing = -1
                refresh()
                if (tab == "crop") startCrop()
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
        top.addView(TextView(this).apply {
            text = getString(R.string.pg_save)
            textSize = 15f
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            setTextColor(Render.onColour(accent))
            gravity = Gravity.CENTER
            background = PlentyUi.rounded(this@PlentyEditActivity, accent, 22)
            setPadding(dp(20), dp(10), dp(20), dp(10))
            minHeight = dp(44)
            isClickable = true
            isFocusable = true
            contentDescription = getString(R.string.pg_save)
            setOnClickListener { save() }
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(6) })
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
        // drawing, cropping and moving text near the screen's edges isn't taken as Android's back gesture
        stage.addOnLayoutChangeListener { v, _, _, _, _, _, _, _, _ ->
            ViewCompat.setSystemGestureExclusionRects(v, listOf(Rect(0, 0, v.width, v.height)))
        }

        // the tool's own controls, then the tools
        panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(this@PlentyEditActivity, PANEL, 24, bottom = false)
            setPadding(dp(14), dp(14), dp(14), dp(6))
            minimumHeight = dp(164)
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

    private fun tabName(id: String) = getString(when (id) {
        "crop" -> R.string.pg_tab_crop
        "filters" -> R.string.pg_tab_filters
        "draw" -> R.string.pg_tab_draw
        "text" -> R.string.pg_m_text
        else -> R.string.pg_tab_adjust
    })

    private fun drawTabs() {
        tabs.removeAllViews()
        TABS.forEach { id ->
            val icon = when (id) {
                "crop" -> R.drawable.pg_ic_crop
                "filters" -> R.drawable.pg_ic_filters
                "draw" -> R.drawable.pg_ic_draw
                "text" -> R.drawable.pg_ic_text
                else -> R.drawable.pg_ic_adjust
            }
            val on = id == tab
            val label = tabName(id)
            val c = if (on) accent else 0xFFC9CDD3.toInt()
            tabs.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(0, dp(6), 0, dp(4))
                minimumHeight = dp(56)
                addView(FrameLayout(this@PlentyEditActivity).apply {
                    background = if (on) PlentyUi.rounded(this@PlentyEditActivity, PlentyTheme.mix(accent, PANEL, 0.75f), 14) else null
                    setPadding(dp(16), dp(4), dp(16), dp(4))
                    addView(ImageView(this@PlentyEditActivity).apply {
                        setImageResource(icon)
                        imageTintList = ColorStateList.valueOf(c)
                    }, FrameLayout.LayoutParams(dp(22), dp(22)))
                })
                addView(text(label, 0.8f, c, bold = on).apply { gravity = Gravity.CENTER; setPadding(0, dp(3), 0, 0) })
                contentDescription = label
                selectedState(this, on)
                isClickable = true
                isFocusable = true
                setOnClickListener { pickTab(id) }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
    }

    private fun pickTab(id: String) {
        if (tab == "crop" && id != "crop") commitCrop()
        if (tab == "text" && id != "text") finishText()
        tab = id
        val cropping = id == "crop"
        cropper.visibility = if (cropping) View.VISIBLE else View.GONE
        image.visibility = if (cropping) View.INVISIBLE else View.VISIBLE
        markup.visibility = if (cropping) View.INVISIBLE else View.VISIBLE
        markup.mode = id
        if (cropping) startCrop()
        drawTabs()
        drawPanel()
    }

    private fun drawPanel() {
        panel.removeAllViews()
        when (tab) {
            "crop" -> cropPanel()
            "filters" -> filterPanel()
            "draw" -> drawPanelTools()
            "text" -> textPanel()
            else -> adjustPanel()
        }
    }

    private fun row(vararg v: View) = HorizontalScrollView(this).apply {
        isHorizontalScrollBarEnabled = false
        clipToPadding = false
        addView(LinearLayout(this@PlentyEditActivity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            v.forEach { addView(it) }
        })
    }

    private fun gap(h: Int = 10) = View(this).apply { layoutParams = LinearLayout.LayoutParams(1, dp(h)) }

    /** A slider from -1 to 1 (or 0 to 1) that sticks at the middle, with its name and value above it. */
    private fun slider(name: String, start: Float, onlyUp: Boolean, onMove: (Float) -> Unit, onDone: () -> Unit, fmt: (Float) -> String = ::signed): List<View> {
        val label = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(10), dp(4), 0)
        }
        val value = text(fmt(start), 0.9f, INK, bold = true)
        label.addView(text(name, 0.9f, MUTED), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        label.addView(value)
        val bar = SeekBar(this).apply {
            max = if (onlyUp) 100 else 200
            progress = if (onlyUp) (start * 100).toInt() else ((start + 1) * 100).toInt()
            contentDescription = name
            progressTintList = ColorStateList.valueOf(accent)
            thumbTintList = ColorStateList.valueOf(accent)
            progressBackgroundTintList = ColorStateList.valueOf(0xFF59616B.toInt())
            setPadding(dp(16), dp(10), dp(16), dp(10))
        }
        ViewCompat.setStateDescription(bar, fmt(start))
        bar.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(s: SeekBar, p: Int, fromUser: Boolean) {
                if (!fromUser) return
                // the middle sticks, so it's easy to go back to none
                val v = (if (onlyUp) p / 100f else (p - 100) / 100f).let { if (abs(it) < 0.03f) 0f else it }
                value.text = fmt(v)
                ViewCompat.setStateDescription(s, fmt(v))
                onMove(v)
            }

            override fun onStartTrackingTouch(s: SeekBar) {}
            // after the touch is over: what's done can redraw the panel, slider and all
            override fun onStopTrackingTouch(s: SeekBar) {
                s.post { onDone() }
            }
        })
        return listOf(label, bar)
    }

    // ---------------------------------------------------------------------------------------------- crop

    private var cropAspect = "free"

    /** The turned and straightened picture without its crop, for picking a new one. */
    private fun startCrop() {
        val b = base ?: return
        val uncropped = Render.geometry(b, recipe.copy(crop = null))
        cropper.setImageBitmap(uncropped)
        applyAspect(uncropped)
        recipe.crop?.let { c ->
            cropper.post {
                cropper.cropRect = Rect((c.left * uncropped.width).toInt(), (c.top * uncropped.height).toInt(), (c.right * uncropped.width).toInt(), (c.bottom * uncropped.height).toInt())
            }
        }
    }

    private fun applyAspect(b: Bitmap? = null) {
        when (cropAspect) {
            "original" -> {
                val src = b ?: base
                if (src != null) cropper.setAspectRatio(src.width, src.height) else cropper.clearAspectRatio()
            }
            "square" -> cropper.setAspectRatio(1, 1)
            "4:3" -> cropper.setAspectRatio(4, 3)
            "3:4" -> cropper.setAspectRatio(3, 4)
            "3:2" -> cropper.setAspectRatio(3, 2)
            "2:3" -> cropper.setAspectRatio(2, 3)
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
        val turn = { r: Recipe ->
            commitCrop()
            change(r.copy(crop = null, marks = emptyList()))
            startCrop()
            drawPanel()
        }
        panel.addView(row(
            toolCell(R.drawable.pg_ic_turn_left, getString(R.string.pg_turn_left), false) { turn(recipe.copy(turns = (recipe.turns + 3) % 4)) },
            toolCell(R.drawable.pg_ic_rotate, getString(R.string.pg_turn_right), false) { turn(recipe.copy(turns = (recipe.turns + 1) % 4)) },
            toolCell(R.drawable.pg_ic_flip, getString(R.string.pg_flip), false) { turn(recipe.copy(flipH = !recipe.flipH)) },
            toolCell(R.drawable.pg_ic_flip_v, getString(R.string.pg_flip_v), false) { turn(recipe.copy(flipV = !recipe.flipV)) },
            toolCell(R.drawable.pg_ic_restore, getString(R.string.pg_reset), false) {
                change(recipe.copy(turns = 0, flipH = false, flipV = false, angle = 0f, crop = null))
                startCrop()
                drawPanel()
            },
        ))
        // straighten: the picture turns as you slide (a quick small copy), and the crop starts again when you let go
        val before = recipe
        var pending = recipe.angle
        var last = 0L
        slider(getString(R.string.pg_straighten), recipe.angle / 45f, false, onMove = { v ->
            pending = (v * 45f * 10).toInt() / 10f
            val now = System.currentTimeMillis()
            if (now - last < 60) return@slider
            last = now
            val b = smallBase() ?: return@slider
            cropper.setImageBitmap(Render.geometry(b, recipe.copy(angle = pending, crop = null)))
        }, onDone = {
            if (pending != before.angle) change(recipe.copy(angle = pending, crop = null, marks = emptyList()))
            startCrop()
            drawPanel()
        }, fmt = { v -> getString(R.string.pg_degrees, (v * 45f * 10).toInt() / 10f) }).forEach { panel.addView(it) }
        panel.addView(row(*listOf(
            "free" to R.string.pg_aspect_free, "original" to R.string.pg_aspect_original, "square" to R.string.pg_aspect_square,
            "4:3" to null, "3:4" to null, "3:2" to null, "2:3" to null, "16:9" to null, "9:16" to null,
        ).map { (k, l) ->
            pill(l?.let { getString(it) } ?: k, k == cropAspect) {
                cropAspect = k
                applyAspect()
                drawPanel()
            }
        }.toTypedArray()).apply { setPadding(0, dp(4), 0, dp(6)) })
    }

    private var small: Bitmap? = null

    /** A small copy of the photo, quick enough to turn while a finger is on the straighten slider. */
    private fun smallBase(): Bitmap? {
        small?.let { return it }
        val b = base ?: return null
        val s = 640f / max(b.width, b.height)
        if (s >= 1f) return b
        return Bitmap.createScaledBitmap(b, max(1, (b.width * s).toInt()), max(1, (b.height * s).toInt()), true).also { small = it }
    }

    // ---------------------------------------------------------------------------------------------- adjust

    private val groups = linkedMapOf(
        "light" to listOf("brightness", "exposure", "contrast", "highlights", "shadows"),
        "colour" to listOf("saturation", "vibrance", "warmth", "tint"),
        "detail" to listOf("sharpen", "clarity"),
        "effects" to listOf("fade", "vignette", "grain"),
    )

    private fun lightName(k: String) = getString(when (k) {
        "brightness" -> R.string.pg_l_brightness
        "exposure" -> R.string.pg_l_exposure
        "contrast" -> R.string.pg_l_contrast
        "highlights" -> R.string.pg_l_highlights
        "shadows" -> R.string.pg_l_shadows
        "saturation" -> R.string.pg_l_saturation
        "vibrance" -> R.string.pg_l_vibrance
        "warmth" -> R.string.pg_l_warmth
        "tint" -> R.string.pg_l_tint
        "sharpen" -> R.string.pg_l_sharpen
        "clarity" -> R.string.pg_l_clarity
        "fade" -> R.string.pg_l_fade
        "grain" -> R.string.pg_l_grain
        else -> R.string.pg_l_vignette
    })

    private fun adjustPanel() {
        val auto = autoLight != null && recipe.light == autoLight
        panel.addView(row(
            pill(getString(R.string.pg_auto), auto, R.drawable.pg_ic_auto) {
                val b = base ?: return@pill
                val a = autoLight ?: Render.auto(b).also { autoLight = it }
                change(recipe.copy(light = if (auto) Light() else a))
                drawPanel()
            },
            *groups.keys.map { g ->
                pill(getString(when (g) {
                    "light" -> R.string.pg_g_light
                    "colour" -> R.string.pg_g_colour
                    "detail" -> R.string.pg_g_detail
                    else -> R.string.pg_g_effects
                }), g == lightGroup) {
                    lightGroup = g
                    lightKey = groups.getValue(g).first()
                    drawPanel()
                }
            }.toTypedArray(),
        ))
        panel.addView(row(*groups.getValue(lightGroup).map { k ->
            val v = recipe.light.get(k)
            pill(lightName(k) + if (v != 0f) "  " + signed(v) else "", k == lightKey) {
                lightKey = k
                drawPanel()
            }
        }.toTypedArray()).apply { setPadding(0, dp(8), 0, 0) })
        val before = recipe
        slider(lightName(lightKey), recipe.light.get(lightKey), lightKey in Light.ONLY_UP, onMove = { v ->
            recipe = recipe.copy(light = recipe.light.with(lightKey, v))
            refresh()
        }, onDone = {
            // one undo for the whole slide
            val now = recipe
            recipe = before
            change(now)
            drawPanel()
        }).forEach { panel.addView(it) }
        if (!recipe.light.isNeutral) panel.addView(text(getString(R.string.pg_l_reset), 0.85f, accent, bold = true).apply {
            setPadding(dp(4), dp(10), dp(12), dp(10))
            minHeight = dp(44)
            isClickable = true
            isFocusable = true
            setOnClickListener { change(recipe.copy(light = Light())); drawPanel() }
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
    }

    private var autoLight: Light? = null

    private fun signed(v: Float) = (v * 100).toInt().let { if (it > 0) "+$it" else "$it" }

    // ---------------------------------------------------------------------------------------------- filters

    private fun filterPanel() {
        val b = base ?: return
        val strip = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        panel.addView(HorizontalScrollView(this).apply { isHorizontalScrollBarEnabled = false; addView(strip) })
        val thumb = dp(68)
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
                background = PlentyUi.rounded(this@PlentyEditActivity, if (on) accent else CHIP, 12)
                setPadding(dp(3), dp(3), dp(3), dp(3))
                clipToOutline = true
            }
            cell.addView(img, LinearLayout.LayoutParams(thumb, thumb))
            val name = if (i < 0) getString(R.string.pg_filter_none) else filters[i].name ?: "${i + 1}"
            cell.addView(text(name, 0.78f, if (on) accent else INK, on).apply { gravity = Gravity.CENTER; maxLines = 1; setPadding(0, dp(4), 0, 0) })
            cell.contentDescription = name
            selectedState(cell, on)
            cell.isClickable = true
            cell.isFocusable = true
            cell.setOnClickListener {
                change(recipe.copy(filter = i, filterStrength = if (i == recipe.filter) recipe.filterStrength else 1f))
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
        if (recipe.filter >= 0) {
            val before = recipe
            slider(getString(R.string.pg_strength), recipe.filterStrength, true, onMove = { v ->
                recipe = recipe.copy(filterStrength = v.coerceIn(0f, 1f))
                refresh()
            }, onDone = {
                val now = recipe
                recipe = before
                change(now)
            }).forEach { panel.addView(it) }
        } else panel.addView(text(getString(R.string.pg_filters_hint), 0.85f, MUTED).apply { setPadding(dp(4), dp(14), dp(4), dp(4)) })
    }

    // ---------------------------------------------------------------------------------------------- draw

    private fun toolName(t: String) = getString(when (t) {
        "pen" -> R.string.pg_m_pen
        "highlighter" -> R.string.pg_m_highlighter
        "arrow" -> R.string.pg_m_arrow
        "line" -> R.string.pg_m_line
        "box" -> R.string.pg_m_box
        "circle" -> R.string.pg_m_circle
        "blur" -> R.string.pg_m_blur
        else -> R.string.pg_m_eraser
    })

    private fun toolIcon(t: String) = when (t) {
        "pen" -> R.drawable.pg_ic_draw
        "highlighter" -> R.drawable.pg_ic_highlighter
        "arrow" -> R.drawable.pg_ic_arrow
        "line" -> R.drawable.pg_ic_line
        "box" -> R.drawable.pg_ic_box
        "circle" -> R.drawable.pg_ic_circle
        "blur" -> R.drawable.pg_ic_blur
        else -> R.drawable.pg_ic_eraser
    }

    private fun drawPanelTools() {
        // the drawing tools scroll; the eraser stays in sight at the end, always one tap away
        val tools = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        tools.addView(row(*DRAW_TOOLS.filter { it != "eraser" }.map { t ->
            toolCell(toolIcon(t), toolName(t), t == tool) {
                tool = t
                drawPanel()
            }
        }.toTypedArray()), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        tools.addView(View(this).apply { setBackgroundColor(0xFF3A4048.toInt()) }, LinearLayout.LayoutParams(dp(1), dp(48)).apply { setMargins(dp(4), 0, dp(8), 0) })
        tools.addView(toolCell(toolIcon("eraser"), toolName("eraser"), tool == "eraser") {
            tool = "eraser"
            drawPanel()
        }.apply { (layoutParams as LinearLayout.LayoutParams).marginEnd = 0 })
        panel.addView(tools)
        if (tool != "blur" && tool != "eraser") panel.addView(colourRow(colour) { colour = it; drawPanel() })
        if (tool != "eraser") {
            slider(getString(R.string.pg_size), (size - 0.002f) / 0.03f, true, onMove = { v -> size = 0.002f + v * 0.03f }, onDone = {}).forEach { panel.addView(it) }
        }
        panel.addView(text(getString(if (tool == "eraser") R.string.pg_eraser_hint else R.string.pg_draw_hint), 0.82f, MUTED).apply { setPadding(dp(4), dp(6), dp(4), dp(4)) })
    }

    /** The colours, then the colour wheel for any other. */
    private fun colourRow(current: Int, pick: (Int) -> Unit): View {
        val cells = COLOURS.map { c ->
            View(this).apply {
                background = PlentyUi.rounded(this@PlentyEditActivity, c, 18, stroke = if (c == current) accent else 0xFF59616B.toInt())
                layoutParams = LinearLayout.LayoutParams(dp(36), dp(36)).apply { setMargins(dp(2), dp(4), dp(8), dp(4)) }
                contentDescription = colourName(c)
                selectedState(this, c == current)
                if (c == current) setPadding(dp(3), dp(3), dp(3), dp(3))
                isClickable = true
                isFocusable = true
                setOnClickListener { pick(c) }
            }
        } + ImageView(this).apply {
            setImageResource(R.drawable.pg_ic_custom_colour)
            imageTintList = ColorStateList.valueOf(INK)
            background = PlentyUi.rounded(this@PlentyEditActivity, if (current !in COLOURS) current else CHIP, 18)
            setPadding(dp(7), dp(7), dp(7), dp(7))
            layoutParams = LinearLayout.LayoutParams(dp(36), dp(36)).apply { setMargins(dp(2), dp(4), dp(8), dp(4)) }
            contentDescription = getString(R.string.pg_more_colours)
            isClickable = true
            isFocusable = true
            setOnClickListener { org.plentysoftware.settings.ColourDialog(this@PlentyEditActivity, getString(R.string.pg_colour), COLOURS, current) { pick(it) } }
        }
        return row(*cells.toTypedArray()).apply { setPadding(0, dp(8), 0, 0) }
    }

    private fun colourName(c: Int) = getString(when (COLOURS.indexOf(c)) {
        0 -> R.string.pg_c_white
        1 -> R.string.pg_c_black
        2 -> R.string.pg_c_red
        3 -> R.string.pg_c_orange
        4 -> R.string.pg_c_yellow
        5 -> R.string.pg_c_green
        6 -> R.string.pg_c_teal
        7 -> R.string.pg_c_blue
        8 -> R.string.pg_c_purple
        9 -> R.string.pg_c_pink
        else -> R.string.pg_colour
    })

    // ---------------------------------------------------------------------------------------------- text

    private fun fontName(f: String) = getString(when (f) {
        "serif" -> R.string.pg_f_serif
        "round" -> R.string.pg_f_condensed
        "mono" -> R.string.pg_f_mono
        "hand" -> R.string.pg_f_hand
        "thin" -> R.string.pg_f_thin
        else -> R.string.pg_f_sans
    })

    private fun styleName(s: String) = getString(when (s) {
        "outline" -> R.string.pg_t_outline
        "box" -> R.string.pg_t_box
        "plain" -> R.string.pg_t_plain
        else -> R.string.pg_t_shadow
    })

    /** Adds a text in the middle of the photo (or where you tapped) and starts writing it. */
    private fun newText(at: PointF = PointF(0.5f, 0.5f)) {
        finishText()
        textBefore = recipe
        val m = Mark("text", textColour, 0.012f, listOf(at), getString(R.string.pg_text_new), textFont, textStyle)
        marksChanged(recipe.copy(marks = recipe.marks + m))
        editing = recipe.marks.size - 1
        drawPanel()
        focusText = true
    }

    private var focusText = false
    private var typing = false
    /** The text tool's rows under the text box (hidden while the keyboard is up). */
    private val textExtras = ArrayList<View>()

    /** Changes the text being written. No undo step for each letter: one for the whole text when it's done. */
    private fun editText(f: (Mark) -> Mark) {
        val i = editing
        if (i !in recipe.marks.indices) return
        if (textBefore == null) textBefore = recipe
        marksChanged(recipe.copy(marks = recipe.marks.mapIndexed { j, m -> if (j == i) f(m) else m }))
    }

    /** The text is done: empty ones go, and the whole change is one undo. */
    private fun finishText() {
        val i = editing
        editing = -1
        if (i in recipe.marks.indices && recipe.marks[i].text.isBlank()) recipe = recipe.copy(marks = recipe.marks.filterIndexed { j, _ -> j != i })
        val b = textBefore ?: return
        textBefore = null
        if (b != recipe) {
            undo.add(b)
            if (undo.size > 60) undo.removeAt(0)
            redo.clear()
        }
        markup.marks = recipe.marks
        markup.invalidate()
        if (::undoBtn.isInitialized) updateUndo()
        PlentyUi.hideKeyboard(panel)
    }

    private fun textPanel() {
        val m = recipe.marks.getOrNull(editing)?.takeIf { it.kind == "text" }
        if (m == null) {
            panel.addView(text(getString(R.string.pg_text_tap), 0.9f, MUTED).apply { setPadding(dp(4), dp(4), dp(4), dp(10)) })
            panel.addView(pill(getString(R.string.pg_text_add), true, R.drawable.pg_ic_add) { newText() })
            return
        }
        val field = EditText(this).apply {
            setText(m.text)
            setSelection(text.length)
            setTextColor(INK)
            hint = getString(R.string.pg_text_hint)
            // at least 4.5 to 1 against the box (WCAG 2.2 AA)
            PlentyUi.readableHint(this, CHIP)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            maxLines = 3
            imeOptions = EditorInfo.IME_ACTION_DONE
            background = PlentyUi.rounded(this@PlentyEditActivity, CHIP, 14)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            minHeight = dp(48)
            contentDescription = getString(R.string.pg_text_hint)
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                override fun afterTextChanged(s: Editable?) {
                    editText { it.copy(text = s.toString().take(300)) }
                }
            })
        }
        val top = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        top.addView(field, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        top.addView(iconBtn(org.fossify.commons.R.drawable.ic_delete_vector, getString(R.string.pg_text_delete)) {
            val i = editing
            editing = -1
            if (i in recipe.marks.indices) {
                val b = textBefore ?: recipe
                textBefore = null
                recipe = recipe.copy(marks = recipe.marks.filterIndexed { j, _ -> j != i })
                if (b != recipe) {
                    undo.add(b)
                    redo.clear()
                }
                marksChanged(recipe)
            }
            PlentyUi.hideKeyboard(panel)
            drawPanel()
        })
        top.addView(iconBtn(R.drawable.pg_ic_check, getString(R.string.pg_text_done)) {
            finishText()
            drawPanel()
        })
        panel.addView(top)
        textExtras.clear()
        val before = panel.childCount
        panel.addView(row(*FONTS.map { f ->
            pill(fontName(f), f == m.font) {
                textFont = f
                editText { it.copy(font = f) }
                drawPanel()
            }.apply { typeface = Render.typeface(f) }
        }.toTypedArray()).apply { setPadding(0, dp(10), 0, 0) })
        panel.addView(row(*TEXT_STYLES.map { s ->
            pill(styleName(s), s == m.style) {
                textStyle = s
                editText { it.copy(style = s) }
                drawPanel()
            }
        }.toTypedArray()).apply { setPadding(0, dp(8), 0, 0) })
        panel.addView(colourRow(m.colour) { c ->
            textColour = c
            editText { it.copy(colour = c) }
            drawPanel()
        })
        slider(getString(R.string.pg_size), ((m.size - 0.004f) / 0.04f).coerceIn(0f, 1f), true, onMove = { v ->
            editText { it.copy(size = 0.004f + v * 0.04f) }
        }, onDone = {}).forEach { panel.addView(it) }
        for (i in before until panel.childCount) textExtras.add(panel.getChildAt(i).also { if (typing) it.visibility = View.GONE })
        if (focusText) {
            focusText = false
            field.requestFocus()
            field.selectAll()
            field.post {
                (getSystemService(INPUT_METHOD_SERVICE) as? android.view.inputmethod.InputMethodManager)?.showSoftInput(field, 0)
            }
        }
    }

    /** What you draw: the marks so far, and the one under your finger. Text is moved, sized and picked here too. */
    inner class MarkupView(c: Context) : View(c) {
        var marks: List<Mark> = emptyList()
        var mode = "adjust"
        private var current: MutableList<PointF>? = null
        private var erased = false
        private var dragFrom: PointF? = null
        private var dragStart: PointF? = null
        private var textAtStart: Mark? = null
        private val outline = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = Paint.Style.STROKE
            strokeWidth = PlentyUi.dp(c, 2).toFloat()
            pathEffect = android.graphics.DashPathEffect(floatArrayOf(PlentyUi.dp(c, 6).toFloat(), PlentyUi.dp(c, 4).toFloat()), 0f)
        }
        private val scaler = ScaleGestureDetector(c, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
            override fun onScale(d: ScaleGestureDetector): Boolean {
                if (mode != "text" || editing !in recipe.marks.indices) return false
                editText { it.copy(size = (it.size * d.scaleFactor).coerceIn(0.003f, 0.06f)) }
                return true
            }
        })

        init {
            contentDescription = context.getString(R.string.pg_photo)
        }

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
            current?.let { pts -> if (tool != "eraser") Render.draw(canvas, src, Mark(tool, colour, size, pts), r.width(), r.height()) }
            if (mode == "text") marks.getOrNull(editing)?.takeIf { it.kind == "text" }?.let { m ->
                val b = Render.textBounds(m, r.width(), r.height())
                b.inset(-PlentyUi.dp(context, 6).toFloat(), -PlentyUi.dp(context, 6).toFloat())
                outline.color = 0xFFFFFFFF.toInt()
                canvas.drawRoundRect(b, 12f, 12f, outline)
            }
            canvas.restore()
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            if (mode != "draw" && mode != "text") return false
            val r = picture() ?: return false
            val p = PointF(((e.x - r.left) / r.width()).coerceIn(0f, 1f), ((e.y - r.top) / r.height()).coerceIn(0f, 1f))
            if (mode == "text") return textTouch(e, p, r)
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    parent?.requestDisallowInterceptTouchEvent(true)
                    current = mutableListOf(p)
                    if (tool == "eraser") {
                        erased = false
                        eraseAt(p, r)
                    }
                }
                MotionEvent.ACTION_MOVE -> {
                    val pts = current ?: return true
                    when (tool) {
                        "eraser" -> eraseAt(p, r)
                        "arrow", "box", "circle", "line" -> if (pts.size > 1) pts[1] = p else pts.add(p)
                        else -> pts.add(p)
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    val pts = current ?: return true
                    current = null
                    if (tool == "eraser") {
                        // everything rubbed out in one drag is one undo
                        val b = textBefore
                        textBefore = null
                        if (erased && b != null) {
                            undo.add(b)
                            redo.clear()
                            updateUndo()
                        }
                    } else if (pts.isNotEmpty()) change(recipe.copy(marks = recipe.marks + Mark(tool, colour, size, pts.toList())))
                }
            }
            invalidate()
            return true
        }

        /** The eraser takes away every mark it passes over. */
        private fun eraseAt(p: PointF, r: RectF) {
            val gone = recipe.marks.filter { m -> Render.touches(m, p, 0.025f, r.width(), r.height()) }
            if (gone.isEmpty()) return
            if (!erased) {
                textBefore = recipe
                erased = true
            }
            marksChanged(recipe.copy(marks = recipe.marks - gone.toSet()))
        }

        private fun textTouch(e: MotionEvent, p: PointF, r: RectF): Boolean {
            scaler.onTouchEvent(e)
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    parent?.requestDisallowInterceptTouchEvent(true)
                    val hit = recipe.marks.indexOfLast { it.kind == "text" && Render.touches(it, p, 0f, r.width(), r.height()) }
                    dragStart = p
                    if (hit >= 0) {
                        if (hit != editing) {
                            finishText()
                            editing = hit
                            textBefore = recipe
                            drawPanel()
                        }
                        dragFrom = p
                        textAtStart = recipe.marks[hit]
                    } else dragFrom = null
                }
                MotionEvent.ACTION_MOVE -> {
                    val from = dragFrom ?: return true
                    val start = textAtStart ?: return true
                    if (e.pointerCount > 1) return true
                    val o = start.points.first()
                    editText { it.copy(points = listOf(PointF((o.x + p.x - from.x).coerceIn(0f, 1f), (o.y + p.y - from.y).coerceIn(0f, 1f)))) }
                }
                MotionEvent.ACTION_UP -> {
                    val s = dragStart
                    // a tap on empty photo: done with the text being written, or (with none) a new text there
                    if (dragFrom == null && s != null && kotlin.math.hypot((s.x - p.x).toDouble(), (s.y - p.y).toDouble()) < 0.02) {
                        if (editing >= 0) {
                            finishText()
                            drawPanel()
                        } else newText(p)
                    }
                    dragFrom = null
                    textAtStart = null
                }
            }
            invalidate()
            return true
        }
    }

    // ---------------------------------------------------------------------------------------------- saving

    private fun leave() {
        if (tab == "crop") commitCrop()
        finishText()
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
        finishText()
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
            // the original's own changes only (not a HEIC or WebP name on a JPEG)
            val keepsName = png || name.endsWith(".jpg", true) || name.endsWith(".jpeg", true)
            if (copy || !keepsName) {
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
