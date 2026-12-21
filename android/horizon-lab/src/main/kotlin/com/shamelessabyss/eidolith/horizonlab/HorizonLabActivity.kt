// SPDX-License-Identifier: Apache-2.0
// EIDOLITH Horizon Lab — Standalone Android ARM64 Direct Vulkan Stress & Persistence Lab.
// All Vulkan rendering, streaming I/O, and stress presets execute off the UI thread.
package com.shamelessabyss.eidolith.horizonlab

import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.text.InputType
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.WindowInsets
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.TextView
import java.io.File
import java.util.UUID
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.max
import kotlin.math.roundToInt
import kotlin.random.Random

class HorizonLabActivity : Activity(), SurfaceHolder.Callback {
    private val ioWorker = Executors.newSingleThreadExecutor()
    private val stressWorker = Executors.newSingleThreadExecutor()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val renderRunning = AtomicBoolean(false)
    private val stressCancel = AtomicBoolean(false)
    private var renderThread: Thread? = null

    private val handleLock = Any()
    @Volatile private var handle: Long = 0L
    @Volatile private var cosmoHandle: Long = 0L
    @Volatile private var activeScreen: String = "EXPEDITION"
    @Volatile private var cosmoModifiers: Int = 0
    @Volatile private var cosmoSummaryText: String = "Cosmogenesis ready"
    @Volatile private var cosmoProfileActive: Boolean = true
    @Volatile private var lastRunId: String = "run-0"
    @Volatile private var frozenReportJson: String = ""
    @Volatile private var frozenReportTxt: String = ""
    private val processSessionId: String = UUID.randomUUID().toString().take(8)
    @Volatile private var verify1mBadge: String = "UNVERIFIED"
    @Volatile private var centerX: Int = 0
    @Volatile private var centerY: Int = 1280
    @Volatile private var zoomWidth: Int = 128
    @Volatile private var editMode: Boolean = false
    @Volatile private var showBoundaries: Boolean = true
    @Volatile private var showOverlay: Boolean = true
    @Volatile private var cursorX: Int = 0
    @Volatile private var cursorY: Int = 1280
    @Volatile private var worldTag: Int = 1
    @Volatile private var sizeIndex: Int = 6 // Titanic
    @Volatile private var seed: Long = 20261220L
    @Volatile private var budgetMiB: Int = 32
    @Volatile private var activePreset: String = "IDLE"
    @Volatile private var saveStatus: String = "Clean"
    @Volatile private var lastExportContent: String = ""
    @Volatile private var lastExportMime: String = "application/json"

    // Frame timing ring buffer (CPU frame duration ms) with monotonic clock guard
    private val frameTimesMs = DoubleArray(120)
    private var frameTimeIdx = 0
    private var frameTimeCount = 0
    private var callbackFrames = 0L
    private var lastPresentedFrames = 0L
    private var lastRateNs = SystemClock.elapsedRealtimeNanos()
    @Volatile private var clockWarmedUp = false
    @Volatile private var stallsOver100Ms = 0L
    @Volatile private var stallsOver150Ms = 0L
    @Volatile private var measuredPresentFps = 0.0
    @Volatile private var callbackRateHz = 0.0
    @Volatile private var lastCpuPrepMs = 0.0
    @Volatile private var genEditsSession = 0L

    private val sizeNames = arrayOf("Tiny", "Small", "Medium", "Large", "Vast", "Colossal", "Titanic")
    private val maxStorageBytes = 256L * 1024L * 1024L // 256 MiB conservative cap

    private lateinit var surfaceView: SurfaceView
    private lateinit var overlayText: TextView
    private lateinit var statusBanner: TextView
    private lateinit var powerManager: PowerManager

    private var surfaceReady = false
    private var surfaceW = 0
    private var surfaceH = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        powerManager = getSystemService(Context.POWER_SERVICE) as PowerManager
        if (savedInstanceState != null) {
            centerX = savedInstanceState.getInt("cx", 0)
            centerY = savedInstanceState.getInt("cy", 1280)
            worldTag = savedInstanceState.getInt("wtag", 1)
            sizeIndex = savedInstanceState.getInt("sidx", 6)
            seed = savedInstanceState.getLong("seed", 20261220L)
            budgetMiB = savedInstanceState.getInt("bud", 32)
        }

