// SPDX-License-Identifier: Apache-2.0
// EIDOLITH Horizon Lab — Standalone Android ARM64 streaming world lab.
// Keeps all world I/O and streaming off the Android UI thread.
package com.shamelessabyss.eidolith.horizonlab

import android.app.Activity
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Rect
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import java.io.File
import java.util.concurrent.Executors
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

class HorizonLabActivity : Activity() {
    private val worker = Executors.newSingleThreadExecutor()
    private val mainHandler = Handler(Looper.getMainLooper())
    @Volatile private var handle: Long = 0L
    @Volatile private var centerX: Int = 0
    @Volatile private var centerY: Int = 1280
    @Volatile private var zoomCells: Int = 96
    @Volatile private var editMode: Boolean = false
    @Volatile private var brushMaterial: Int = 8 // Aetherstone
    @Volatile private var pendingReportJson: String = ""
    private var worldTag: Int = 1
    private val seed: Long = 20261220L

    private lateinit var canvasView: TerrainCanvasView
    private lateinit var statusText: TextView

    private val viewW = 128
    private val viewH = 96
    private val cellBytes = ByteArray(viewW * viewH * 4)
    private val pixels = IntArray(viewW * viewH)
    private val bitmap = Bitmap.createBitmap(viewW, viewH, Bitmap.Config.ARGB_8888)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState != null) {
            centerX = savedInstanceState.getInt("cx", 0)
            centerY = savedInstanceState.getInt("cy", 1280)
            worldTag = savedInstanceState.getInt("wtag", 1)
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.rgb(18, 22, 34))
        }

        statusText = TextView(this).apply {
            setTextColor(Color.rgb(220, 232, 248))
            textSize = 13f
            setPadding(24, 18, 24, 12)
            text = "EIDOLITH Horizon Lab • opening Titanic Continental world…"
        }

        canvasView = TerrainCanvasView()
        val controls = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(12, 10, 12, 16)
        }

        fun addBtn(label: String, onClick: () -> Unit) {
            val b = Button(this).apply {
                text = label
                textSize = 12f
                setOnClickListener { onClick() }
            }
            controls.addView(b)
        }

        addBtn("Edit") {
            editMode = !editMode
            refreshStatus()
        }
        addBtn("Save") { doCheckpoint() }
        addBtn("Reopen") { doReopen() }
        addBtn("Home") {
            centerX = 0
            centerY = 1280
            requestStep()
        }
        addBtn("Export") { startReportExport() }

        root.addView(statusText, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        root.addView(canvasView, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f))
        root.addView(controls, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        setContentView(root)

        openSession()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putInt("cx", centerX)
        outState.putInt("cy", centerY)
        outState.putInt("wtag", worldTag)
    }

    override fun onDestroy() {
        val h = handle
        handle = 0L
        if (h != 0L) {
            worker.execute { HorizonLabNative.closeDurable(h) }
        }
        worker.shutdown()
        super.onDestroy()
    }

    private fun storeDir(): String {
        val dir = File(filesDir, "horizon_lab_worlds")
        dir.mkdirs()
        return dir.absolutePath
    }

    private fun openSession() {
        val path = storeDir()
        worker.execute {
            val h = HorizonLabNative.openWorld(path, seed, worldTag, 2)
            handle = h
            stepOnWorker()
        }
    }

    private fun doCheckpoint() {
        val h = handle
        if (h == 0L) return
        worker.execute {
            val rev = HorizonLabNative.checkpoint(h)
            mainHandler.post {
                statusText.text = if (rev >= 0) "Durable checkpoint saved: rev $rev" else "Checkpoint error: $rev"
                refreshStatus()
            }
        }
    }

    private fun doReopen() {
        val old = handle
        handle = 0L
        val path = storeDir()
        worker.execute {
            if (old != 0L) HorizonLabNative.closeDurable(old)
            handle = HorizonLabNative.openWorld(path, seed, worldTag, 2)
            stepOnWorker()
        }
    }

    private fun requestStep() {
        worker.execute { stepOnWorker() }
    }

    private fun stepOnWorker() {
        val h = handle
        if (h == 0L) return
        val left = centerX - viewW / 2
        val top = centerY - viewH / 2
        val avail = HorizonLabNative.stepView(h, left, top, left + viewW - 1, top + viewH - 1, cellBytes)
        if (avail >= 0) {
            for (i in 0 until viewW * viewH) {
                val mat = cellBytes[i * 4].toInt() and 0xFF
                val light = cellBytes[i * 4 + 2].toInt() and 0xFF
                val wx = left + (i % viewW)
                val base = when (mat) {
                    0 -> Color.rgb(110, 152, 198)
                    1 -> Color.rgb(24, 110, 168)
                    2 -> Color.rgb(235, 86, 28)
                    3 -> Color.rgb(118, 84, 56)
                    4 -> Color.rgb(104, 110, 126)
                    5 -> Color.rgb(190, 220, 238)
                    6 -> Color.rgb(68, 164, 152)
                    7 -> Color.rgb(218, 182, 112)
                    8 -> Color.rgb(128, 154, 238)
                    9 -> Color.rgb(52, 38, 72)
                    10 -> Color.rgb(28, 24, 38)
                    255 -> if (((wx + (top + i / viewW)) and 3) < 2) Color.rgb(215, 48, 178) else Color.rgb(36, 14, 44)
                    else -> Color.MAGENTA
                }
                val shade = (148 + (light * 107) / 255).coerceIn(0, 255)
                val r = (Color.red(base) * shade) / 255
                val g = (Color.green(base) * shade) / 255
                val b = (Color.blue(base) * shade) / 255
                pixels[i] = if (wx % 256 == 0) Color.rgb(248, 204, 68) else Color.rgb(r, g, b)
            }
            bitmap.setPixels(pixels, 0, viewW, 0, 0, viewW, viewH)
            mainHandler.post {
                canvasView.invalidate()
                refreshStatus()
            }
            if (avail < viewW * viewH) {
                mainHandler.postDelayed({ requestStep() }, 30)
            }
        }
    }

    private fun refreshStatus() {
        val h = handle
        if (h == 0L) return
        val s = HorizonLabNative.queryStats(h)
        val mode = if (editMode) "EDIT(Aetherstone)" else "PAN"
        statusText.text = "Horizon Lab [$mode]  ($centerX,$centerY)  rev=${s[1]}/${s[2]}  edits=${s[3]}  chunks=${s[4]}  pages=${s[5]}  dirty=${s[6]}"
    }

    private fun startReportExport() {
        val h = handle
        if (h == 0L) return
        val s = HorizonLabNative.queryStats(h)
        pendingReportJson = """
            {
              "app": "EIDOLITH Horizon Lab",
              "application_id": "com.shamelessabyss.eidolith.horizonlab",
              "store_version": 1,
              "generator": "Continental",
              "seed": $seed,
              "world_alias": "lab-$worldTag",
              "camera": { "x": $centerX, "y": $centerY, "zoom_cells": $zoomCells },
              "session_gen": ${s[0]},
              "accepted_revision": ${s[1]},
              "durable_revision": ${s[2]},
              "total_durable_edits": ${s[3]},
              "resident_chunks": ${s[4]},
              "cached_edit_pages": ${s[5]},
              "dirty_edit_pages": ${s[6]},
              "peak_logical_bytes": ${s[7]},
              "files_opened": ${s[8]},
              "queue_depth": ${s[9]}
            }
        """.trimIndent()
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/json"
            putExtra(Intent.EXTRA_TITLE, "eidolith-horizon-lab-report.json")
        }
        startActivityForResult(intent, 42)
    }

    @Deprecated("Deprecated in Android API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 42 && resultCode == RESULT_OK) {
            val uri = data?.data ?: return
            contentResolver.openOutputStream(uri)?.use { out ->
                out.write(pendingReportJson.toByteArray(Charsets.UTF_8))
            }
            statusText.text = "Engineering report exported."
        }
    }

    private inner class TerrainCanvasView : View(this) {
        private var lastX = 0f
        private var lastY = 0f
        private var brushArmed = false
        private val paint = Paint().apply { isFilterBitmap = false }
        private val scaleDetector = ScaleGestureDetector(context, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
            override fun onScale(detector: ScaleGestureDetector): Boolean {
                zoomCells = (zoomCells / detector.scaleFactor).roundToInt().coerceIn(32, 128)
                brushArmed = false
                return true
            }
        })

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            canvas.drawBitmap(bitmap, null, Rect(0, 0, width, height), paint)
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            scaleDetector.onTouchEvent(event)
            if (event.pointerCount > 1) {
                brushArmed = false // Extra finger cancels any armed edit brush!
                return true
            }
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    lastX = event.x
                    lastY = event.y
                    brushArmed = editMode
                }
                MotionEvent.ACTION_MOVE -> {
                    if (!scaleDetector.isInProgress) {
                        val dx = ((lastX - event.x) * viewW / max(width, 1)).roundToInt()
                        val dy = ((lastY - event.y) * viewH / max(height, 1)).roundToInt()
                        if (brushArmed && handle != 0L) {
                            val wx = (centerX - viewW / 2) + (event.x * viewW / max(width, 1)).toInt()
                            val wy = (centerY - viewH / 2) + (event.y * viewH / max(height, 1)).toInt()
                            val h = handle
                            worker.execute {
                                HorizonLabNative.applyEdit(h, wx, wy, brushMaterial)
                                stepOnWorker()
                            }
                        } else if (dx != 0 || dy != 0) {
                            centerX = (centerX + dx).coerceIn(-65000, 65000)
                            centerY = (centerY + dy).coerceIn(100, 3900)
                            lastX = event.x
                            lastY = event.y
                            requestStep()
                        }
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    brushArmed = false
                }
            }
            return true
        }
    }
}
