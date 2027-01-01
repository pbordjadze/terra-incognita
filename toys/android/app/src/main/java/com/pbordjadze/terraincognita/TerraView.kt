// The toy's surface (toy-kit's one frame core, through TerraNative): a SurfaceView the Rust library draws on with
// Vulkan (or OpenGL ES where a phone's Vulkan refuses), a frame at each vsync (Choreographer), fingers in points
// (dp), the senses the toy asks for and no others, and its haptics in the phone's own primitives. The chrome it
// reads each frame goes to `onChrome`, for Screen.kt to draw.
package com.pbordjadze.terraincognita

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Configuration
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import android.view.Choreographer
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

@SuppressLint("ViewConstructor")
class TerraView(context: Context, private val onChrome: (Chrome) -> Unit) :
    SurfaceView(context), SurfaceHolder.Callback, Choreographer.FrameCallback, SensorEventListener {

    var handle = 0L
        private set
    private var drawing = false
    private var newSurface = false
    private var chrome: Chrome? = null
    private val touchIds = HashMap<Int, Long>()
    private var nextTouchId = 1L
    private val sensors = context.getSystemService(SensorManager::class.java)
    private var sensing: Chrome.Senses? = null
    private val gravity = DoubleArray(3) { Double.NaN }
    private val field = DoubleArray(3) { Double.NaN }
    private var heading = Double.NaN
    private val rotation = FloatArray(9)
    private val remapped = FloatArray(9)
    private val orientation = FloatArray(3)
    /** Told whether Terra started (false: it could not on this phone, the log says why), so the frame says so
     * instead of black, and takes the words away when a later try (a new surface) starts it. */
    var onStarted: ((Boolean) -> Unit)? = null
    /** A toy to open once Terra has started (an intent's `toy` extra). */
    var openAtStart: String? = null
    /** Whether TalkBack runs (only then does the chrome carry the toy's buttons); told again once started. */
    var reader = false
        set(on) {
            field = on
            tell(Say.reader(on))
        }

    init {
        holder.addCallback(this)
        isFocusable = true
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private val density get() = resources.displayMetrics.density.toDouble()

    override fun surfaceCreated(holder: SurfaceHolder) {
        newSurface = true
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        size = width to height
        // (a new surface asks the screen's own rate until told: tell it again)
        chrome?.let { pace(it.calm) }
        when {
            handle == 0L -> {
                start(holder, width, height)
                return
            }
            newSurface -> TerraNative.surface(handle, holder.surface, width, height, density)
            else -> TerraNative.resize(handle, width, height, density)
        }
        newSurface = false
        if (handle != 0L && !drawing) {
            drawing = true
            Choreographer.getInstance().postFrameCallback(this)
        }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        drawing = false
        Choreographer.getInstance().removeFrameCallback(this)
    }

    /** The surface's size in pixels, as last told. */
    private var size = 0 to 0
    private var unpacking = false

    /** Terra's data unpacked off the main thread (the first launch of a version copies it out of the APK), then
     * Terra started on the surface as it is by then. */
    private fun start(holder: SurfaceHolder, width: Int, height: Int) {
        if (unpacking) return
        Data.ready(context)?.let {
            begin(it, holder.surface, width, height)
            return
        }
        unpacking = true
        Thread {
            // (storage full or the APK unreadable: Terra doesn't start, as when the library can't, and says so)
            val data = try {
                Data.unpack(context)
            } catch (e: java.io.IOException) {
                android.util.Log.e("Terra", "the data did not unpack", e)
                null
            }
            post {
                unpacking = false
                when {
                    data == null -> onStarted?.invoke(false)
                    handle == 0L && holder.surface.isValid -> begin(data, holder.surface, size.first, size.second)
                }
            }
        }.start()
    }

    private fun begin(data: File, surface: Surface, width: Int, height: Int) {
        val store = File(context.filesDir, "toy.json").path
        val log = File(context.filesDir, "toy-log.txt").path
        handle = TerraNative.start(surface, width, height, density, data.path, store, log)
        onStarted?.invoke(handle != 0L)
        if (handle == 0L) return
        // the mark and the way back are this frame's own controls: the kit draws neither
        TerraNative.send(handle, Say.frame())
        settingsChanged()
        if (reader) tell(Say.reader(true))
        watchHeat()
        openAtStart?.let { TerraNative.openToy(handle, it) }
        newSurface = false
        drawing = true
        Choreographer.getInstance().postFrameCallback(this)
    }

    /** Dark mode, the system's "Remove animations" and the font size (capped as the toy's words are), told to the toy. */
    fun settingsChanged() {
        if (handle == 0L) return
        val night = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
        val still = Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
        TerraNative.settings(handle, night, still)
        TerraNative.send(handle, Say.text(resources.configuration.fontScale.coerceAtMost(LARGEST_WORDS)))
    }

    override fun onConfigurationChanged(newConfig: Configuration?) {
        super.onConfigurationChanged(newConfig)
        settingsChanged()
        // (a density change alone brings no surfaceChanged)
        if (handle != 0L && size.first > 0) TerraNative.resize(handle, size.first, size.second, density)
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!drawing || handle == 0L) return
        TerraNative.frame(handle, frameTimeNanos / 1e9)
        TerraNative.chrome(handle)?.let { json ->
            runCatching { Chrome.parse(json) }.onSuccess { c ->
                if (c.senses != chrome?.senses) sense(c.senses)
                if (c.calm != chrome?.calm) pace(c.calm)
                chrome = c
                onChrome(c)
            }.onFailure { android.util.Log.w("terra", "chrome: $it") }
        }
        TerraNative.events(handle)?.let(::events)
        Choreographer.getInstance().postFrameCallback(this)
    }

    /** At most 60 frames a second while the toy is calm (toy-kit's `Toy::calm`: the bare Earth's slow turn reads
     *  the same at 60 on a 90 or 120 Hz screen, at a fraction of the GPU's work); else the screen's own rate. */
    private fun pace(calm: Boolean) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return
        val s = holder.surface
        if (s.isValid) s.setFrameRate(if (calm) 60f else 0f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT)
    }

    private var heatWatched = false

    /** The phone's heat (Android 10 on), told to the kit as iOS's four steps (`In::Heat`): each visit keeps its
     * hottest. None, light and moderate throttling, severe, and critical or worse. */
    private fun watchHeat() {
        if (heatWatched || Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return
        val pm = context.getSystemService(Context.POWER_SERVICE) as? PowerManager ?: return
        heatWatched = true
        val say = { s: Int -> tell(Say.heat(if (s <= 0) 0 else if (s <= 2) 1 else if (s == 3) 2 else 3)) }
        say(pm.currentThermalStatus)
        pm.addThermalStatusListener(context.mainExecutor) { say(it) }
    }

    /** What the reader did in the frame's controls (Say's JSON). */
    fun tell(json: String) {
        if (handle != 0L) TerraNative.send(handle, json)
    }

    /** The app went away (its state kept, its sound and senses paused) or came back. */
    fun away(away: Boolean) {
        if (handle == 0L) return
        TerraNative.away(handle, away)
        // (the time in a toy ends as the app goes: its visit goes out now, not at a next frame that may never come)
        if (away) TerraNative.events(handle)?.let(::events)
        if (away) sensors?.unregisterListener(this) else chrome?.senses?.let { sensing = null; sense(it) }
    }

    /** The socket to friends playing together (Together.kt). */
    val socket = Socket(this)

    fun release() {
        socket.close()
        sensors?.unregisterListener(this)
        if (handle != 0L) TerraNative.free(handle)
        handle = 0L
    }

    // fingers

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(e: MotionEvent): Boolean {
        if (handle == 0L) return false
        val t = e.eventTime / 1000.0
        fun send(i: Int, phase: Int) {
            val pid = e.getPointerId(i)
            val id = touchIds.getOrPut(pid) { nextTouchId++ }
            TerraNative.pointer(handle, id, phase, e.getX(i) / density, e.getY(i) / density, t)
            if (phase >= 2) touchIds.remove(pid)
        }
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> send(e.actionIndex, 0)
            MotionEvent.ACTION_MOVE -> for (i in 0 until e.pointerCount) send(i, 1)
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> send(e.actionIndex, 2)
            MotionEvent.ACTION_CANCEL -> for (i in 0 until e.pointerCount) send(i, 3)
        }
        return true
    }

    // what the toy asks of the frame

    private fun events(json: String) {
        val list = runCatching { JSONArray(json) }.getOrNull() ?: return
        // (the visits and notes of one frame go in one send: Visits.send)
        val rows = ArrayList<JSONObject>()
        for (i in 0 until list.length()) {
            val e = list.getJSONObject(i)
            when (e.optString("event")) {
                "haptic" -> Haptics.play(this, e.optString("haptic", "tick"))
                // (Terra holds no toy that asks for a file: Screw's song is the iPhone's alone for now)
                "file" -> android.util.Log.i("terra", "a file was asked for; not on Android yet")
                "visit", "note" -> e.optJSONObject(e.optString("event"))?.let { rows.add(it) }
                "together" -> e.optJSONObject("together")?.let { socket.op(it) }
                "share" -> Gift.share(context, e.optString("url"), e.optString("words"))
            }
        }
        if (rows.isNotEmpty()) Visits.send(context, rows)
    }

    // the senses: only those the toy asks for (the chrome's `senses`), for the battery

    private fun sense(want: Chrome.Senses) {
        if (want == sensing) return
        sensing = want
        val sm = sensors ?: return
        sm.unregisterListener(this)
        gravity.fill(Double.NaN); field.fill(Double.NaN); heading = Double.NaN
        val rate = SensorManager.SENSOR_DELAY_GAME
        if (want.shake) sm.getDefaultSensor(Sensor.TYPE_LINEAR_ACCELERATION)?.let { sm.registerListener(this, it, rate) }
        if (want.gravity) sm.getDefaultSensor(Sensor.TYPE_GRAVITY)?.let { sm.registerListener(this, it, rate) }
        if (want.field) sm.getDefaultSensor(Sensor.TYPE_MAGNETIC_FIELD)?.let { sm.registerListener(this, it, rate) }
        if (want.heading) sm.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR)?.let { sm.registerListener(this, it, rate) }
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {}

    /** Android's sensor axes are Core Motion's, but its accelerations point the other way: turned to the kit's
     * (the iPhone's), in g, and turned with the screen when it is (landscape), as main.swift does. */
    override fun onSensorChanged(e: SensorEvent) {
        if (handle == 0L) return
        val g = SensorManager.GRAVITY_EARTH.toDouble()
        val v = e.values
        when (e.sensor.type) {
            Sensor.TYPE_LINEAR_ACCELERATION -> {
                TerraNative.motion(handle, -v[0] / g, -v[1] / g, -v[2] / g, e.timestamp / 1e9)
                return
            }
            Sensor.TYPE_GRAVITY -> for (i in 0..2) gravity[i] = -v[i] / g
            Sensor.TYPE_MAGNETIC_FIELD -> {
                val known = e.accuracy != SensorManager.SENSOR_STATUS_UNRELIABLE
                for (i in 0..2) field[i] = if (known) v[i].toDouble() else Double.NaN
            }
            Sensor.TYPE_ROTATION_VECTOR -> {
                SensorManager.getRotationMatrixFromVector(rotation, v)
                // held upright the top's azimuth breaks down (pitch near 90°): there, the way the back faces
                if (Math.abs(rotation[8]) < 0.5f) {
                    SensorManager.remapCoordinateSystem(rotation, SensorManager.AXIS_X, SensorManager.AXIS_Z, remapped)
                    SensorManager.getOrientation(remapped, orientation)
                } else {
                    SensorManager.getOrientation(rotation, orientation)
                }
                heading = Math.toDegrees(orientation[0].toDouble())
            }
        }
        val turn = when (screenRotation()) {
            Surface.ROTATION_90 -> 90.0
            Surface.ROTATION_270 -> -90.0
            Surface.ROTATION_180 -> 180.0
            else -> 0.0
        }
        val c = Math.cos(Math.toRadians(turn))
        val s = Math.sin(Math.toRadians(turn))
        val h = if (heading.isNaN()) Double.NaN else ((heading + turn) % 360 + 360) % 360
        TerraNative.sense(
            handle,
            gravity[0] * c - gravity[1] * s, gravity[0] * s + gravity[1] * c, gravity[2],
            field[0] * c - field[1] * s, field[0] * s + field[1] * c, field[2],
            h,
        )
    }

    @Suppress("DEPRECATION")
    private fun screenRotation(): Int =
        if (Build.VERSION.SDK_INT >= 30) display?.rotation ?: 0
        else (context.getSystemService(Context.WINDOW_SERVICE) as android.view.WindowManager).defaultDisplay.rotation
}

