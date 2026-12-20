// SPDX-License-Identifier: Apache-2.0
package com.shamelessabyss.eidolith

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.os.Build
import android.os.Bundle
import android.view.Choreographer
import android.view.Gravity
import android.widget.Button
import android.widget.FrameLayout

/** Android-only sample using generated color tiles, not game assets or a saved world. */
class SampleActivity : Activity(), Choreographer.FrameCallback {
    private val runtime = EidolithNativeRuntime()
    private val choreographer by lazy { Choreographer.getInstance() }
    private lateinit var surface: EidolithVulkanSurfaceView
    private lateinit var status: Button
    private var rendering = false
    private var assetsReady = false
    private var atlasSent = false
    private val proof = LongArray(4)
    private val terrain = ShortArray(COLS * ROWS) { i ->
        val x = i % COLS
        val y = i / COLS
        if (y < 3 || (x in 4..7 && y in 6..8)) (-1).toShort()
        else ((x / 4 + y / 3) % 4).toShort()
    }
    private val lights = ByteArray(COLS * ROWS) { i ->
        if (i / COLS >= 6) (0x80 or (3 + i % COLS % 12)).toByte() else 3
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        assetsReady = runtime.start(displayHz = refreshHz()) &&
            runtime.uploadTerrainAtlas(ATLAS_W, ATLAS_H, palette())
        surface = EidolithVulkanSurfaceView(this, runtime) { attached ->
            atlasSent = false
            updateStatus(if (attached) "Waiting for Vulkan proof" else "Surface unavailable")
        }
        status = Button(this).apply {
            isAllCaps = false
            setOnClickListener { runtime.playSound(EidolithNativeRuntime.SOUND_UI_CLICK) }
            setOnLongClickListener {
                fun objectOrEmpty(value: String) =
                    runCatching { org.json.JSONObject(value) }.getOrElse { org.json.JSONObject() }
                val report = org.json.JSONObject()
                    .put("renderer", objectOrEmpty(runtime.getBackendInfoJson()))
                    .put("sentinel", objectOrEmpty(runtime.exportSentinelJson()))
                getSystemService(ClipboardManager::class.java)?.setPrimaryClip(
                    ClipData.newPlainText("EIDOLITH diagnostics", report.toString(2))
                )
                true
            }
        }
        setContentView(FrameLayout(this).apply {
            addView(surface, FrameLayout.LayoutParams(-1, -1))
            addView(status, FrameLayout.LayoutParams(-2, -2, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL))
        })
        updateStatus(if (assetsReady) "Waiting for Vulkan proof" else "EIDOLITH could not initialize")
    }

    override fun onResume() {
        super.onResume()
        runtime.setLifecycleState(EidolithNativeRuntime.LIFECYCLE_ACTIVE_PLAY)
        runtime.setPaused(false)
        rendering = true
        choreographer.postFrameCallback(this)
    }

    override fun onPause() {
        rendering = false
        choreographer.removeFrameCallback(this)
        runtime.setLifecycleState(EidolithNativeRuntime.LIFECYCLE_BACKGROUNDED)
        runtime.setPaused(true)
        super.onPause()
    }

    override fun onDestroy() {
        runtime.close()
        super.onDestroy()
    }

    override fun doFrame(frameTimeNanos: Long) {
        if (!rendering) return
        val width = surface.width
        val height = surface.height
        if (assetsReady && surface.isVulkanActive && width > 0 && height > 0) {
            val pitch = minOf(width.toFloat() / COLS, height.toFloat() / ROWS)
            runtime.step(displayHz = refreshHz())
            runtime.renderVulkanFrame(
                COLS, ROWS, terrain, lights, (width - pitch * COLS) * .5f,
                (height - pitch * ROWS) * .5f, pitch, width, height,
                0xff151830.toInt(), 0xff692a66.toInt(), .75f,
                terrainDirty = !atlasSent, lightsDirty = !atlasSent,
            )
            atlasSent = true
            runtime.vulkanProofSnapshot(proof)
            val proven = proof[0] == 1L && proof[2] > 0L && proof[3] > 0L
            updateStatus(if (proven) {
                if (runtime.isAudioActive) "Direct Vulkan · Tap to play a native cue" else "Direct Vulkan · Audio unavailable"
            } else "Waiting for Vulkan proof")
        }
        choreographer.postFrameCallback(this)
    }

    private fun updateStatus(message: String) {
        if (::status.isInitialized && status.text != message) status.text = message
    }

    @Suppress("DEPRECATION")
    private fun refreshHz(): Int =
        ((if (Build.VERSION.SDK_INT >= 30) display?.refreshRate else windowManager.defaultDisplay.refreshRate)
            ?: 60f).toInt().coerceAtLeast(1)

    private fun palette(): ByteArray {
        val colors = arrayOf(intArrayOf(85, 45, 147), intArrayOf(151, 74, 168),
            intArrayOf(57, 135, 144), intArrayOf(186, 131, 76))
        val pixels = ByteArray(ATLAS_W * ATLAS_H * 4)
        for (y in 0 until ATLAS_H) for (x in 0 until ATLAS_W) {
            val color = colors[(x / 28) % colors.size]
            val shade = if ((((x / 4) xor (y / 4)) and 1) == 0) 0 else 12
            val off = (x + ATLAS_W * y) * 4
            for (c in 0..2) pixels[off + c] = (color[c] + shade).toByte()
            pixels[off + 3] = 0xff.toByte()
        }
        return pixels
    }

    companion object {
        private const val COLS = 16
        private const val ROWS = 12
        private const val ATLAS_W = 448
        private const val ATLAS_H = 420
    }
}
