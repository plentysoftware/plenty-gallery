package org.plentysoftware.gallery.plenty

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.PointF
import android.graphics.RectF
import android.graphics.SurfaceTexture
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.MotionEvent
import android.view.Surface
import android.view.TextureView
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
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.Player
import androidx.media3.common.VideoSize
import androidx.media3.exoplayer.ExoPlayer
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.gallery.R
import org.plentysoftware.gallery.activities.SimpleActivity
import org.plentysoftware.gallery.helpers.PATH
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyAlertBuilder
import java.io.File
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min

/**
 * Plenty Gallery's video editor, for the basics: Trim (keep the part you want), Turn, Sound (keep it or mute it),
 * Text on the video, and Frame (save the picture at any moment as a photo). Nothing is changed until you save, and
 * saving always makes a new video beside the original (the original is never changed). The work is done on the phone
 * by Media3 Transformer, with the phone's own video encoder.
 */
class PlentyVideoEditActivity : SimpleActivity() {
    companion object {
        private const val BG = 0xFF14171B.toInt()
        private const val PANEL = 0xFF1E2228.toInt()
        private const val CHIP = 0xFF2C323A.toInt()
        private const val INK = 0xFFF2F3F5.toInt()
        private const val MUTED = 0xFFA9B0BA.toInt()
        val TABS = listOf("trim", "turn", "sound", "text", "frame")
    }

    private val accent by lazy {
        val a = PlentyTheme.buttonColor(this)
        if (PlentyTheme.contrastRatio(a, PANEL) >= 4.5) a else PlentyTheme.mix(a, 0xFFFFFFFF.toInt(), 0.45f)
    }
    private var path = ""
    private var player: ExoPlayer? = null
    private var surface: Surface? = null
    private var durationMs = 0L
    private var hasAudio = true
    /** The video as it shows (its own turn already applied). */
    private var videoW = 0
    private var videoH = 0

    private var edit = VideoEdit()
    private val undo = ArrayList<VideoEdit>()
    private var tab = "trim"
    private var editing = -1
    private var textBefore: VideoEdit? = null
    private var textColour = PlentyEditActivity.COLOURS[0]
    private var textFont = "sans"
    private var textStyle = "box"
    private var exporting: VideoExport? = null