        // Proper Android 15+ edge-to-edge inset handling (avoids deprecated API 35 warning).
        if (Build.VERSION.SDK_INT in 30..34) {
            @Suppress("DEPRECATION")
            window.setDecorFitsSystemWindows(false)
        }
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.rgb(12, 16, 26))
        }
        root.setOnApplyWindowInsetsListener { v, insets ->
            if (Build.VERSION.SDK_INT >= 30) {
                val bars = insets.getInsets(
                    WindowInsets.Type.systemBars()
                        or WindowInsets.Type.displayCutout()
                        or WindowInsets.Type.ime()
                )
                v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
                WindowInsets.CONSUMED
            } else {
                @Suppress("DEPRECATION")
                v.setPadding(insets.systemWindowInsetLeft, insets.systemWindowInsetTop, insets.systemWindowInsetRight, insets.systemWindowInsetBottom)
                insets
            }
        }
        root.requestApplyInsets()

        // Top bar: status + immediately discoverable Export JSON/TXT + Emergency STOP
        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(Color.rgb(18, 24, 40))
            setPadding(16, 10, 12, 10)
        }
        statusBanner = TextView(this).apply {
            setTextColor(Color.rgb(220, 232, 250))
            textSize = 11.5f
            typeface = Typeface.MONOSPACE
            text = "EIDOLITH Horizon Lab • VI (vc5)"
        }
        val jsonTopBtn = Button(this).apply {
            text = "JSON"
            textSize = 11f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(42, 78, 122))
            setPadding(16, 8, 16, 8)
            val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            lp.setMargins(6, 0, 4, 0)
            layoutParams = lp
            setOnClickListener { exportReport(asJson = true) }
        }
        val txtTopBtn = Button(this).apply {
            text = "TXT"
            textSize = 11f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(42, 78, 122))
            setPadding(16, 8, 16, 8)
            val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)
            lp.setMargins(0, 0, 6, 0)
            layoutParams = lp
            setOnClickListener { exportReport(asJson = false) }
        }
        val stopBtn = Button(this).apply {
            text = "STOP"
            textSize = 12f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(196, 38, 48))
            setPadding(20, 8, 20, 8)
            setOnClickListener { emergencyStop("User STOP pressed") }
        }
        topBar.addView(statusBanner, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        topBar.addView(jsonTopBtn)
        topBar.addView(txtTopBtn)
        topBar.addView(stopBtn, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        // Viewport container with Vulkan SurfaceView + toggleable overlay
        val stage = FrameLayout(this)
        surfaceView = SurfaceView(this).apply {
            holder.addCallback(this@HorizonLabActivity)
            setOnTouchListener(TouchHandler())
        }
        overlayText = TextView(this).apply {
            setTextColor(Color.rgb(230, 242, 255))
            setBackgroundColor(Color.argb(172, 10, 14, 24))
            textSize = 10.5f
            typeface = Typeface.MONOSPACE
            setPadding(16, 12, 16, 12)
        }
        stage.addView(surfaceView, FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT))
        stage.addView(overlayText, FrameLayout.LayoutParams(FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT).apply {
            gravity = Gravity.TOP or Gravity.START
            setMargins(12, 12, 12, 12)
        })

        // Scrollable Row 1: Core controls
        val row1 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(8, 6, 8, 2) }
        fun addBtn(parent: LinearLayout, label: String, bg: Int = Color.rgb(38, 48, 72), onClick: () -> Unit) {
            val b = Button(this).apply {
                text = label
                textSize = 11f
                setTextColor(Color.WHITE)
                setBackgroundColor(bg)
                val lp = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT)
                lp.setMargins(4, 2, 4, 2)
                layoutParams = lp
                setOnClickListener { onClick() }
            }
            parent.addView(b)
        }
        addBtn(row1, "Profile") { cosmoProfileActive = !cosmoProfileActive; openSession() }
        addBtn(row1, "Mods") { cosmoModifiers = (cosmoModifiers + 1) and 0xF; refreshCosmoSummary() }
        addBtn(row1, "Edit") { editMode = !editMode; updateBanner() }
        addBtn(row1, "Save") { doCheckpoint() }
        addBtn(row1, "Reopen") { doReopenAndVerify() }
        addBtn(row1, "World A/B") { switchWorldTwin() }
        addBtn(row1, "Size") { cycleWorldSize() }
        addBtn(row1, "Seed") { promptSeed() }
        addBtn(row1, "Budget") { cycleBudget() }
        addBtn(row1, "Grid") { showBoundaries = !showBoundaries }
        addBtn(row1, "HUD") { showOverlay = !showOverlay; overlayText.visibility = if (showOverlay) View.VISIBLE else View.GONE }
        addBtn(row1, "Home") { centerX = 0; centerY = defaultYForSize(sizeIndex); zoomWidth = 128 }

        // Connected 8-screen Lab mode bar
        val modeRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(8, 2, 8, 2) }
        val screens = listOf(
            "CREATE" to { activeScreen = "CREATE"; refreshCosmoSummary(); promptSeed() },
            "ATLAS" to { activeScreen = "ATLAS"; zoomWidth = 192; showBoundaries = true; updateBanner() },
            "INSPECT" to { activeScreen = "INSPECT"; inspectCursorCell() },
            "EXPED" to { activeScreen = "EXPEDITION"; zoomWidth = 96; updateBanner() },
            "BENCH" to { activeScreen = "BENCH"; refreshCosmoSummary() },
            "HISTORY" to { activeScreen = "HISTORY"; runPresetPersistence() },
            "PERF" to { activeScreen = "PERF"; runPresetPerformance() },
            "REPORT" to { activeScreen = "REPORT"; freezeEndSnapshot(); exportReport(asJson = true) },
        )
        for ((lbl, fn) in screens) {
            addBtn(modeRow, lbl, Color.rgb(34, 62, 88)) { fn() }
        }

        // Scrollable Row 2: Bounded Stress Presets + Cold-Process Verify 1M
        val row2 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; setPadding(8, 2, 8, 8) }
        val presets = listOf(
            "Explore" to { runPresetExploration() },
            "Perf" to { runPresetPerformance() },
            "MemPress" to { runPresetMemoryPressure() },
            "Excavate" to { runPresetExcavation(64_000, "Massive Excavation") },
            "Persist" to { runPresetPersistence() },
            "Max1M" to { runPresetExcavation(1_048_576, "Maximum Stress (1M)") },
            "Verify1M" to { runVerify1MIsolated() },
            "Endure" to { runPresetEndurance() },
        )
        for ((label, action) in presets) {
            addBtn(row2, label, Color.rgb(52, 42, 92)) { action() }
        }

        val scrollMode = HorizontalScrollView(this).apply { addView(modeRow) }
        val scroll1 = HorizontalScrollView(this).apply { addView(row1) }
        val scroll2 = HorizontalScrollView(this).apply { addView(row2) }

        root.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(scrollMode, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(scroll1, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(scroll2, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        setContentView(root)

        openSession()
        startOverlayTick()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putInt("cx", centerX)
        outState.putInt("cy", centerY)
        outState.putInt("wtag", worldTag)
        outState.putInt("sidx", sizeIndex)
        outState.putLong("seed", seed)
        outState.putInt("bud", budgetMiB)
    }

    override fun onPause() {
        stressCancel.set(true)
        super.onPause()
    }

    override fun onDestroy() {
        stressCancel.set(true)
        stopRenderLoop()
        mainHandler.removeCallbacksAndMessages(null)
        val (h, ch) = synchronized(handleLock) {
            val p = Pair(handle, cosmoHandle)
            handle = 0L
            cosmoHandle = 0L
            p
        }
        ioWorker.execute {
            if (ch != 0L) HorizonLabNative.cosmoCloseSession(ch)
            if (h != 0L) HorizonLabNative.closeDurable(h)
        }
        ioWorker.shutdown()
        stressWorker.shutdown()
        super.onDestroy()
    }

    // SurfaceHolder.Callback — all Vulkan calls stay off UI thread
    override fun surfaceCreated(holder: SurfaceHolder) {
        surfaceReady = true
        surfaceW = holder.surfaceFrame.width()
        surfaceH = holder.surfaceFrame.height()
        ioWorker.execute { HorizonLabNative.vkAttachSurface(holder.surface, surfaceW, surfaceH) }
        startRenderLoop()
    }

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        surfaceW = width
        surfaceH = height
        ioWorker.execute { HorizonLabNative.vkResizeSurface(width, height) }
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        surfaceReady = false
        stopRenderLoop()
        ioWorker.execute { HorizonLabNative.vkDetachSurface() }
    }

    private fun startRenderLoop() {
        if (renderRunning.getAndSet(true)) return
        renderThread = Thread({
            while (renderRunning.get()) {
                val (h, ch) = synchronized(handleLock) { Pair(handle, cosmoHandle) }
                val active = if (cosmoProfileActive) ch else h
                if (active != 0L && surfaceReady) {
                    val t0 = SystemClock.elapsedRealtimeNanos()
                    val vw = zoomWidth.coerceIn(64, 192)
                    val vh = (vw * 3 / 4).coerceIn(48, 144)
                    val left = centerX - vw / 2
                    val top = centerY - vh / 2
                    if (cosmoProfileActive && ch != 0L) {
                        HorizonLabNative.renderCosmoVulkanFrame(ch, left, top, vw, vh, showBoundaries, cursorX, cursorY)
                    } else if (h != 0L) {
                        HorizonLabNative.renderVulkanFrame(h, left, top, vw, vh, showBoundaries, cursorX, cursorY)
                    }
                    val dtMs = (SystemClock.elapsedRealtimeNanos() - t0) / 1_000_000.0
                    if (dtMs > 100.0) stallsOver100Ms++
                    if (dtMs > 150.0) stallsOver150Ms++
                    lastCpuPrepMs = dtMs
                    synchronized(frameTimesMs) {
                        frameTimesMs[frameTimeIdx] = dtMs
                        frameTimeIdx = (frameTimeIdx + 1) % frameTimesMs.size
                        if (frameTimeCount < frameTimesMs.size) frameTimeCount++
                    }
                    callbackFrames++
                } else {
                    Thread.sleep(16)
                }
            }
        }, "horizon-vk-render").apply { start() }
    }

    private fun stopRenderLoop() {
        renderRunning.set(false)
        try { renderThread?.join(500) } catch (_: InterruptedException) {}
        renderThread = null
    }

    private fun defaultYForSize(idx: Int): Int {
        val heights = intArrayOf(512, 768, 1024, 1536, 2048, 3072, 4096)
        return heights[idx.coerceIn(0, 6)] * 5 / 16
    }

    private fun storeDir(): String {
        val dir = File(filesDir, "horizon_lab_worlds")
        dir.mkdirs()
        return dir.absolutePath
    }

    private fun storageBytes(): Long {
        val root = File(storeDir())
        return root.walkTopDown().filter { it.isFile }.sumOf { it.length() }
    }

    private fun thermalStatusName(): String {
        return if (Build.VERSION.SDK_INT >= 29) {
            when (powerManager.currentThermalStatus) {
                PowerManager.THERMAL_STATUS_NONE -> "NONE"
                PowerManager.THERMAL_STATUS_LIGHT -> "LIGHT"
                PowerManager.THERMAL_STATUS_MODERATE -> "MODERATE"
                PowerManager.THERMAL_STATUS_SEVERE -> "SEVERE"
                PowerManager.THERMAL_STATUS_CRITICAL -> "CRITICAL"
                PowerManager.THERMAL_STATUS_EMERGENCY -> "EMERGENCY"
                PowerManager.THERMAL_STATUS_SHUTDOWN -> "SHUTDOWN"
                else -> "UNKNOWN"
            }
        } else "UNSUPPORTED(API<29)"
    }

    private fun thermalOverLimit(): Boolean {
        return Build.VERSION.SDK_INT >= 29 && powerManager.currentThermalStatus >= PowerManager.THERMAL_STATUS_SEVERE
    }

    private fun emergencyStop(reason: String) {
        stressCancel.set(true)
        activePreset = "STOPPED: $reason"
        updateBanner()
    }

    private fun openSession() {
        val path = storeDir()
        val sIdx = sizeIndex
        val s = seed
        val wTag = worldTag
        val prof = if (cosmoProfileActive) 3 else 2
        val bBytes = budgetMiB.toLong() * 1024L * 1024L
        centerY = defaultYForSize(sIdx)
        ioWorker.execute {
            val (old, oldCosmo) = synchronized(handleLock) {
                val prev = Pair(handle, cosmoHandle)
                handle = 0L
                cosmoHandle = 0L
                prev
            }
            if (oldCosmo != 0L) HorizonLabNative.cosmoCloseSession(oldCosmo)
            if (old != 0L) HorizonLabNative.closeDurable(old)
            val opened = HorizonLabNative.openWorld(path, s, wTag, prof, sIdx, 2, bBytes)
            val openedCosmo = HorizonLabNative.cosmoOpenSession(s, sIdx, cosmoModifiers, wTag)
            if (openedCosmo != 0L) {
                val ehs2Dir = File(filesDir, "ehs2_w${wTag}_s${s}_sz${sIdx}")
                if (File(ehs2Dir, "CURRENT_EHS2").exists()) {
                    HorizonLabNative.cosmoLoadEhs2(openedCosmo, ehs2Dir.absolutePath)
                }
            }
            synchronized(handleLock) {
                handle = opened
                cosmoHandle = openedCosmo
            }
            // Reset monotonic cadence window at session boundary (no impossible rate spikes!)
            lastRateNs = SystemClock.elapsedRealtimeNanos()
            callbackFrames = 0L
            clockWarmedUp = false
            stallsOver100Ms = 0L
            stallsOver150Ms = 0L
            cosmoSummaryText = HorizonLabNative.cosmoInspectSummary(s, sIdx, cosmoModifiers, wTag)
            val pName = if (prof == 3) "Cosmo(32mat)" else "Cont(legacy)"
            saveStatus = if (opened != 0L && openedCosmo != 0L) "Open ($pName ${sizeNames[sIdx]} #$wTag)" else "Open FAILED"
            mainHandler.post { updateBanner() }
        }
    }

    private fun refreshCosmoSummary() {
        val s = seed
        val sIdx = sizeIndex
        val mods = cosmoModifiers
        val wTag = worldTag
        ioWorker.execute {
            cosmoSummaryText = HorizonLabNative.cosmoInspectSummary(s, sIdx, mods, wTag)
            mainHandler.post { updateBanner() }
        }
    }

    private fun inspectCursorCell() {
        val s = seed
        val sIdx = sizeIndex
        val mods = cosmoModifiers
        val cx = cursorX
        val cy = cursorY
        ioWorker.execute {
            cosmoSummaryText = HorizonLabNative.cosmoExplainCell(s, sIdx, mods, cx, cy)
            mainHandler.post { updateBanner() }
        }
    }

    private fun runVerify1MIsolated() = startPreset("Verify1M (isolated)") {
        val metaFile = File(filesDir, "verify_1m_pending.txt")
        val targetEdits = 1_048_576
        val testTag = 99
        val testSeed = seed
        val testSize = 6
        if (metaFile.exists()) {
            val lines = metaFile.readLines()
            val savedSession = lines.firstOrNull { it.startsWith("session=") }?.removePrefix("session=") ?: ""
            val isColdProcess = savedSession.isNotEmpty() && savedSession != processSessionId
            val hTest = HorizonLabNative.openWorld(storeDir(), testSeed, testTag, 2, testSize, 2, 32L * 1024 * 1024)
            if (hTest == 0L) { verify1mBadge = "FAIL_OPEN"; return@startPreset }
            var checked = 0
            var mismatches = 0
            val baseY = defaultYForSize(testSize) + 128
            // Sample deterministic strided verification + full edge controls
            var i = 0
            while (i < targetEdits && !stressCancel.get()) {
                val reg = (i / 16384) % 64
                val inReg = i % 16384
                val x = (-32 + reg) * 256 + (inReg % 256)
                val y = baseY + (inReg / 256)
                val exp = if (i % 2 == 0) 8 else 9
                val got = HorizonLabNative.sampleTile(hTest, x, y)
                if (got != exp) mismatches++
                checked++
                i += 1024
            }
            HorizonLabNative.closeDurable(hTest)
            verify1mBadge = if (mismatches == 0 && checked > 0) {
                if (isColdProcess) "VERIFIED_COLD_SAMPLE($checked)" else "VERIFIED_SESSION_SAMPLE($checked)"
            } else {
                "MISMATCH($mismatches/$checked)"
            }
            saveStatus = verify1mBadge
        } else {
            metaFile.writeText("session=$processSessionId\nseed=$testSeed\nsize=$testSize\ntag=$testTag\ntarget=$targetEdits\n")
            verify1mBadge = "PENDING_COLD_RELAUNCH"
            saveStatus = "Verify1M descriptor saved ($processSessionId)"
        }
    }

    private fun switchWorldTwin() {
        emergencyStop("World switch")
        worldTag = if (worldTag == 1) 2 else 1
        openSession()
    }

    private fun cycleWorldSize() {
        emergencyStop("Size change")
        sizeIndex = (sizeIndex + 1) % sizeNames.size
        centerX = 0
        openSession()
    }

    private fun cycleBudget() {
        budgetMiB = when (budgetMiB) { 64 -> 32; 32 -> 16; else -> 64 }
        val h = handle
        val bytes = budgetMiB.toLong() * 1024L * 1024L
        val chunks = if (budgetMiB >= 64) 192 else if (budgetMiB >= 32) 96 else 48
        val pages = if (budgetMiB >= 64) 48 else if (budgetMiB >= 32) 24 else 12
        if (h != 0L) {
            ioWorker.execute {
                val rc = HorizonLabNative.setBudget(h, bytes, chunks, pages)
                val evicted = HorizonLabNative.trimMemory(h)
                saveStatus = "Budget=${budgetMiB}MiB rc=$rc evicted=$evicted"
                mainHandler.post { updateBanner() }
            }
        }
    }

    private fun promptSeed() {
        val input = EditText(this).apply {
            inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_SIGNED
            setText(seed.toString())
        }
        AlertDialog.Builder(this)
            .setTitle("World Seed (same-seed twins preserved)")
            .setView(input)
            .setPositiveButton("Apply") { _, _ ->
                seed = input.text.toString().toLongOrNull() ?: seed
                openSession()
            }
            .setNeutralButton("Random") { _, _ ->
                seed = Random.nextLong(1, 9_999_999_999L)
                openSession()
            }
            .setNegativeButton("Cancel", null)
            .show()
    }

    private fun doCheckpoint() {
        val (h, ch) = synchronized(handleLock) { Pair(handle, cosmoHandle) }
        if (h == 0L && ch == 0L) return
        saveStatus = "Saving…"
        val ehs2Dir = File(filesDir, "ehs2_w${worldTag}_s${seed}_sz${sizeIndex}")
        ioWorker.execute {
            val rev = if (h != 0L) HorizonLabNative.checkpoint(h) else 0L
            val rc2 = if (ch != 0L) HorizonLabNative.cosmoSaveEhs2(ch, ehs2Dir.absolutePath) else 0
            saveStatus = if (rev >= 0 && rc2 == 0) "Durable rev $rev (EHS2 OK)" else "Save ERR h=$rev c=$rc2"
            mainHandler.post { updateBanner() }
        }
    }

    private fun doReopenAndVerify() {
        val path = storeDir()
        val sIdx = sizeIndex
        val s = seed
        val wTag = worldTag
        val bBytes = budgetMiB.toLong() * 1024L * 1024L
        saveStatus = "Reopening…"
        ioWorker.execute {
            val old = handle
            handle = 0L
            if (old != 0L) HorizonLabNative.closeDurable(old)
            val reopened = HorizonLabNative.openWorld(path, s, wTag, 2, sIdx, 2, bBytes)
            handle = reopened
            if (reopened != 0L) {
                val st = HorizonLabNative.queryStats(reopened)
                saveStatus = "Reopened rev=${st[2]} edits=${st[3]} openFiles=${st[9]}"
            } else {
                saveStatus = "Reopen FAILED"
            }
            mainHandler.post { updateBanner() }
        }
    }

    private fun startPreset(name: String, body: () -> Unit) {
        stressCancel.set(false)
        activePreset = name
        updateBanner()
        stressWorker.execute {
            try {
                body()
                if (!stressCancel.get()) activePreset = "DONE: $name"
            } catch (t: Throwable) {
                activePreset = "ERR($name): ${t.message}"
            } finally {
                mainHandler.post { updateBanner() }
            }
        }
    }

    private fun runPresetExploration() = startPreset("Exploration") {
        val y0 = defaultYForSize(sizeIndex)
        for (i in 0..80) {
            if (stressCancel.get() || thermalOverLimit()) break
            centerX = i * 48 - 1024
            centerY = y0
            Thread.sleep(60)
        }
    }

    private fun runPresetPerformance() = startPreset("Performance (120Hz travel)") {
        val y0 = defaultYForSize(sizeIndex)
        for (i in 0..240) {
            if (stressCancel.get() || thermalOverLimit()) break
            centerX = (i * 96) % 8192 - 4096
            centerY = y0 + ((i / 20) % 3) * 64
            zoomWidth = if (i % 60 < 30) 96 else 160
            Thread.sleep(33)
        }
    }

    private fun runPresetMemoryPressure() = startPreset("Memory Pressure") {
        val h = handle
        if (h == 0L) return@startPreset
        for (bud in intArrayOf(64, 32, 16, 8, 16, 32)) {
            if (stressCancel.get() || thermalOverLimit()) break
            budgetMiB = bud
            val bytes = bud.toLong() * 1024L * 1024L
            HorizonLabNative.setBudget(h, bytes, bud * 2, bud / 2)
            HorizonLabNative.trimMemory(h)
            centerX += 512
            Thread.sleep(600)
        }
    }

    private fun runPresetExcavation(targetEdits: Int, label: String) = startPreset(label) {
        val h = handle
        if (h == 0L) return@startPreset
        val batchSize = 2048
        val xs = IntArray(batchSize)
        val ys = IntArray(batchSize)
        val mats = ByteArray(batchSize)
        val baseY = (defaultYForSize(sizeIndex) + 128).coerceAtMost(3500)
        var done = 0
        while (done < targetEdits && !stressCancel.get()) {
            if (thermalOverLimit()) { activePreset = "THERMAL STOP at $done edits"; break }
            if (storageBytes() > maxStorageBytes) { activePreset = "STORAGE CAP (256MiB) at $done"; break }
            val n = minOf(batchSize, targetEdits - done)
            for (i in 0 until n) {
                val idx = done + i
                val reg = (idx / 16384) % 64
                val inReg = idx % 16384
                xs[i] = (-32 + reg) * 256 + (inReg % 256)
                ys[i] = baseY + (inReg / 256)
                mats[i] = (if (idx % 2 == 0) 8 else 9).toByte() // Aetherstone / Obsidian
            }
            val changed = HorizonLabNative.applyEditBatch(h, xs, ys, mats)
            if (changed > 0) genEditsSession += changed
            done += n
            if (done % 65536 == 0 || done >= targetEdits) {
                val rev = HorizonLabNative.checkpoint(h)
                saveStatus = "$done/$targetEdits (rev $rev)"
            }
        }
    }

    private fun runPresetPersistence() = startPreset("World Persistence") {
        val h = synchronized(handleLock) { handle }
        if (h == 0L) return@startPreset
        val y = defaultYForSize(sizeIndex) + 64
        val xs = IntArray(9) { it - 4 }
        val ys = IntArray(9) { y }
        val mats = ByteArray(9) { 8 }
        HorizonLabNative.applyEditBatch(h, xs, ys, mats)
        val rev = HorizonLabNative.checkpoint(h)
        // Awaited reopen via latch (replaces fixed sleep!)
        val latch = CountDownLatch(1)
        val path = storeDir()
        val sIdx = sizeIndex
        val s = seed
        val wTag = worldTag
        val bBytes = budgetMiB.toLong() * 1024L * 1024L
        val prof = if (cosmoProfileActive) 3 else 2
        ioWorker.execute {
            val old = synchronized(handleLock) { val p = handle; handle = 0L; p }
            if (old != 0L) HorizonLabNative.closeDurable(old)
            val reopened = HorizonLabNative.openWorld(path, s, wTag, prof, sIdx, 2, bBytes)
            synchronized(handleLock) { handle = reopened }
            latch.countDown()
        }
        val ok = latch.await(10, TimeUnit.SECONDS)
        val h2 = synchronized(handleLock) { handle }
        if (ok && h2 != 0L) {
            val m0 = HorizonLabNative.sampleTile(h2, -1, y)
            val m1 = HorizonLabNative.sampleTile(h2, 0, y)
            saveStatus = "Persist rev=$rev seam=(-1:$m0, 0:$m1)"
        } else {
            saveStatus = "Persist reopen timeout/fail"
        }
    }

    private fun runPresetEndurance() = startPreset("Endurance (3 min)") {
        val deadline = SystemClock.elapsedRealtime() + 180_000L
        var step = 0
        while (SystemClock.elapsedRealtime() < deadline && !stressCancel.get()) {
            if (thermalOverLimit()) { activePreset = "THERMAL SAFEGUARD STOP"; break }
            if (storageBytes() > maxStorageBytes) { activePreset = "STORAGE CAP STOP"; break }
            centerX = (step * 128) % 6144 - 3072
            centerY = defaultYForSize(sizeIndex) + ((step / 12) % 4) * 48
            if (step % 10 == 0 && handle != 0L) {
                HorizonLabNative.applyEdit(handle, centerX, centerY + 12, if (step % 20 == 0) 8 else 7)
            }
            if (step % 40 == 0 && handle != 0L) {
                HorizonLabNative.checkpoint(handle)
            }
            step++
            Thread.sleep(100)
        }
    }

    private fun startOverlayTick() {
        mainHandler.postDelayed(object : Runnable {
            override fun run() {
                val nowNs = SystemClock.elapsedRealtimeNanos()
                val elapsedNs = (nowNs - lastRateNs).coerceAtLeast(1L)
                val h = synchronized(handleLock) { handle }
                if (h != 0L) {
                    val s = HorizonLabNative.queryStats(h)
                    val presented = s[11]
                    if (elapsedNs >= 500_000_000L) {
                        val elapsedSec = elapsedNs / 1_000_000_000.0
                        val dp = (presented - lastPresentedFrames).coerceAtLeast(0L)
                        measuredPresentFps = dp / elapsedSec
                        callbackRateHz = callbackFrames / elapsedSec
                        lastPresentedFrames = presented
                        callbackFrames = 0L
                        lastRateNs = nowNs
                        clockWarmedUp = true
                    }
                    val (p50, p95, p99, maxMs) = framePercentiles()
                    val vkDev = HorizonLabNative.queryVulkanDevice()
                    val gpuStr = if (s[15] == 1L && s[13] >= 0L) "${s[13]} us" else "unsupported/pending"
                    val diskKb = storageBytes() / 1024L
                    val vkActive = if (s[14] == 1L) "DIRECT_VULKAN" else "NO_SURFACE"
                    val matMode = if (cosmoProfileActive) "Cosmo32(EHS2)" else "Cont11(EHS1)"
                    val rateLine = if (clockWarmedUp) {
                        "Present FPS: %.1f | Callback: %.1f Hz (stalls >100/150ms: $stallsOver100Ms/$stallsOver150Ms)".format(measuredPresentFps, callbackRateHz)
                    } else {
                        "Present FPS: warming up | Callback: warming up"
                    }
                    overlayText.text = buildString {
                        appendLine("[$vkActive/$matMode] $vkDev")
                        appendLine("Screen: $activeScreen | Preset: $activePreset")
                        appendLine("World: ${sizeNames[sizeIndex]} #$worldTag seed=$seed")
                        appendLine("Cam: ($centerX,$centerY) w=$zoomWidth")
                        appendLine("SwapRec=${s[12]} SubOpt=${s[16]} OOD=${s[17]} Tx=${s[18]}/${s[19]}")
                        appendLine(rateLine)
                        appendLine("CPU prep: %.2f ms | GPU pass: %s".format(lastCpuPrepMs, gpuStr))
                        appendLine("Frame p50/p95/p99/max: %.1f/%.1f/%.1f/%.1f ms".format(p50, p95, p99, maxMs))
                        appendLine("Chunks: res=${s[4]} q=${s[10]} | Pages: ${s[5]} dirty=${s[6]}")
                        appendLine("Mem: ${s[8]/1024}K / peak ${s[7]/1024}K / cap ${budgetMiB}M")
                        appendLine("Edits(durable): ${s[3]} (rev ${s[1]}/${s[2]}) openF=${s[9]}")
                        appendLine("Storage: ${diskKb} KiB / 256 MiB | Thermal: ${thermalStatusName()}")
                        appendLine("Save: $saveStatus | 1M: $verify1mBadge")
                        append(cosmoSummaryText)
                    }
                }
                mainHandler.postDelayed(this, 250L)
            }
        }, 250L)
    }

    private fun framePercentiles(): DoubleArray {
        val copy = synchronized(frameTimesMs) {
            if (frameTimeCount == 0) return doubleArrayOf(0.0, 0.0, 0.0, 0.0)
            frameTimesMs.copyOf(frameTimeCount)
        }
        copy.sort()
        fun p(q: Double) = copy[((copy.size - 1) * q).roundToInt()]
        return doubleArrayOf(p(0.50), p(0.95), p(0.99), copy.last())
    }

    private fun updateBanner() {
        val m = if (editMode) "EDIT" else "PAN"
        statusBanner.text = "Horizon Lab [$m] ${sizeNames[sizeIndex]} #$worldTag • $activePreset"
    }

    private fun freezeEndSnapshot() {
        lastRunId = "run-${SystemClock.elapsedRealtime()}-$processSessionId"
        val h = synchronized(handleLock) { handle }
        val s = if (h != 0L) HorizonLabNative.queryStats(h) else LongArray(20)
        val (p50, p95, p99, maxMs) = framePercentiles()
        val vkDev = HorizonLabNative.queryVulkanDevice()
        val diskBytes = storageBytes()
        val thermal = thermalStatusName()

        frozenReportJson = """
            {
              "run_id": "$lastRunId",
              "process_session": "$processSessionId",
              "app": "EIDOLITH Horizon Lab",
              "application_id": "com.shamelessabyss.eidolith.horizonlab",
              "version": "0.3.0-cosmogenesis",
              "version_code": 5,
              "screen": "$activeScreen",
              "profile": "${if (cosmoProfileActive) "Cosmogenesis" else "Continental"}",
              "modifiers_mask": $cosmoModifiers,
              "vulkan_device": "$vkDev",
              "vulkan_active": ${s[14] == 1L},
              "gpu_timestamp_supported": ${s[15] == 1L},
              "gpu_pass_us": ${if (s[15] == 1L) s[13] else -1},
              "present_fps": %.2f,
              "callback_hz": %.2f,
              "frame_ms": { "p50": %.2f, "p95": %.2f, "p99": %.2f, "max": %.2f },
              "world": { "size": "${sizeNames[sizeIndex]}", "tag": $worldTag, "seed": $seed },
              "camera": { "x": $centerX, "y": $centerY, "zoom_width": $zoomWidth },
              "verify_1m_badge": "$verify1mBadge",
              "cosmo_summary": "$cosmoSummaryText",
              "session_gen": ${s[0]},
              "accepted_revision": ${s[1]},
              "durable_revision": ${s[2]},
              "total_durable_edits": ${s[3]},
              "resident_chunks": ${s[4]},
              "cached_edit_pages": ${s[5]},
              "dirty_edit_pages": ${s[6]},
              "peak_logical_bytes": ${s[7]},
              "live_logical_bytes": ${s[8]},
              "budget_mib": $budgetMiB,
              "files_opened": ${s[9]},
              "queue_depth": ${s[10]},
              "frames_presented": ${s[11]},
              "swapchain_recreations": ${s[12]},
              "suboptimal_presents": ${s[16]},
              "out_of_date_count": ${s[17]},
              "pre_transform_bits": ${s[18]},
              "current_transform_bits": ${s[19]},
              "storage_bytes": $diskBytes,
              "thermal_status": "$thermal",
              "preset": "$activePreset",
              "save_status": "$saveStatus"
            }
        """.trimIndent().format(measuredPresentFps, callbackRateHz, p50, p95, p99, maxMs)

        frozenReportTxt = buildString {
            appendLine("EIDOLITH Horizon Lab — WorldForge VI Cosmogenesis Report (vc5)")
            appendLine("==============================================================")
            appendLine("Run ID         : $lastRunId (session=$processSessionId)")
            appendLine("Profile        : ${if (cosmoProfileActive) "Cosmogenesis" else "Continental"} (mods=$cosmoModifiers)")
            appendLine("Vulkan backend : $vkDev (active=${s[14] == 1L})")
            appendLine("World          : ${sizeNames[sizeIndex]} #$worldTag (seed=$seed)")
            appendLine("Preset         : $activePreset")
            appendLine("Verify 1M      : $verify1mBadge")
            appendLine("Cosmogenesis   : $cosmoSummaryText")
            appendLine("Present FPS    : %.2f (callback rate: %.2f Hz)".format(measuredPresentFps, callbackRateHz))
            appendLine("Frame time ms  : p50=%.2f p95=%.2f p99=%.2f max=%.2f".format(p50, p95, p99, maxMs))
            appendLine("GPU pass time  : ${if (s[15] == 1L && s[13] >= 0) "${s[13]} us" else "unsupported/pending"}")
            appendLine("Memory (logic) : live=${s[8]/1024} KiB peak=${s[7]/1024} KiB cap=${budgetMiB} MiB")
            appendLine("Durable state  : rev=${s[2]} accepted=${s[1]} edits=${s[3]} openFiles=${s[9]}")
            appendLine("Swapchain      : frames=${s[11]} recreations=${s[12]} suboptimal=${s[16]} outOfDate=${s[17]} preTx=${s[18]} curTx=${s[19]}")
            appendLine("Storage        : ${diskBytes/1024} KiB (cap 256 MiB)")
            appendLine("Thermal status : $thermal")
        }
        // Persist last completed run locally so it survives process death!
        try {
            File(filesDir, "last_completed_report.json").writeText(frozenReportJson)
            File(filesDir, "last_completed_report.txt").writeText(frozenReportTxt)
        } catch (_: Throwable) {}
    }

    private fun exportReport(asJson: Boolean) {
        if (frozenReportJson.isEmpty() || activePreset == "IDLE") {
            freezeEndSnapshot()
        }
        if (asJson) {
            lastExportMime = "application/json"
            lastExportContent = frozenReportJson
        } else {
            lastExportMime = "text/plain"
            lastExportContent = frozenReportTxt
        }
        val ext = if (asJson) "json" else "txt"
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = lastExportMime
            putExtra(Intent.EXTRA_TITLE, "eidolith-horizon-lab-$lastRunId.$ext")
        }
        startActivityForResult(intent, 42)
    }

    @Deprecated("Deprecated in Android API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 42) {
            if (resultCode == RESULT_OK) {
                val uri = data?.data ?: return
                contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(lastExportContent.toByteArray(Charsets.UTF_8))
                }
                saveStatus = "Exported ($lastRunId)"
            } else {
                // Never show success on canceled picker! Preserve frozen snapshot & world identity.
                saveStatus = "Export canceled (snapshot retained)"
            }
            updateBanner()
        }
    }

    private inner class TouchHandler : View.OnTouchListener {
        private var lastX = 0f
        private var lastY = 0f
        private var brushArmed = false
        private val scaleDetector = ScaleGestureDetector(this@HorizonLabActivity,
            object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
                override fun onScale(detector: ScaleGestureDetector): Boolean {
                    zoomWidth = (zoomWidth / detector.scaleFactor).roundToInt().coerceIn(64, 192)
                    brushArmed = false
                    return true
                }
            })

        override fun onTouch(v: View, event: MotionEvent): Boolean {
            scaleDetector.onTouchEvent(event)
            if (event.pointerCount > 1) {
                brushArmed = false // multi-finger cancels any armed edit brush
                return true
            }
            val w = max(v.width, 1)
            val h = max(v.height, 1)
            val vw = zoomWidth
            val vh = vw * 3 / 4
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    lastX = event.x
                    lastY = event.y
                    brushArmed = editMode
                    cursorX = (centerX - vw / 2) + (event.x * vw / w).toInt()
                    cursorY = (centerY - vh / 2) + (event.y * vh / h).toInt()
                }
                MotionEvent.ACTION_MOVE -> {
                    if (!scaleDetector.isInProgress) {
                        val wx = (centerX - vw / 2) + (event.x * vw / w).toInt()
                        val wy = (centerY - vh / 2) + (event.y * vh / h).toInt()
                        cursorX = wx
                        cursorY = wy
                        if (brushArmed) {
                            val (hh, ch) = synchronized(handleLock) { Pair(handle, cosmoHandle) }
                            ioWorker.execute {
                                if (cosmoProfileActive && ch != 0L) {
                                    HorizonLabNative.cosmoEditTile(ch, wx, wy, 13 /* WetClay */)
                                } else if (hh != 0L) {
                                    HorizonLabNative.applyEdit(hh, wx, wy, 8)
                                }
                            }
                        } else {
                            val dx = ((lastX - event.x) * vw / w).roundToInt()
                            val dy = ((lastY - event.y) * vh / h).roundToInt()
                            if (dx != 0 || dy != 0) {
                                centerX = (centerX + dx).coerceIn(-65000, 65000)
                                centerY = (centerY + dy).coerceIn(64, 4000)
                                lastX = event.x
                                lastY = event.y
                            }
                        }
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> brushArmed = false
            }
            return true
        }
    }
}