/** The kit's haptic intents in the phone's own: composed primitives where its vibrator has them (Pixels, Samsung's
 * newer phones: a crisp tick, a low thud), else the system's plain feedback. */
object Haptics {
    fun play(view: View, kind: String) {
        if (Build.VERSION.SDK_INT >= 31 && composed(view, kind)) return
        val constant = when (kind) {
            "soft" -> HapticFeedbackConstants.KEYBOARD_TAP
            "firm" -> HapticFeedbackConstants.VIRTUAL_KEY
            "thud" -> HapticFeedbackConstants.LONG_PRESS
            else -> HapticFeedbackConstants.CLOCK_TICK
        }
        view.performHapticFeedback(constant)
    }

    @androidx.annotation.RequiresApi(31)
    private fun composed(view: View, kind: String): Boolean {
        val vm = view.context.getSystemService(android.os.VibratorManager::class.java) ?: return false
        val vibrator = vm.defaultVibrator
        val (primitive, scale) = when (kind) {
            "soft" -> android.os.VibrationEffect.Composition.PRIMITIVE_TICK to 0.6f
            "firm" -> android.os.VibrationEffect.Composition.PRIMITIVE_CLICK to 1.0f
            "thud" -> android.os.VibrationEffect.Composition.PRIMITIVE_THUD to 1.0f
            else -> android.os.VibrationEffect.Composition.PRIMITIVE_LOW_TICK to 0.8f
        }
        if (!vibrator.areAllPrimitivesSupported(primitive)) return false
        vibrator.vibrate(android.os.VibrationEffect.startComposition().addPrimitive(primitive, scale).compose())
        return true
    }
}