    private lateinit var stage: FrameLayout
    private lateinit var texture: TextureView
    private lateinit var textOverlay: TextOverlayView
    private lateinit var playBtn: ImageView
    private lateinit var panel: LinearLayout
    private lateinit var tabs: LinearLayout
    private lateinit var undoBtn: ImageView
    private val ticker = Handler(Looper.getMainLooper())

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        path = intent.getStringExtra(PATH) ?: intent.data?.path ?: ""
        if (path.isEmpty() || !File(path).exists()) {
            toast(org.fossify.commons.R.string.unknown_error_occurred)
            finish()
            return
        }
        window.statusBarColor = BG
        window.navigationBarColor = BG
        buildLayout()
        ensureBackgroundThread {
            val r = MediaMetadataRetriever()
            try {
                r.setDataSource(path)
                durationMs = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION)?.toLongOrNull() ?: 0L
                hasAudio = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_HAS_AUDIO) == "yes"
                val w = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH)?.toIntOrNull() ?: 0
                val h = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT)?.toIntOrNull() ?: 0
                val rot = r.extractMetadata(MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION)?.toIntOrNull() ?: 0
                videoW = if (rot % 180 != 0) h else w
                videoH = if (rot % 180 != 0) w else h
            } catch (_: Exception) {
            } finally {
                try {
                    r.release()
                } catch (_: Exception) {
                }
            }
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                edit = edit.copy(endMs = durationMs)
                fit()
                drawPanel()
                startPlayer()
            }
        }
    }

    override fun onPause() {
        super.onPause()
        player?.pause()
        updatePlay()
    }

    override fun onDestroy() {
        super.onDestroy()
        ticker.removeCallbacksAndMessages(null)
        player?.release()
        player = null
        exporting?.cancel()
    }

    // ---------------------------------------------------------------------------------------------- playing

    private fun startPlayer() {
        val p = ExoPlayer.Builder(this, Formats.renderers(this)).build()
        player = p
        p.setMediaItem(MediaItem.fromUri(Uri.fromFile(File(path))))
        surface?.let { p.setVideoSurface(it) }
        p.addListener(object : Player.Listener {
            override fun onVideoSizeChanged(size: VideoSize) {
                if (size.width > 0 && videoW == 0) {
                    videoW = size.width
                    videoH = (size.height / size.pixelWidthHeightRatio).toInt()
                    fit()
                }
            }

            override fun onIsPlayingChanged(isPlaying: Boolean) {
                updatePlay()
                if (isPlaying) tick()
            }
            override fun onPlayerError(error: androidx.media3.common.PlaybackException) {
                toast(R.string.pg_video_cant_play)
            }
        })
        p.volume = if (edit.mute) 0f else 1f
        p.prepare()
        p.seekTo(edit.startMs)
    }

    /**
     * While it plays: keeps it inside the trimmed part (round and round), and moves the frame picker along. Only while
     * it plays, so the phone (and a screen reader) can rest when it's paused.
     */
    private fun tick() {
        ticker.removeCallbacksAndMessages(null)
        ticker.postDelayed(object : Runnable {
            override fun run() {
                val p = player ?: return
                if (!p.isPlaying) return
                val end = if (edit.endMs > 0) edit.endMs else durationMs
                if (p.currentPosition >= end) p.seekTo(edit.startMs)
                if (tab == "frame" || tab == "trim") panelTick?.invoke(p.currentPosition)
                ticker.postDelayed(this, 60)
            }
        }, 60)
    }

    private var panelTick: ((Long) -> Unit)? = null

    private fun togglePlay() {
        val p = player ?: return
        if (p.isPlaying) p.pause() else {
            val end = if (edit.endMs > 0) edit.endMs else durationMs
            if (p.currentPosition < edit.startMs || p.currentPosition >= end - 50) p.seekTo(edit.startMs)
            p.play()
        }
        updatePlay()
    }

    private fun updatePlay() {
        if (!::playBtn.isInitialized) return
        val playing = player?.isPlaying == true
        playBtn.setImageResource(if (playing) R.drawable.pg_ic_pause else R.drawable.pg_ic_play)
        playBtn.contentDescription = getString(if (playing) R.string.pg_pause else R.string.pg_play)
        playBtn.animate().alpha(if (playing) 0.0f else 1f).setDuration(200).start()
    }

    /** The video fitted into the middle, turned the way the edit says. */
    private fun fit() {
        if (!::stage.isInitialized || videoW <= 0 || videoH <= 0 || stage.width == 0) {
            if (::stage.isInitialized) stage.post { if (stage.width > 0 && videoW > 0) fit() }
            return
        }
        val turned = edit.turns % 2 == 1
        val shownW = if (turned) videoH else videoW
        val shownH = if (turned) videoW else videoH
        val scale = min(stage.width / shownW.toFloat(), stage.height / shownH.toFloat())
        // the texture is laid out at the video's own shape, then turned
        val tw = (videoW * scale).toInt()
        val th = (videoH * scale).toInt()
        texture.layoutParams = FrameLayout.LayoutParams(tw, th, Gravity.CENTER)
        texture.rotation = 90f * edit.turns
        textOverlay.layoutParams = FrameLayout.LayoutParams((shownW * scale).toInt(), (shownH * scale).toInt(), Gravity.CENTER)
        textOverlay.invalidate()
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
        setOnClickListener { onClick() }
        setOnLongClickListener { toast(label); true }
        layoutParams = LinearLayout.LayoutParams(dp(48), dp(48))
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

    private fun pill(t: String, on: Boolean, icon: Int = 0, onClick: () -> Unit) = TextView(this).apply {
        text = t
        textSize = 14f
        gravity = Gravity.CENTER
        setTextColor(if (on) Render.onColour(accent) else INK)
        if (on) setTypeface(typeface, android.graphics.Typeface.BOLD)
        background = PlentyUi.rounded(this@PlentyVideoEditActivity, if (on) accent else CHIP, 20)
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

    private fun row(vararg v: View) = HorizontalScrollView(this).apply {
        isHorizontalScrollBarEnabled = false
        addView(LinearLayout(this@PlentyVideoEditActivity).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            v.forEach { addView(it) }
        })
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun buildLayout() {
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setBackgroundColor(BG) }
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(androidx.core.view.WindowInsetsCompat.Type.systemBars() or androidx.core.view.WindowInsetsCompat.Type.ime())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            insets
        }
        val top = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(4), dp(10), dp(4))
        }
        top.addView(iconBtn(R.drawable.pg_ic_close, getString(org.fossify.commons.R.string.cancel)) { leave() })
        top.addView(text(getString(R.string.pg_video_edit), 1.05f, INK, bold = true).apply {
            setPadding(dp(6), 0, 0, 0)
            ViewCompat.setAccessibilityHeading(this, true)
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        undoBtn = iconBtn(R.drawable.pg_ic_undo, getString(R.string.pg_undo)) {
            finishText()
            if (undo.isNotEmpty()) {
                edit = undo.removeAt(undo.size - 1)
                editing = -1
                applied()
            }
        }
        top.addView(undoBtn)
        top.addView(TextView(this).apply {
            text = getString(R.string.pg_save)
            textSize = 15f
            setTypeface(typeface, android.graphics.Typeface.BOLD)
            setTextColor(Render.onColour(accent))
            gravity = Gravity.CENTER
            background = PlentyUi.rounded(this@PlentyVideoEditActivity, accent, 22)
            setPadding(dp(20), dp(10), dp(20), dp(10))
            minHeight = dp(44)
            isClickable = true
            isFocusable = true
            setOnClickListener { save() }
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(6) })
        root.addView(top)

        stage = FrameLayout(this)
        texture = TextureView(this)
        texture.surfaceTextureListener = object : TextureView.SurfaceTextureListener {
            override fun onSurfaceTextureAvailable(st: SurfaceTexture, w: Int, h: Int) {
                surface = Surface(st)
                player?.setVideoSurface(surface)
            }

            override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, w: Int, h: Int) {}
            override fun onSurfaceTextureDestroyed(st: SurfaceTexture): Boolean {
                player?.clearVideoSurface()
                surface?.release()
                surface = null
                return true
            }

            override fun onSurfaceTextureUpdated(st: SurfaceTexture) {}
        }
        textOverlay = TextOverlayView(this)
        playBtn = ImageView(this).apply {
            setImageResource(R.drawable.pg_ic_play)
            imageTintList = ColorStateList.valueOf(0xFFFFFFFF.toInt())
            background = PlentyUi.rounded(this@PlentyVideoEditActivity, 0x99000000.toInt(), 32)
            setPadding(dp(18), dp(18), dp(18), dp(18))
            contentDescription = getString(R.string.pg_play)
            isClickable = true
            isFocusable = true
            setOnClickListener { togglePlay() }
        }
        stage.addView(texture, FrameLayout.LayoutParams(1, 1, Gravity.CENTER))
        stage.addView(textOverlay, FrameLayout.LayoutParams(1, 1, Gravity.CENTER))
        stage.addView(playBtn, FrameLayout.LayoutParams(dp(64), dp(64), Gravity.CENTER))
        stage.setOnClickListener { togglePlay() }
        stage.addOnLayoutChangeListener { _, l, t, r, b, ol, ot, or, ob -> if (r - l != or - ol || b - t != ob - ot) fit() }
        root.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f).apply { setMargins(dp(8), dp(4), dp(8), dp(8)) })

        panel = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = PlentyUi.rounded(this@PlentyVideoEditActivity, PANEL, 24, bottom = false)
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
        updateUndo()
    }

    private fun tabName(id: String) = getString(when (id) {
        "turn" -> R.string.pg_v_turn
        "sound" -> R.string.pg_v_sound
        "text" -> R.string.pg_m_text
        "frame" -> R.string.pg_v_frame
        else -> R.string.pg_v_trim
    })

    private fun drawTabs() {
        tabs.removeAllViews()
        TABS.forEach { id ->
            val icon = when (id) {
                "turn" -> R.drawable.pg_ic_rotate
                "sound" -> if (edit.mute) R.drawable.pg_ic_mute else R.drawable.pg_ic_sound
                "text" -> R.drawable.pg_ic_text
                "frame" -> R.drawable.pg_ic_frame
                else -> R.drawable.pg_ic_trim
            }
            val on = id == tab
            val c = if (on) accent else 0xFFC9CDD3.toInt()
            val label = tabName(id)
            tabs.addView(LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(0, dp(6), 0, dp(4))
                minimumHeight = dp(56)
                addView(FrameLayout(this@PlentyVideoEditActivity).apply {
                    background = if (on) PlentyUi.rounded(this@PlentyVideoEditActivity, PlentyTheme.mix(accent, PANEL, 0.75f), 14) else null
                    setPadding(dp(16), dp(4), dp(16), dp(4))
                    addView(ImageView(this@PlentyVideoEditActivity).apply {
                        setImageResource(icon)
                        imageTintList = ColorStateList.valueOf(c)
                    }, FrameLayout.LayoutParams(dp(22), dp(22)))
                })
                addView(text(label, 0.8f, c, bold = on).apply { gravity = Gravity.CENTER; setPadding(0, dp(3), 0, 0) })
                contentDescription = label
                selectedState(this, on)
                isClickable = true
                isFocusable = true
                setOnClickListener {
                    if (tab == "text" && id != "text") finishText()
                    tab = id
                    textOverlay.editable = id == "text"
                    drawTabs()
                    drawPanel()
                }
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
    }

    private fun drawPanel() {
        panel.removeAllViews()
        panelTick = null
        when (tab) {
            "turn" -> turnPanel()
            "sound" -> soundPanel()
            "text" -> textPanel()
            "frame" -> framePanel()
            else -> trimPanel()
        }
    }

    private fun updateUndo() {
        undoBtn.alpha = if (undo.isEmpty()) 0.35f else 1f
        undoBtn.isEnabled = undo.isNotEmpty()
    }

    private fun change(e: VideoEdit) {
        if (e == edit) return
        undo.add(edit)
        if (undo.size > 60) undo.removeAt(0)
        edit = e
        applied()
    }

    /** The preview shows the edit: sound, turn, text. */
    private fun applied() {
        player?.volume = if (edit.mute) 0f else 1f
        fit()
        textOverlay.invalidate()
        updateUndo()
        drawTabs()
        drawPanel()
    }

    // ---------------------------------------------------------------------------------------------- trim

    private fun trimPanel() {
        val times = text("", 0.95f, INK, bold = true).apply { setPadding(dp(4), 0, dp(4), dp(8)) }
        fun showTimes() {
            times.text = getString(R.string.pg_v_trim_times, VideoEdit.time(edit.startMs), VideoEdit.time(edit.endMs), VideoEdit.time(edit.endMs - edit.startMs))
        }
        showTimes()
        panel.addView(times)
        val bar = RangeBar(this, durationMs, edit.startMs, edit.endMs, accent) { s, e, done ->
            if (trimBefore == null) trimBefore = edit
            edit = edit.copy(startMs = s, endMs = e)
            showTimes()
            // show the end being moved (its last second and a half), or the start
            player?.seekTo(if (s != lastStart) s else max(s, e - 1500))
            lastStart = s
            if (done) {
                val now = edit
                edit = trimBefore ?: now
                trimBefore = null
                // after the touch is over: the change redraws the panel, this bar included
                panel.post { change(now) }
            }
        }
        lastStart = edit.startMs
        panelTick = { pos -> bar.position = pos }
        panel.addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(64)))
        bar.loadFrames(path)
        panel.addView(text(getString(R.string.pg_v_trim_hint), 0.82f, MUTED).apply { setPadding(dp(4), dp(8), dp(4), dp(4)) })
    }

    private var trimBefore: VideoEdit? = null
    private var lastStart = 0L

    // ---------------------------------------------------------------------------------------------- turn, sound

    private fun turnPanel() {
        panel.addView(row(
            pill(getString(R.string.pg_turn_left), false, R.drawable.pg_ic_turn_left) { change(edit.copy(turns = (edit.turns + 3) % 4, texts = emptyList())) },
            pill(getString(R.string.pg_turn_right), false, R.drawable.pg_ic_rotate) { change(edit.copy(turns = (edit.turns + 1) % 4, texts = emptyList())) },
        ))
        panel.addView(text(getString(if (edit.texts.isEmpty()) R.string.pg_v_turn_hint else R.string.pg_v_turn_text), 0.85f, MUTED).apply { setPadding(dp(4), dp(12), dp(4), dp(4)) })
    }

    private fun soundPanel() {
        if (!hasAudio) {
            panel.addView(text(getString(R.string.pg_v_no_sound), 0.9f, MUTED).apply { setPadding(dp(4), dp(4), dp(4), dp(4)) })
            return
        }
        panel.addView(row(
            pill(getString(R.string.pg_v_keep_sound), !edit.mute, R.drawable.pg_ic_sound) { change(edit.copy(mute = false)) },
            pill(getString(R.string.pg_v_mute), edit.mute, R.drawable.pg_ic_mute) { change(edit.copy(mute = true)) },
        ))
        panel.addView(text(getString(R.string.pg_v_mute_hint), 0.85f, MUTED).apply { setPadding(dp(4), dp(12), dp(4), dp(4)) })
    }

    // ---------------------------------------------------------------------------------------------- frame

    private fun framePanel() {
        val at = text("", 0.95f, INK, bold = true).apply { setPadding(dp(4), 0, dp(4), dp(4)) }
        val seek = SeekBar(this).apply {
            max = max(1, durationMs.toInt())
            progress = (player?.currentPosition ?: 0L).toInt()
            contentDescription = getString(R.string.pg_v_frame_at)
            progressTintList = ColorStateList.valueOf(accent)
            thumbTintList = ColorStateList.valueOf(accent)
            setPadding(dp(16), dp(10), dp(16), dp(10))
        }
        at.text = getString(R.string.pg_v_frame_time, VideoEdit.time(seek.progress.toLong()))
        seek.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(s: SeekBar, p: Int, fromUser: Boolean) {
                at.text = getString(R.string.pg_v_frame_time, VideoEdit.time(p.toLong()))
                ViewCompat.setStateDescription(s, VideoEdit.time(p.toLong()))
                if (fromUser) player?.seekTo(p.toLong())
            }

            override fun onStartTrackingTouch(s: SeekBar) {
                player?.pause()
            }

            override fun onStopTrackingTouch(s: SeekBar) {}
        })
        panelTick = { pos -> if (player?.isPlaying == true) seek.progress = pos.toInt() }
        panel.addView(at)
        panel.addView(seek, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)))
        panel.addView(pill(getString(R.string.pg_v_save_frame), true, R.drawable.pg_ic_frame) { saveFrame(player?.currentPosition ?: 0L) })
        panel.addView(text(getString(R.string.pg_v_frame_hint), 0.82f, MUTED).apply { setPadding(dp(4), dp(10), dp(4), dp(4)) })
    }

    /** The picture at [ms], full size, saved as a photo beside the video (with the turn and text, as it will look). */
    private fun saveFrame(ms: Long) {
        player?.pause()
        toast(org.fossify.commons.R.string.saving)
        val e = edit
        ensureBackgroundThread {
            val r = MediaMetadataRetriever()
            val saved = try {
                r.setDataSource(path)
                var b = r.getFrameAtTime(ms * 1000, MediaMetadataRetriever.OPTION_CLOSEST) ?: throw IllegalStateException("no frame")
                if (e.turns != 0) b = Bitmap.createBitmap(b, 0, 0, b.width, b.height, android.graphics.Matrix().apply { postRotate(90f * e.turns) }, true)
                if (!b.isMutable) b = b.copy(Bitmap.Config.ARGB_8888, true)
                Render.marks(b, e.texts)
                val name = File(path).nameWithoutExtension + "_" + VideoEdit.time(ms).replace(":", ".") + ".jpg"
                val bytes = java.io.ByteArrayOutputStream().also { b.compress(Bitmap.CompressFormat.JPEG, 95, it) }.toByteArray()
                val dir = File(path).parentFile
                val beside = dir?.takeIf { it.canWrite() }?.let { d ->
                    var f = File(d, name)
                    var n = 2
                    while (f.exists()) f = File(d, name.substringBeforeLast('.') + " ($n).jpg").also { n++ }
                    try {
                        f.writeBytes(bytes)
                        android.media.MediaScannerConnection.scanFile(this, arrayOf(f.path), arrayOf("image/jpeg"), null)
                        f.path
                    } catch (_: Exception) {
                        f.delete()
                        null
                    }
                }
                beside ?: Saver.save(this, bytes.inputStream(), name, getString(R.string.pg_edited_album))
            } catch (_: Exception) {
                null
            } finally {
                try {
                    r.release()
                } catch (_: Exception) {
                }
            }
            runOnUiThread { toast(if (saved != null) R.string.pg_v_frame_saved else R.string.pg_edit_failed) }
        }
    }

    // ---------------------------------------------------------------------------------------------- text

    private fun newText(at: PointF = PointF(0.5f, 0.82f)) {
        finishText()
        textBefore = edit
        edit = edit.copy(texts = edit.texts + Mark("text", textColour, 0.012f, listOf(at), getString(R.string.pg_text_new), textFont, textStyle))
        editing = edit.texts.size - 1
        textOverlay.invalidate()
        focusText = true
        drawPanel()
    }

    private var focusText = false

    private fun editText(f: (Mark) -> Mark) {
        val i = editing
        if (i !in edit.texts.indices) return
        if (textBefore == null) textBefore = edit
        edit = edit.copy(texts = edit.texts.mapIndexed { j, m -> if (j == i) f(m) else m })
        textOverlay.invalidate()
    }

    private fun finishText() {
        val i = editing
        editing = -1
        if (i in edit.texts.indices && edit.texts[i].text.isBlank()) edit = edit.copy(texts = edit.texts.filterIndexed { j, _ -> j != i })
        val b = textBefore ?: return
        textBefore = null
        if (b != edit) undo.add(b)
        textOverlay.invalidate()
        if (::undoBtn.isInitialized) updateUndo()
        PlentyUi.hideKeyboard(panel)
    }

    private fun textPanel() {
        val m = edit.texts.getOrNull(editing)
        if (m == null) {
            panel.addView(text(getString(R.string.pg_v_text_tap), 0.9f, MUTED).apply { setPadding(dp(4), dp(4), dp(4), dp(10)) })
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
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_DONE
            contentDescription = getString(R.string.pg_text_hint)
            background = PlentyUi.rounded(this@PlentyVideoEditActivity, CHIP, 14)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            minHeight = dp(48)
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
            if (i in edit.texts.indices) {
                val b = textBefore ?: edit
                textBefore = null
                edit = edit.copy(texts = edit.texts.filterIndexed { j, _ -> j != i })
                if (b != edit) undo.add(b)
            }
            PlentyUi.hideKeyboard(panel)
            textOverlay.invalidate()
            updateUndo()
            drawPanel()
        })
        top.addView(iconBtn(R.drawable.pg_ic_check, getString(R.string.pg_text_done)) {
            finishText()
            drawPanel()
        })
        panel.addView(top)
        panel.addView(row(*PlentyEditActivity.FONTS.map { f ->
            pill(fontName(f), f == m.font) {
                textFont = f
                editText { it.copy(font = f) }
                drawPanel()
            }.apply { typeface = Render.typeface(f) }
        }.toTypedArray()).apply { setPadding(0, dp(10), 0, 0) })
        panel.addView(row(*PlentyEditActivity.TEXT_STYLES.map { s ->
            pill(styleName(s), s == m.style) {
                textStyle = s
                editText { it.copy(style = s) }
                drawPanel()
            }
        }.toTypedArray()).apply { setPadding(0, dp(8), 0, 0) })
        panel.addView(row(*(PlentyEditActivity.COLOURS.map { c ->
            View(this).apply {
                background = PlentyUi.rounded(this@PlentyVideoEditActivity, c, 18, stroke = if (c == m.colour) accent else 0xFF59616B.toInt())
                layoutParams = LinearLayout.LayoutParams(dp(36), dp(36)).apply { setMargins(dp(2), dp(4), dp(8), dp(4)) }
                contentDescription = getString(R.string.pg_colour)
                selectedState(this, c == m.colour)
                isClickable = true
                isFocusable = true
                setOnClickListener {
                    textColour = c
                    editText { it.copy(colour = c) }
                    drawPanel()
                }
            }
        }).toTypedArray()).apply { setPadding(0, dp(8), 0, 0) })
        if (focusText) {
            focusText = false
            field.requestFocus()
            field.selectAll()
            field.post { (getSystemService(INPUT_METHOD_SERVICE) as? android.view.inputmethod.InputMethodManager)?.showSoftInput(field, 0) }
        }
    }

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

    /** The text over the video, as it will be saved. In Text, drag it to move it and tap it to change it. */
    inner class TextOverlayView(c: Context) : View(c) {
        var editable = false
        private var dragFrom: PointF? = null
        private var startAt: PointF? = null
        private var down: PointF? = null
        private val outline = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            style = Paint.Style.STROKE
            strokeWidth = PlentyUi.dp(c, 2).toFloat()
            color = 0xFFFFFFFF.toInt()
            pathEffect = android.graphics.DashPathEffect(floatArrayOf(PlentyUi.dp(c, 6).toFloat(), PlentyUi.dp(c, 4).toFloat()), 0f)
        }

        override fun onDraw(canvas: Canvas) {
            for (m in edit.texts) Render.draw(canvas, null, m, width.toFloat(), height.toFloat())
            if (editable) edit.texts.getOrNull(editing)?.let { m ->
                val b = Render.textBounds(m, width.toFloat(), height.toFloat())
                b.inset(-PlentyUi.dp(context, 6).toFloat(), -PlentyUi.dp(context, 6).toFloat())
                canvas.drawRoundRect(b, 12f, 12f, outline)
            }
        }

        @SuppressLint("ClickableViewAccessibility")
        override fun onTouchEvent(e: MotionEvent): Boolean {
            if (!editable || width == 0) return false
            val p = PointF((e.x / width).coerceIn(0f, 1f), (e.y / height).coerceIn(0f, 1f))
            when (e.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    down = p
                    val hit = edit.texts.indexOfLast { Render.touches(it, p, 0f, width.toFloat(), height.toFloat()) }
                    if (hit >= 0) {
                        if (hit != editing) {
                            finishText()
                            editing = hit
                            textBefore = edit
                            drawPanel()
                        }
                        dragFrom = p
                        startAt = edit.texts[hit].points.first()
                    } else dragFrom = null
                }
                MotionEvent.ACTION_MOVE -> {
                    val from = dragFrom ?: return true
                    val o = startAt ?: return true
                    editText { it.copy(points = listOf(PointF((o.x + p.x - from.x).coerceIn(0f, 1f), (o.y + p.y - from.y).coerceIn(0f, 1f)))) }
                }
                MotionEvent.ACTION_UP -> {
                    val d = down
                    if (dragFrom == null && d != null && abs(d.x - p.x) + abs(d.y - p.y) < 0.03f) {
                        if (editing >= 0) {
                            finishText()
                            drawPanel()
                        } else newText(p)
                    }
                    dragFrom = null
                }
            }
            invalidate()
            return true
        }
    }

    // ---------------------------------------------------------------------------------------------- saving

    private fun leave() {
        finishText()
        if (edit.isEmpty(durationMs)) {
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
        finishText()
        if (edit.isEmpty(durationMs)) {
            finish()
            return
        }
        player?.pause()
        val bar = android.widget.ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
            max = 100
            isIndeterminate = false
            progressTintList = ColorStateList.valueOf(accent)
        }
        val label = PlentyUi.text(this, getString(R.string.pg_v_saving, 0))
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(12), dp(24), dp(4))
            addView(label)
            addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(32)))
        }
        val e = edit
        val dialog = PlentyAlertBuilder(this).setTitle(R.string.pg_v_saving_title).setView(box).setCancelable(false)
            .setNegativeButton(org.fossify.commons.R.string.cancel) { _, _ -> exporting?.cancel() }
            .show()
        // the text is drawn at the video's own size, once, as a picture laid over every frame
        val textLayer = if (e.texts.isEmpty() || videoW <= 0) null else {
            val turned = e.turns % 2 == 1
            val w = if (turned) videoH else videoW
            val h = if (turned) videoW else videoH
            // the same size as the frames (the overlay is laid on at its own size); very big videos are rare
            val s = min(1f, 4096f / max(w, h))
            Bitmap.createBitmap(max(2, (w * s).toInt()), max(2, (h * s).toInt()), Bitmap.Config.ARGB_8888).also { Render.marks(it, e.texts) }
        }
        exporting = VideoExport(this, path, e, textLayer, onProgress = { pct ->
            runOnUiThread {
                bar.progress = pct
                label.text = getString(R.string.pg_v_saving, pct)
            }
        }, onDone = { savedTo, problem ->
            runOnUiThread {
                exporting = null
                try {
                    dialog?.dismiss()
                } catch (_: Exception) {
                }
                if (savedTo != null) {
                    toast(R.string.pg_v_saved)
                    setResult(RESULT_OK)
                    finish()
                } else if (problem != null) {
                    PlentyDialogs.show(this, getString(R.string.pg_edit_failed), problem, getString(org.fossify.commons.R.string.ok), {})
                }
            }
        }).also { it.start() }
    }
}

