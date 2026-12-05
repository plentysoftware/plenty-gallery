package org.plentysoftware.gallery.plenty

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PointF
import android.graphics.RectF
import android.graphics.Typeface
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Everything an edit does, as a recipe: turned, flipped and straightened, cropped, a filter (and how strong), light,
 * colour and detail, and drawing and text on top. The same recipe draws the quick preview and, when you save, the
 * full-size photo, so nothing is lost by editing a smaller copy. Every number is relative (0 to 1 across the picture),
 * so it fits any size.
 */
data class Recipe(
    /** Quarter turns clockwise (0 to 3). */
    val turns: Int = 0,
    val flipH: Boolean = false,
    val flipV: Boolean = false,
    /** Straightened by this many degrees (-45 to 45), zoomed in just enough to keep the corners filled. */
    val angle: Float = 0f,
    /** The part kept, as fractions of the turned and straightened picture (left, top, right, bottom), or null for all of it. */
    val crop: RectF? = null,
    /** A filter from the filter pack, by its place in the list (-1 for none). */
    val filter: Int = -1,
    /** How strong the filter is (0 to 1). */
    val filterStrength: Float = 1f,
    val light: Light = Light(),
    val marks: List<Mark> = emptyList(),
) {
    val isEmpty get() = this == Recipe()
}

/** Light, colour, detail and effects, each from -1 to 1 (0 leaves it as it was; some only go up from 0). */
data class Light(
    val brightness: Float = 0f,
    val exposure: Float = 0f,
    val contrast: Float = 0f,
    val highlights: Float = 0f,
    val shadows: Float = 0f,
    val saturation: Float = 0f,
    val vibrance: Float = 0f,
    val warmth: Float = 0f,
    val tint: Float = 0f,
    val sharpen: Float = 0f,
    val clarity: Float = 0f,
    val fade: Float = 0f,
    val vignette: Float = 0f,
    val grain: Float = 0f,
) {
    val isNeutral get() = this == Light()

    /** Only needs the pixels around each one (sharpen, clarity), which is a separate pass. */
    val needsDetail get() = sharpen != 0f || clarity != 0f

    fun get(k: String): Float = when (k) {
        "brightness" -> brightness
        "exposure" -> exposure
        "contrast" -> contrast
        "highlights" -> highlights
        "shadows" -> shadows
        "saturation" -> saturation
        "vibrance" -> vibrance
        "warmth" -> warmth
        "tint" -> tint
        "sharpen" -> sharpen
        "clarity" -> clarity
        "fade" -> fade
        "vignette" -> vignette
        "grain" -> grain
        else -> 0f
    }

    fun with(k: String, v: Float): Light {
        val x = v.coerceIn(-1f, 1f)
        val up = x.coerceAtLeast(0f)
        return when (k) {
            "brightness" -> copy(brightness = x)
            "exposure" -> copy(exposure = x)
            "contrast" -> copy(contrast = x)
            "highlights" -> copy(highlights = x)
            "shadows" -> copy(shadows = x)
            "saturation" -> copy(saturation = x)
            "vibrance" -> copy(vibrance = x)
            "warmth" -> copy(warmth = x)
            "tint" -> copy(tint = x)
            "sharpen" -> copy(sharpen = up)
            "clarity" -> copy(clarity = x)
            "fade" -> copy(fade = up)
            "vignette" -> copy(vignette = x)
            "grain" -> copy(grain = up)
            else -> this
        }
    }

    companion object {
        /** Sliders that start at 0 and only go up. */
        val ONLY_UP = setOf("sharpen", "fade", "grain")
    }
}

/**
 * One mark on the picture. [points] are fractions of the width and height; [size] a fraction of the width.
 * Kinds: pen, highlighter, arrow, line, box, circle, text, blur. Text has a [font] (sans, serif, mono, round, hand)
 * and a [style] (shadow, outline, box).
 */
data class Mark(
    val kind: String,
    val colour: Int,
    val size: Float,
    val points: List<PointF>,
    val text: String = "",
    val font: String = "sans",
    val style: String = "shadow",
)

object Render {
    /** How much a picture is zoomed in when straightened by [degrees], so no empty corners show. */
    fun straightenScale(w: Float, h: Float, degrees: Float): Float {
        if (degrees == 0f || w <= 0f || h <= 0f) return 1f
        val r = Math.toRadians(abs(degrees).toDouble())
        val c = cos(r).toFloat()
        val s = sin(r).toFloat()
        return min(w / (w * c + h * s), h / (w * s + h * c))
    }

