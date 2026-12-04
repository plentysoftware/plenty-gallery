package org.plentysoftware.gallery.plenty

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.PointF
import android.graphics.RectF
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.sin
import kotlin.math.sqrt

/**
 * Everything an edit does, as a recipe: turned and flipped, cropped, a filter, light and colour, and markup on top.
 * The same recipe draws the quick preview and, when you save, the full-size photo, so nothing is lost by editing a
 * smaller copy. Every number is relative (0 to 1 across the picture), so it fits any size.
 */
data class Recipe(
    /** Quarter turns clockwise (0 to 3). */
    val turns: Int = 0,
    val flipH: Boolean = false,
    val flipV: Boolean = false,
    /** The part kept, as fractions of the turned picture (left, top, right, bottom), or null for all of it. */
    val crop: RectF? = null,
    /** A filter from the filter pack, by its place in the list (-1 for none). */
    val filter: Int = -1,
    val light: Light = Light(),
    val marks: List<Mark> = emptyList(),
) {
    val isEmpty get() = this == Recipe()
}

/** Light and colour, each from -1 to 1 (0 leaves it as it was). */
data class Light(
    val exposure: Float = 0f,
    val contrast: Float = 0f,
    val highlights: Float = 0f,
    val shadows: Float = 0f,
    val saturation: Float = 0f,
    val warmth: Float = 0f,
    val tint: Float = 0f,
    val fade: Float = 0f,
    val vignette: Float = 0f,
) {
    val isNeutral get() = this == Light()

    fun get(k: String): Float = when (k) {
        "exposure" -> exposure
        "contrast" -> contrast
        "highlights" -> highlights
        "shadows" -> shadows
        "saturation" -> saturation
        "warmth" -> warmth
        "tint" -> tint
        "fade" -> fade
        "vignette" -> vignette
        else -> 0f
    }

    fun with(k: String, v: Float): Light {
        val x = v.coerceIn(-1f, 1f)
        return when (k) {
            "exposure" -> copy(exposure = x)
            "contrast" -> copy(contrast = x)
            "highlights" -> copy(highlights = x)
            "shadows" -> copy(shadows = x)
            "saturation" -> copy(saturation = x)
            "warmth" -> copy(warmth = x)
            "tint" -> copy(tint = x)
            "fade" -> copy(fade = x.coerceAtLeast(0f))
            "vignette" -> copy(vignette = x)
            else -> this
        }
    }
}

/**
 * One mark on the picture. [points] are fractions of the width and height; [size] a fraction of the width.
 * Kinds: pen, highlighter, arrow, line, box, circle, text, blur.
 */
data class Mark(val kind: String, val colour: Int, val size: Float, val points: List<PointF>, val text: String = "")

object Render {
    /** Turned, flipped and cropped. */
    fun geometry(src: Bitmap, r: Recipe): Bitmap {
        var b = src
        if (r.turns % 4 != 0 || r.flipH || r.flipV) {
            val m = Matrix()
            m.postRotate(90f * (r.turns % 4))
            m.postScale(if (r.flipH) -1f else 1f, if (r.flipV) -1f else 1f)
            b = Bitmap.createBitmap(src, 0, 0, src.width, src.height, m, true)
        }
        val c = r.crop ?: return b
        val x = (c.left * b.width).toInt().coerceIn(0, b.width - 1)
        val y = (c.top * b.height).toInt().coerceIn(0, b.height - 1)
        val w = ((c.right - c.left) * b.width).toInt().coerceIn(1, b.width - x)
        val h = ((c.bottom - c.top) * b.height).toInt().coerceIn(1, b.height - y)
        return Bitmap.createBitmap(b, x, y, w, h)
    }

    private fun smooth(e0: Float, e1: Float, x: Float): Float {
        val t = ((x - e0) / (e1 - e0)).coerceIn(0f, 1f)
        return t * t * (3 - 2 * t)
    }

    /** Light and colour, a row at a time (a 50-megapixel photo never needs a second copy in memory). */
    fun light(b: Bitmap, l: Light): Bitmap {
        if (l.isNeutral) return b
        val out = if (b.isMutable && b.config == Bitmap.Config.ARGB_8888) b else b.copy(Bitmap.Config.ARGB_8888, true)
        val w = out.width
        val h = out.height
        val row = IntArray(w)
        val gain = 2f.pow(l.exposure * 1.5f)
        val cx = w / 2f
        val cy = h / 2f
        val maxD = sqrt(cx * cx + cy * cy)
        for (y in 0 until h) {
            out.getPixels(row, 0, w, 0, y, w, 1)
            for (x in 0 until w) {
                val p = row[x]
                var r = Color.red(p) / 255f
                var g = Color.green(p) / 255f
                var bl = Color.blue(p) / 255f
                r *= gain; g *= gain; bl *= gain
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
                if (l.saturation != 0f) {
                    val k = 1 + l.saturation
                    val y2 = 0.2126f * r + 0.7152f * g + 0.0722f * bl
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
                row[x] = Color.argb(Color.alpha(p), (r.coerceIn(0f, 1f) * 255).toInt(), (g.coerceIn(0f, 1f) * 255).toInt(), (bl.coerceIn(0f, 1f) * 255).toInt())
            }
            out.setPixels(row, 0, w, 0, y, w, 1)
        }
        return out
    }

    /** The marks, drawn onto [b] (which must be mutable). */
    fun marks(b: Bitmap, marks: List<Mark>) {
        if (marks.isEmpty()) return
        val c = Canvas(b)
        for (m in marks) draw(c, b, m, b.width.toFloat(), b.height.toFloat())
    }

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
            "text" -> {
                val t = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                    color = m.colour
                    textSize = stroke * 6f
                    isFakeBoldText = true
                    setShadowLayer(stroke * 0.6f, 0f, stroke * 0.2f, if (Color.luminance(m.colour) > 0.5f) 0x99000000.toInt() else 0x99FFFFFF.toInt())
                }
                c.drawText(m.text, pts.first().x, pts.first().y, t)
            }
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
}