/** A video edit: the part kept, quarter turns, sound off, and text on it. Times are in milliseconds. */
data class VideoEdit(
    val startMs: Long = 0,
    val endMs: Long = 0,
    val turns: Int = 0,
    val mute: Boolean = false,
    val texts: List<Mark> = emptyList(),
) {
    /** Nothing to save: the whole video, as it was. */
    fun isEmpty(durationMs: Long) = startMs <= 0 && (endMs <= 0 || endMs >= durationMs - 20) && turns % 4 == 0 && !mute && texts.isEmpty()

    /** Is it only cut (nothing to draw or turn), so it can be copied without encoding it again? */
    val onlyCut get() = turns % 4 == 0 && texts.isEmpty()

    companion object {
        /** 0:07, 1:23, 1:02:03 (and tenths under ten seconds: 0:04.5). */
        fun time(ms: Long): String {
            val t = max(0L, ms)
            val s = t / 1000
            return when {
                s >= 3600 -> "%d:%02d:%02d".format(s / 3600, s / 60 % 60, s % 60)
                s < 10 -> "0:%02d.%d".format(s, t % 1000 / 100)
                else -> "%d:%02d".format(s / 60, s % 60)
            }
        }

        /** A start and end kept in order, inside the video, at least [minMs] apart. */
        fun clampRange(start: Long, end: Long, duration: Long, minMs: Long = 500): Pair<Long, Long> {
            val d = max(0L, duration)
            val gap = min(minMs, d)
            val s = start.coerceIn(0L, max(0L, d - gap))
            val e = end.coerceIn(s + gap, max(s + gap, d))
            return s to e
        }
    }
}