    /** Turned, flipped, straightened and cropped. */
    fun geometry(src: Bitmap, r: Recipe): Bitmap {
        var b = src
        if (r.turns % 4 != 0 || r.flipH || r.flipV) {
            val m = Matrix()
            m.postRotate(90f * (r.turns % 4))
            m.postScale(if (r.flipH) -1f else 1f, if (r.flipV) -1f else 1f)
            b = Bitmap.createBitmap(src, 0, 0, src.width, src.height, m, true)
        }
        if (r.angle != 0f) b = straighten(b, r.angle)
        val c = r.crop ?: return b
        val x = (c.left * b.width).toInt().coerceIn(0, b.width - 1)
        val y = (c.top * b.height).toInt().coerceIn(0, b.height - 1)
        val w = ((c.right - c.left) * b.width).toInt().coerceIn(1, b.width - x)
        val h = ((c.bottom - c.top) * b.height).toInt().coerceIn(1, b.height - y)
        return Bitmap.createBitmap(b, x, y, w, h)
    }

    /** Turned a little (a wonky horizon), the same size, zoomed in to keep the corners filled. */
    fun straighten(b: Bitmap, degrees: Float): Bitmap {
        val w = b.width
        val h = b.height
        val s = straightenScale(w.toFloat(), h.toFloat(), degrees)
        val ow = max(1, (w * s).toInt())
        val oh = max(1, (h * s).toInt())
        val out = Bitmap.createBitmap(ow, oh, Bitmap.Config.ARGB_8888)
        val c = Canvas(out)
        c.translate(ow / 2f, oh / 2f)
        c.rotate(degrees)
        c.drawBitmap(b, -w / 2f, -h / 2f, Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG))
        return out
    }

    private fun smooth(e0: Float, e1: Float, x: Float): Float {
        val t = ((x - e0) / (e1 - e0)).coerceIn(0f, 1f)
        return t * t * (3 - 2 * t)
    }

    /** The same grain for the same place in the picture, whatever its size. */
    fun noise(x: Int, y: Int): Float {
        var n = x * 374761393 + y * 668265263
        n = (n xor (n ushr 13)) * 1274126177
        n = n xor (n ushr 16)
        return (n and 0xFFFF) / 65535f - 0.5f
    }

    /** Light, colour and effects, a row at a time (a 50-megapixel photo never needs a second copy in memory). */
    fun light(b: Bitmap, l: Light): Bitmap {
        if (l.isNeutral) return b
        var out = if (b.isMutable && b.config == Bitmap.Config.ARGB_8888) b else b.copy(Bitmap.Config.ARGB_8888, true)
        if (l.needsDetail) out = detail(out, l.sharpen, l.clarity)
        val w = out.width
        val h = out.height
        val row = IntArray(w)
        val gain = 2f.pow(l.exposure * 1.5f)
        val cx = w / 2f
        val cy = h / 2f
        val maxD = sqrt(cx * cx + cy * cy)
        // grain the same size on the preview and the full photo: one grain is about 1/1200 of the width
        val grainStep = max(1f, w / 1200f)
        for (y in 0 until h) {
            out.getPixels(row, 0, w, 0, y, w, 1)
            for (x in 0 until w) {
                val p = row[x]
                var r = Color.red(p) / 255f
                var g = Color.green(p) / 255f
                var bl = Color.blue(p) / 255f
                r *= gain; g *= gain; bl *= gain
                if (l.brightness != 0f) {
                    val d = l.brightness * 0.25f
                    r += d; g += d; bl += d
                }
                if (l.contrast != 0f) {
                    val k = 1 + l.contrast
                    r = (r - 0.5f) * k + 0.5f; g = (g - 0.5f) * k + 0.5f; bl = (bl - 0.5f) * k + 0.5f
                }
                val lum = 0.2126f * r + 0.7152f * g + 0.0722f * bl
                if (l.highlights != 0f) {
                    val d = l.highlights * 0.35f * smooth(0.45f, 1f, lum)
                    r += d; g += d; bl += d
                }
                if (l.shadows != 0f) {
                    val d = l.shadows * 0.35f * (1 - smooth(0f, 0.55f, lum))
                    r += d; g += d; bl += d
                }
                if (l.saturation != 0f || l.vibrance != 0f) {
                    val y2 = 0.2126f * r + 0.7152f * g + 0.0722f * bl
                    var k = 1 + l.saturation
                    if (l.vibrance != 0f) {
                        // vibrance: more for dull colours, less for ones already strong (skin stays natural)
                        val mx = max(r, max(g, bl))
                        val mn = min(r, min(g, bl))
                        val sat = if (mx <= 0f) 0f else (mx - mn) / mx
                        k *= 1 + l.vibrance * (1 - sat)
                    }
                    r = y2 + (r - y2) * k; g = y2 + (g - y2) * k; bl = y2 + (bl - y2) * k
                }
                if (l.warmth != 0f) {
                    r += l.warmth * 0.12f; bl -= l.warmth * 0.12f
                }
                if (l.tint != 0f) g -= l.tint * 0.1f
                if (l.fade > 0f) {
                    r = r * (1 - l.fade * 0.3f) + l.fade * 0.12f
                    g = g * (1 - l.fade * 0.3f) + l.fade * 0.12f
                    bl = bl * (1 - l.fade * 0.3f) + l.fade * 0.12f
                }
                if (l.vignette != 0f) {
                    val dx = x - cx
                    val dy = y - cy
                    val d = sqrt(dx * dx + dy * dy) / maxD
                    val k = 1 - l.vignette * 0.85f * smooth(0.35f, 1f, d)
                    r *= k; g *= k; bl *= k
                }
                if (l.grain > 0f) {
                    val n = noise((x / grainStep).toInt(), (y / grainStep).toInt()) * l.grain * 0.22f
                    r += n; g += n; bl += n
                }
                row[x] = Color.argb(Color.alpha(p), (r.coerceIn(0f, 1f) * 255).toInt(), (g.coerceIn(0f, 1f) * 255).toInt(), (bl.coerceIn(0f, 1f) * 255).toInt())
            }
            out.setPixels(row, 0, w, 0, y, w, 1)
        }
        return out
    }

    /**
     * Sharpen (the fine edges, from the 3×3 pixels around each one) and clarity (bigger shapes: the difference from a
     * soft copy one sixteenth the size, mostly in the mid-tones). Three rows of the original at a time, so a big photo
     * never needs a second full copy.
     */
    fun detail(b: Bitmap, sharpen: Float, clarity: Float): Bitmap {
        val w = b.width
        val h = b.height
        if (w < 3 || h < 3) return b
        val soft = if (clarity != 0f) {
            val sw = max(2, w / 16)
            val sh = max(2, h / 16)
            val s = Bitmap.createScaledBitmap(b, sw, sh, true)
            IntArray(sw * sh).also { s.getPixels(it, 0, sw, 0, 0, sw, sh); if (s != b) s.recycle() } to (sw to sh)
        } else null
        var prev = IntArray(w)
        var cur = IntArray(w)
        var next = IntArray(w)
        b.getPixels(cur, 0, w, 0, 0, w, 1)
        prev = cur.copyOf()
        val out = IntArray(w)
        val amount = sharpen * 1.6f
        for (y in 0 until h) {
            if (y + 1 < h) b.getPixels(next, 0, w, 0, y + 1, w, 1) else System.arraycopy(cur, 0, next, 0, w)
            for (x in 0 until w) {
                val p = cur[x]
                var r = Color.red(p).toFloat()
                var g = Color.green(p).toFloat()
                var bl = Color.blue(p).toFloat()
                if (amount > 0f) {
                    var sr = 0f
                    var sg = 0f
                    var sb = 0f
                    for (dx in -1..1) {
                        val xx = (x + dx).coerceIn(0, w - 1)
                        for (q in intArrayOf(prev[xx], cur[xx], next[xx])) {
                            sr += Color.red(q); sg += Color.green(q); sb += Color.blue(q)
                        }
                    }
                    r += (r - sr / 9f) * amount
                    g += (g - sg / 9f) * amount
                    bl += (bl - sb / 9f) * amount
                }
                if (soft != null) {
                    val (px, dims) = soft
                    val (sw, sh) = dims
                    // the soft copy, read smoothly between its pixels
                    val fx = (x + 0.5f) * sw / w - 0.5f
                    val fy = (y + 0.5f) * sh / h - 0.5f
                    val x0 = fx.toInt().coerceIn(0, sw - 1)
                    val y0 = fy.toInt().coerceIn(0, sh - 1)
                    val x1 = min(x0 + 1, sw - 1)
                    val y1 = min(y0 + 1, sh - 1)
                    val tx = (fx - x0).coerceIn(0f, 1f)
                    val ty = (fy - y0).coerceIn(0f, 1f)
                    val a = px[y0 * sw + x0]
                    val bq = px[y0 * sw + x1]
                    val c = px[y1 * sw + x0]
                    val d = px[y1 * sw + x1]
                    fun mixc(ch: (Int) -> Int): Float {
                        val top = ch(a) + (ch(bq) - ch(a)) * tx
                        val bottom = ch(c) + (ch(d) - ch(c)) * tx
                        return top + (bottom - top) * ty
                    }
                    val lum = (0.2126f * r + 0.7152f * g + 0.0722f * bl) / 255f
                    val mid = 1f - abs(lum - 0.5f) * 2f
                    val k = clarity * 0.9f * (0.35f + 0.65f * mid)
                    r += (r - mixc(Color::red)) * k
                    g += (g - mixc(Color::green)) * k
                    bl += (bl - mixc(Color::blue)) * k
                }
                out[x] = Color.argb(Color.alpha(p), r.toInt().coerceIn(0, 255), g.toInt().coerceIn(0, 255), bl.toInt().coerceIn(0, 255))
            }
            b.setPixels(out, 0, w, 0, y, w, 1)
            val t = prev
            prev = cur
            cur = next
            next = t
        }
        return b
    }

    /**
     * Auto: a gentle fix worked out from the picture itself. Brighter if it's dark, a little more contrast if it's
     * flat, shadows lifted if they're crushed, and a touch more colour.
     */
    fun auto(b: Bitmap): Light {
        val step = max(1, max(b.width, b.height) / 200)
        val hist = IntArray(256)
        var n = 0
        var y = 0
        val row = IntArray(b.width)
        while (y < b.height) {
            b.getPixels(row, 0, b.width, 0, y, b.width, 1)
            var x = 0
            while (x < b.width) {
                val p = row[x]
                hist[((0.2126f * Color.red(p) + 0.7152f * Color.green(p) + 0.0722f * Color.blue(p)).toInt()).coerceIn(0, 255)]++
                n++
                x += step
            }
            y += step
        }
        return autoFrom(hist, n)
    }

    /** [auto] from a brightness histogram (256 buckets) of [n] samples. */
    fun autoFrom(hist: IntArray, n: Int): Light {
        if (n == 0) return Light()
        fun pct(p: Float): Int {
            var seen = 0
            for (i in 0..255) {
                seen += hist[i]
                if (seen >= n * p) return i
            }
            return 255
        }
        var sum = 0L
        for (i in 0..255) sum += i.toLong() * hist[i]
        val mean = sum / n.toFloat() / 255f
        val lo = pct(0.02f) / 255f
        val hi = pct(0.98f) / 255f
        val spread = (hi - lo).coerceAtLeast(0.05f)
        val exposure = ((0.48f - mean) * 1.1f).coerceIn(-0.35f, 0.45f)
        val contrast = ((0.75f - spread) * 0.6f).coerceIn(0f, 0.3f)
        val shadows = if (lo < 0.04f) 0.25f else if (lo < 0.08f) 0.12f else 0f
        val highlights = if (hi > 0.98f) -0.2f else 0f
        fun r(v: Float) = (v * 100).toInt() / 100f
        return Light(exposure = r(exposure), contrast = r(contrast), shadows = r(shadows), highlights = r(highlights), vibrance = 0.15f)
    }

    /** The filtered picture mixed back with the one before it ([strength] 0 to 1), into [filtered]. */
    fun blend(before: Bitmap, filtered: Bitmap, strength: Float): Bitmap {
        if (strength >= 0.999f || before.width != filtered.width || before.height != filtered.height) return filtered
        val w = before.width
        val a = IntArray(w)
        val c = IntArray(w)
        for (y in 0 until before.height) {
            before.getPixels(a, 0, w, 0, y, w, 1)
            filtered.getPixels(c, 0, w, 0, y, w, 1)
            for (x in 0 until w) {
                val p = a[x]
                val q = c[x]
                c[x] = Color.argb(
                    Color.alpha(q),
                    (Color.red(p) + (Color.red(q) - Color.red(p)) * strength).toInt(),
                    (Color.green(p) + (Color.green(q) - Color.green(p)) * strength).toInt(),
                    (Color.blue(p) + (Color.blue(q) - Color.blue(p)) * strength).toInt(),
                )
            }
            filtered.setPixels(c, 0, w, 0, y, w, 1)
        }
        return filtered
    }

    /** The marks, drawn onto [b] (which must be mutable). */
    fun marks(b: Bitmap, marks: List<Mark>) {
        if (marks.isEmpty()) return
        val c = Canvas(b)
        for (m in marks) draw(c, b, m, b.width.toFloat(), b.height.toFloat())
    }

    fun typeface(font: String): Typeface = when (font) {
        "serif" -> Typeface.create(Typeface.SERIF, Typeface.BOLD)
        "mono" -> Typeface.create(Typeface.MONOSPACE, Typeface.BOLD)
        "round" -> Typeface.create("sans-serif-condensed", Typeface.BOLD)
        "hand" -> Typeface.create("cursive", Typeface.BOLD)
        "thin" -> Typeface.create("sans-serif-light", Typeface.NORMAL)
        else -> Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
    }

    /** The text's size on a picture [w] across. */
    fun textSize(m: Mark, w: Float) = max(6f, m.size * w * 6f)

    private fun textPaint(m: Mark, w: Float) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textSize = textSize(m, w)
        typeface = typeface(m.font)
        textAlign = Paint.Align.CENTER
    }

    /** Where a text mark sits on a picture [w] × [h] (its point is the middle of the text). */
    fun textBounds(m: Mark, w: Float, h: Float): RectF {
        val p = textPaint(m, w)
        val lines = m.text.split('\n')
        val lh = p.fontSpacing
        val tw = lines.maxOf { p.measureText(it) }
        val th = lh * lines.size
        val pad = if (m.style == "box") p.textSize * 0.45f else p.textSize * 0.15f
        val cx = m.points.first().x * w
        val cy = m.points.first().y * h
        return RectF(cx - tw / 2 - pad, cy - th / 2 - pad, cx + tw / 2 + pad, cy + th / 2 + pad)
    }

    /** Black or white, whichever reads better on [c]. */
    fun onColour(c: Int) = if (Color.luminance(c) > 0.45f) 0xFF14171B.toInt() else 0xFFFFFFFF.toInt()

    /** One mark on a canvas the size of the picture ([w] × [h]); [source] is what's under it (for blur). */
    fun draw(c: Canvas, source: Bitmap?, m: Mark, w: Float, h: Float) {
        if (m.points.isEmpty()) return
        val pts = m.points.map { PointF(it.x * w, it.y * h) }
        val stroke = max(1f, m.size * w)
        val p = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = m.colour
            style = Paint.Style.STROKE
            strokeWidth = stroke
            strokeCap = Paint.Cap.ROUND
            strokeJoin = Paint.Join.ROUND
        }
        when (m.kind) {
            "highlighter" -> {
                p.alpha = 110
                p.strokeCap = Paint.Cap.SQUARE
                p.strokeWidth = stroke * 2.5f
                c.drawPath(path(pts), p)
            }
            "line" -> c.drawLine(pts.first().x, pts.first().y, pts.last().x, pts.last().y, p)
            "arrow" -> {
                val a = pts.first()
                val b = pts.last()
                c.drawLine(a.x, a.y, b.x, b.y, p)
                val ang = atan2((b.y - a.y).toDouble(), (b.x - a.x).toDouble())
                val head = stroke * 4f
                for (s in listOf(-0.5, 0.5)) {
                    val t = ang + Math.PI + s
                    c.drawLine(b.x, b.y, (b.x + head * cos(t)).toFloat(), (b.y + head * sin(t)).toFloat(), p)
                }
            }
            "box" -> c.drawRect(min(pts.first().x, pts.last().x), min(pts.first().y, pts.last().y), max(pts.first().x, pts.last().x), max(pts.first().y, pts.last().y), p)
            "circle" -> c.drawOval(RectF(min(pts.first().x, pts.last().x), min(pts.first().y, pts.last().y), max(pts.first().x, pts.last().x), max(pts.first().y, pts.last().y)), p)
            "text" -> drawText(c, m, w, h)
            "blur" -> if (source != null) {
                // pixelate whatever is under the brush: number plates, faces, an address
                val block = max(4, (w / 40).toInt())
                val small = Bitmap.createScaledBitmap(source, max(1, source.width / block), max(1, source.height / block), false)
                val big = Bitmap.createScaledBitmap(small, source.width, source.height, false)
                val clip = Path()
                for (pt in pts) clip.addCircle(pt.x, pt.y, stroke * 1.5f, Path.Direction.CW)
                c.save()
                c.clipPath(clip)
                c.drawBitmap(big, null, RectF(0f, 0f, w, h), null)
                c.restore()
                if (small != source) small.recycle()
                big.recycle()
            }
            else -> c.drawPath(path(pts), p)
        }
    }

    private fun drawText(c: Canvas, m: Mark, w: Float, h: Float) {
        if (m.text.isBlank()) return
        val p = textPaint(m, w)
        val lines = m.text.split('\n')
        val lh = p.fontSpacing
        val box = textBounds(m, w, h)
        val cx = m.points.first().x * w
        // the first line's baseline, so the block is centred on the point
        var y = box.top + (box.height() - lh * lines.size) / 2f - p.fontMetrics.ascent
        when (m.style) {
            "box" -> {
                val r = p.textSize * 0.35f
                c.drawRoundRect(box, r, r, Paint(Paint.ANTI_ALIAS_FLAG).apply { color = m.colour })
                p.color = onColour(m.colour)
                for (l in lines) {
                    c.drawText(l, cx, y, p)
                    y += lh
                }
            }
            "outline" -> {
                val edge = Paint(p).apply {
                    style = Paint.Style.STROKE
                    strokeWidth = p.textSize * 0.12f
                    strokeJoin = Paint.Join.ROUND
                    color = onColour(m.colour)
                }
                p.color = m.colour
                for (l in lines) {
                    c.drawText(l, cx, y, edge)
                    c.drawText(l, cx, y, p)
                    y += lh
                }
            }
            "plain" -> {
                p.color = m.colour
                for (l in lines) {
                    c.drawText(l, cx, y, p)
                    y += lh
                }
            }
            else -> {
                p.color = m.colour
                p.setShadowLayer(p.textSize * 0.1f, 0f, p.textSize * 0.04f, if (Color.luminance(m.colour) > 0.5f) 0x99000000.toInt() else 0x99FFFFFF.toInt())
                for (l in lines) {
                    c.drawText(l, cx, y, p)
                    y += lh
                }
            }
        }
    }

    private fun path(pts: List<PointF>) = Path().apply {
        moveTo(pts.first().x, pts.first().y)
        if (pts.size == 1) lineTo(pts.first().x + 0.1f, pts.first().y)
        for (i in 1 until pts.size) {
            val a = pts[i - 1]
            val b = pts[i]
            quadTo(a.x, a.y, (a.x + b.x) / 2, (a.y + b.y) / 2)
        }
        lineTo(pts.last().x, pts.last().y)
    }

    /** Is [p] (fractions) on or near mark [m], [reach] being how near counts (a fraction of the width)? */
    fun touches(m: Mark, p: PointF, reach: Float, w: Float, h: Float): Boolean {
        if (m.kind == "text") {
            val b = textBounds(m, w, h)
            return b.contains(p.x * w, p.y * h)
        }
        val pts = m.points
        if (m.kind in setOf("arrow", "line", "box", "circle") && pts.size >= 2) {
            val a = pts.first()
            val b = pts.last()
            val edges = when (m.kind) {
                "box", "circle" -> listOf(PointF(a.x, a.y) to PointF(b.x, a.y), PointF(b.x, a.y) to PointF(b.x, b.y), PointF(b.x, b.y) to PointF(a.x, b.y), PointF(a.x, b.y) to PointF(a.x, a.y))
                else -> listOf(a to b)
            }
            return edges.any { (s, e) -> segDist(p, s, e, w, h) < reach * w + m.size * w }
        }
        for (i in pts.indices) {
            val s = pts[i]
            val e = pts.getOrElse(i + 1) { s }
            if (segDist(p, s, e, w, h) < reach * w + m.size * w) return true
        }
        return false
    }

    /** How far [p] is from the line from [a] to [b], in pixels on a picture [w] × [h]. */
    fun segDist(p: PointF, a: PointF, b: PointF, w: Float, h: Float): Float {
        val px = p.x * w
        val py = p.y * h
        val ax = a.x * w
        val ay = a.y * h
        val bx = b.x * w
        val by = b.y * h
        val dx = bx - ax
        val dy = by - ay
        val len = dx * dx + dy * dy
        val t = if (len == 0f) 0f else (((px - ax) * dx + (py - ay) * dy) / len).coerceIn(0f, 1f)
        val qx = ax + t * dx - px
        val qy = ay + t * dy - py
        return sqrt(qx * qx + qy * qy)
    }
}