/**
 * The trim bar: the video's frames along it, a handle at each end to drag, the parts left out shaded, and a line
 * where it's playing. Each handle can be moved with a screen reader too (it reads out its time).
 */
@SuppressLint("ViewConstructor")
class RangeBar(
    context: Context,
    private val duration: Long,
    start: Long,
    end: Long,
    private val accent: Int,
    private val onChange: (Long, Long, Boolean) -> Unit,
) : View(context) {
    var startMs = start
    var endMs = if (end > 0) end else duration
    var position = 0L
        set(v) {
            field = v
            invalidate()
        }
    private val frames = ArrayList<Bitmap>()
    private var dragging = 0
    private val handleW = PlentyUi.dp(context, 14).toFloat()
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)

    init {
        contentDescription = context.getString(R.string.pg_v_trim)
        isFocusable = true
    }

    fun loadFrames(path: String) {
        ensureBackgroundThread {
            val r = MediaMetadataRetriever()
            try {
                r.setDataSource(path)
                val n = 8
                for (i in 0 until n) {
                    val t = duration * (i + 0.5) / n
                    val f = if (android.os.Build.VERSION.SDK_INT >= 27) r.getScaledFrameAtTime((t * 1000).toLong(), MediaMetadataRetriever.OPTION_CLOSEST_SYNC, 160, 160)
                    else r.getFrameAtTime((t * 1000).toLong(), MediaMetadataRetriever.OPTION_CLOSEST_SYNC)
                    if (f != null) post {
                        frames.add(f)
                        invalidate()
                    }
                }
            } catch (_: Exception) {
            } finally {
                try {
                    r.release()
                } catch (_: Exception) {
                }
            }
        }
    }

    // the handles sit near the screen's edges: a drag there moves them, not Android's back gesture
    override fun onLayout(changed: Boolean, left: Int, top: Int, right: Int, bottom: Int) {
        super.onLayout(changed, left, top, right, bottom)
        ViewCompat.setSystemGestureExclusionRects(this, listOf(android.graphics.Rect(0, 0, width, height)))
    }

    private fun xOf(ms: Long) = handleW + (width - 2 * handleW) * (ms / max(1f, duration.toFloat()))
    private fun msOf(x: Float) = (((x - handleW) / max(1f, width - 2 * handleW)) * duration).toLong().coerceIn(0L, duration)

    override fun onDraw(canvas: Canvas) {
        val top = PlentyUi.dp(context, 6).toFloat()
        val bottom = height - top
        val left = handleW
        val right = width - handleW
        // the frames
        if (frames.isNotEmpty()) {
            val cell = (right - left) / 8f
            frames.forEachIndexed { i, f ->
                val dst = RectF(left + i * cell, top, left + (i + 1) * cell, bottom)
                val s = max(dst.width() / f.width, dst.height() / f.height)
                val sw = dst.width() / s
                val sh = dst.height() / s
                val src = android.graphics.Rect(((f.width - sw) / 2).toInt(), ((f.height - sh) / 2).toInt(), ((f.width + sw) / 2).toInt(), ((f.height + sh) / 2).toInt())
                canvas.drawBitmap(f, src, dst, null)
            }
        } else {
            paint.color = 0xFF2C323A.toInt()
            canvas.drawRect(left, top, right, bottom, paint)
        }
        val s = xOf(startMs)
        val e = xOf(endMs)
        paint.color = 0xB3000000.toInt()
        canvas.drawRect(left, top, s, bottom, paint)
        canvas.drawRect(e, top, right, bottom, paint)
        // the kept part's frame and handles
        paint.color = accent
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = PlentyUi.dp(context, 3).toFloat()
        canvas.drawRect(s, top, e, bottom, paint)
        paint.style = Paint.Style.FILL
        canvas.drawRoundRect(RectF(s - handleW, top, s, bottom), 8f, 8f, paint)
        canvas.drawRoundRect(RectF(e, top, e + handleW, bottom), 8f, 8f, paint)
        paint.color = Render.onColour(accent)
        val mid = (top + bottom) / 2
        canvas.drawRect(s - handleW / 2 - 2, mid - 12, s - handleW / 2 + 2, mid + 12, paint)
        canvas.drawRect(e + handleW / 2 - 2, mid - 12, e + handleW / 2 + 2, mid + 12, paint)
        // where it's playing
        if (position in startMs..endMs) {
            paint.color = 0xFFFFFFFF.toInt()
            val x = xOf(position)
            canvas.drawRect(x - 2, top - 4, x + 2, bottom + 4, paint)
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(ev: MotionEvent): Boolean {
        when (ev.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                parent?.requestDisallowInterceptTouchEvent(true)
                val ds = abs(ev.x - (xOf(startMs) - handleW / 2))
                val de = abs(ev.x - (xOf(endMs) + handleW / 2))
                dragging = if (ds <= de) 1 else 2
                move(ev.x, false)
            }
            MotionEvent.ACTION_MOVE -> move(ev.x, false)
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                move(ev.x, true)
                dragging = 0
            }
        }
        return true
    }

    private fun move(x: Float, done: Boolean) {
        val ms = msOf(if (dragging == 1) x + handleW / 2 else x - handleW / 2)
        val (s, e) = if (dragging == 1) VideoEdit.clampRange(ms, endMs, duration) else VideoEdit.clampRange(startMs, ms, duration).let { (a, b) -> a to b }
        startMs = s
        endMs = e
        invalidate()
        onChange(s, e, done)
    }

    // the handles for a screen reader: swipe up and down to move the start (and the end as the second step)
    override fun onInitializeAccessibilityNodeInfo(info: android.view.accessibility.AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = SeekBar::class.java.name
        info.text = context.getString(R.string.pg_v_trim_times, VideoEdit.time(startMs), VideoEdit.time(endMs), VideoEdit.time(endMs - startMs))
        info.addAction(android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD)
        info.addAction(android.view.accessibility.AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD)
    }

    override fun performAccessibilityAction(action: Int, arguments: Bundle?): Boolean {
        val step = max(500L, duration / 20)
        when (action) {
            android.view.accessibility.AccessibilityNodeInfo.ACTION_SCROLL_FORWARD -> {
                val (s, e) = VideoEdit.clampRange(startMs + step, endMs, duration)
                startMs = s; endMs = e
            }
            android.view.accessibility.AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD -> {
                val (s, e) = VideoEdit.clampRange(startMs, endMs - step, duration)
                startMs = s; endMs = e
            }
            else -> return super.performAccessibilityAction(action, arguments)
        }
        invalidate()
        onChange(startMs, endMs, true)
        announceForAccessibility(context.getString(R.string.pg_v_trim_times, VideoEdit.time(startMs), VideoEdit.time(endMs), VideoEdit.time(endMs - startMs)))
        return true
    }
}
