// SPDX-License-Identifier: Apache-2.0
package com.shamelessabyss.eidolith.rupture

import android.app.Activity
import android.content.Context
import android.content.res.Configuration
import android.content.res.ColorStateList
import android.graphics.*
import android.graphics.drawable.GradientDrawable
import android.media.AudioAttributes
import android.media.AudioFormat
import android.media.AudioTrack
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.*
import java.util.concurrent.Executors
import kotlin.math.min
import kotlin.random.Random

private val ink = Color.rgb(8,17,29)
private val paper = Color.rgb(13,27,43)
private val aqua = Color.rgb(117,236,225)
private val fog = Color.rgb(159,187,204)
private val ivory = Color.rgb(225,239,246)
private val amber = Color.rgb(255,188,117)

class RuptureActivity : Activity() {
    private val ui = Handler(Looper.getMainLooper())
    private val work = Executors.newSingleThreadExecutor()
    private var token = 0
    private var playback = 0
    private var mode = 0
    private var index = 0
    private var busy = false
    private var sound = true
    private var overview = false
    private var scene: Recording? = null
    private var sourceSeed = 20261220
    private var report = "Locating a perched reservoir…"
    private var track: AudioTrack? = null
    private lateinit var seed: EditText
    private lateinit var stage: Site
    private lateinit var status: TextView
    private lateinit var detail: TextView
    private lateinit var breach: Button
    private lateinit var control: Button
    private lateinit var reset: Button
    private lateinit var newSite: Button
    private lateinit var random: Button
    private lateinit var audio: Button
    private lateinit var zoom: Button

    private fun dp(v: Int) = (resources.displayMetrics.density * v + .5f).toInt()

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
        sourceSeed = state?.getInt("seed",20261220) ?: 20261220
        sound = state?.getBoolean("audio",true) ?: true
        overview = state?.getBoolean("map",false) ?: false
        compose(sourceSeed.toString())
        request(sourceSeed,0)
    }
    override fun onSaveInstanceState(out: Bundle) {
        out.putInt("seed",sourceSeed); out.putBoolean("audio",sound)
        out.putBoolean("map",overview)
        super.onSaveInstanceState(out)
    }
    override fun onConfigurationChanged(newConfig: Configuration) {
        val text = seed.text.toString()
        super.onConfigurationChanged(newConfig)
        compose(text)
    }
    override fun onPause() { stopAudio(); super.onPause() }
    override fun onDestroy() {
        token++; playback++; stopAudio(); ui.removeCallbacksAndMessages(null)
        work.shutdownNow()
        super.onDestroy()
    }

    private fun text(value: String, size: Float, color: Int, bold: Boolean = false): TextView =
        TextView(this).apply {
            text = value; textSize = size; setTextColor(color)
            if (bold) typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
        }

    private fun button(label: String, main: Boolean = false, run: () -> Unit): Button =
        Button(this).apply {
            text = label; isAllCaps = false; textSize = 13f
            minWidth = 0; minimumWidth = 0; minimumHeight = dp(44); setPadding(dp(3),0,dp(3),0)
            setTextColor(if (main) ink else ivory)
            backgroundTintList = ColorStateList.valueOf(if (main) aqua else Color.rgb(32,53,72))
            setOnClickListener { run() }
        }

    private fun vertical() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
    private fun row(vararg children: View): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.HORIZONTAL
        for (child in children) addView(child, LinearLayout.LayoutParams(0,dp(46),1f).apply {
            marginEnd=dp(3)
        })
    }

    private fun compose(seedText: String) {
        val root = vertical()
        root.setBackgroundColor(ink)
        if (android.os.Build.VERSION.SDK_INT >= 30) {
            root.setOnApplyWindowInsetsListener { v, windowInsets ->
                val bars = windowInsets.getInsets(android.view.WindowInsets.Type.systemBars() or
                    android.view.WindowInsets.Type.displayCutout())
                v.setPadding(dp(14)+bars.left,dp(8)+bars.top,dp(14)+bars.right,dp(8)+bars.bottom)
                windowInsets
            }
            window.setDecorFitsSystemWindows(false)
        } else root.setPadding(dp(14),dp(8),dp(14),dp(8))
        root.isFocusableInTouchMode = true
        val eyebrow = text("EIDOLITH  /  ENGINE FIELD LAB",11f,aqua,true)
        eyebrow.letterSpacing = .13f
        root.addView(eyebrow)
        root.addView(text("Rupture",31f,ivory,true))
        stage = Site(this)
        stage.contentDescription = "Live engine cross-section. Tap the orange reservoir marker to breach."
        stage.setOnClickListener { scene?.let { request(it.seed.toInt(),2) } }
        val panel = vertical()
        status = text(report,15f,ivory,true)
        detail = text("",12f,fog)
        detail.setMinLines(2)
        panel.addView(status)
        panel.addView(detail)
        seed = EditText(this).apply {
            setSingleLine()
            inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_SIGNED
            imeOptions = EditorInfo.IME_ACTION_GO
            hint = "Seed"
            contentDescription = "World seed"
            setText(seedText); textSize = 14f
            setTextColor(ivory); setHintTextColor(fog)
            setOnEditorActionListener { _, action, _ ->
                if(action == EditorInfo.IME_ACTION_GO) { selectSeed(); true } else false
            }
        }
        newSite = button("Survey") { selectSeed() }
        random = button("Random") {
            val n=Random.nextInt(Int.MIN_VALUE, Int.MAX_VALUE - 64)
            seed.setText(n.toString()); request(n,0)
        }
        panel.addView(row(seed,newSite,random))
        breach = button("Breach",true) { scene?.let { request(it.seed.toInt(),2) } }
        control = button("Control") { scene?.let { request(it.seed.toInt(),1) } }
        reset = button("Reset") { scene?.let { request(it.seed.toInt(),0) } }
        panel.addView(row(breach,control,reset))
        audio = button("Sound on") { sound = !sound; if (!sound) stopAudio(); update() }
        zoom = button("Overview") { overview = !overview; update() }
        panel.addView(row(audio,zoom))
        val wide = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
        if(wide) {
            val body=LinearLayout(this)
            body.addView(stage,LinearLayout.LayoutParams(0,-1,1.65f))
            val scroll=ScrollView(this).apply { isFillViewport=true; addView(panel) }
            body.addView(scroll,LinearLayout.LayoutParams(0,-1,1f).apply { marginStart=dp(11) })
            root.addView(body,LinearLayout.LayoutParams(-1,0,1f))
        } else {
            root.addView(stage,LinearLayout.LayoutParams(-1,0,1f).apply {
                topMargin=dp(7); bottomMargin=dp(9)
            })
            root.addView(panel)
        }
        setContentView(root)
        root.requestFocus()
        update()
    }

    private fun selectSeed() {
        val n = seed.text.toString().trim().toIntOrNull()
        if(n == null || n > Int.MAX_VALUE - 64) { seed.error = "Enter a number from −2147483648 to 2147483583"; return }
        (getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager)
            .hideSoftInputFromWindow(seed.windowToken,0)
        seed.clearFocus()
        request(n,0)
    }

    private fun request(n: Int, next: Int) {
        if(busy) return
        playback++
        stopAudio()
        busy = true
        if(next == 0) sourceSeed = n
        report = when(next) {
            0 -> "Locating a perched reservoir…"
            1 -> "Running the uncut control…"
            else -> "Simulating the breach…"
        }
        update()
        val session=++token
        work.execute {
            val result = runCatching {
                RuptureNative.capture(n.toLong(),next)?.let { raw -> Recording.parse(raw) }
            }
            ui.post {
                if(session != token || isDestroyed) return@post
                busy = false
                val data=result.getOrNull()
                if(data == null) {
                    report=if(result.isFailure) "Engine capture failed. Try Survey again."
                        else "No site in this seed range. Try Random."
                    update()
                    return@post
                }
                scene=data; mode=next; index=0
                if(next == 0) {
                    report="Reservoir surveyed"
                    seed.setText(data.seed.toString())
                    update()
                } else {
                    report=if(next==2) "Breach · actual engine steps" else "Control · bank left intact"
                    update()
                    if(sound && hasWindowFocus()) play(data)
                    advance(++playback)
                }
            }
        }
    }

    private fun advance(run: Int) {
        ui.postDelayed({
            if(run != playback || isDestroyed) return@postDelayed
            val data=scene ?: return@postDelayed
            if(index+1 < data.frames.size) {
                index++
                if(index == data.frames.lastIndex)
                    report=if(mode==2) "Breach complete" else "Control complete"
                update()
                if(index+1 < data.frames.size) advance(run)
            }
        },110L)
    }

    private fun update() {
        val current=scene
        val frame=current?.frames?.getOrNull(index)
        val f=frame?.state
        status.text=report
        detail.text=if(f==null) "WorldForge · Alchemy · Lumen · Kinetics · Resonance"
        else {
            val phase=listOf("SURVEY","FLOW","STRUCTURE","SETTLED")[f[0].coerceIn(0,3)]
            val goal=listOf("forage","flee","investigate","reroute","seed","attack","recover")
                .getOrElse(f[13]) { "—" }
            val link=if(f[6]==1) "broken" else "intact"
            val line1="Seed ${current.seed}  ·  $phase  ·  water ${f[5]}/${f[4]}"
            val line2="Span $link  ·  grazer $goal  ·  light ${if(current.parity) "verified" else "mismatch"}"
            "$line1\n$line2"
        }
        newSite.isEnabled=!busy; random.isEnabled=!busy
        val ready=!busy && current!=null
        breach.isEnabled=ready; control.isEnabled=ready; reset.isEnabled=ready
        stage.isEnabled=ready
        audio.text=if(sound) "Sound on" else "Sound off"
        zoom.text=if(overview) "Close view" else "Overview"
        stage.frame=frame
        stage.overview=overview
        stage.showMarker=ready && index==0
        stage.invalidate()
    }

    private fun play(data: Recording) {
        stopAudio()
        if(data.samples.isEmpty()) return
        runCatching {
            val out=AudioTrack.Builder()
                .setAudioAttributes(AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build())
                .setAudioFormat(AudioFormat.Builder().setSampleRate(data.rate)
                    .setEncoding(AudioFormat.ENCODING_PCM_16BIT)
                    .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
                .setTransferMode(AudioTrack.MODE_STATIC).setBufferSizeInBytes(data.samples.size*2).build()
            track=out
            if(out.state!=AudioTrack.STATE_UNINITIALIZED &&
                out.write(data.samples,0,data.samples.size)==data.samples.size) out.play()
        }.onFailure { stopAudio() }
    }
    private fun stopAudio() {
        track?.let { out -> runCatching { out.stop() }; out.release() }
        track=null
    }

    private class Site(context: Context): View(context) {
        var frame: Frame? = null
        var overview=false
        var showMarker=false
        private val brush=Paint(Paint.ANTI_ALIAS_FLAG)
        private val src=Rect()
        private val dest=RectF()
        private var markerX=0f
        private var markerY=0f
        private var markerRadius=0f
        private var down=false
        init {
            background=GradientDrawable(GradientDrawable.Orientation.TL_BR,intArrayOf(
                Color.rgb(17,37,52),Color.rgb(10,19,33))).apply {
                cornerRadius=16f; setStroke(1,Color.rgb(40,68,86))
            }
            isFocusable=true
        }
        override fun onDraw(canvas: Canvas) {
            val shot=frame ?: return
            if(width<=0 || height<=0) return
            val f=shot.state
            val iw=shot.bitmap.width; val ih=shot.bitmap.height
            val cw=if(overview) iw else 54
            val ch=if(overview) ih else 34
            val left=(f[2]-cw/2).coerceIn(0,iw-cw)
            val top=(f[3]-ch/2).coerceIn(0,ih-ch)
            src.set(left,top,left+cw,top+ch)
            val scale=min((width-8).coerceAtLeast(1).toFloat()/cw,(height-8).coerceAtLeast(1).toFloat()/ch)
            val l=(width-scale*cw)/2
            val t=(height-scale*ch)/2
            dest.set(l,t,l+cw*scale,t+ch*scale)
            brush.isFilterBitmap=false
            brush.color=Color.WHITE
            canvas.drawBitmap(shot.bitmap,src,dest,brush)
            fun x(v: Float)=l+(v-left)*scale
            fun y(v: Float)=t+(v-top)*scale
            val saved=canvas.save()
            canvas.clipRect(dest)
            brush.strokeWidth=(scale*.33f).coerceAtLeast(2f)
            brush.color=amber
            brush.style=Paint.Style.STROKE
            if(f[6]==0) canvas.drawLine(x(f[7]/100f),y(f[8]/100f),x(f[9]/100f),y(f[10]/100f),brush)
            brush.style=Paint.Style.FILL
            canvas.drawCircle(x(f[7]/100f),y(f[8]/100f),scale*.42f,brush)
            canvas.drawCircle(x(f[9]/100f),y(f[10]/100f),scale*.42f,brush)
            brush.color=aqua
            canvas.drawCircle(x(f[11]/100f),y(f[12]/100f),scale*.48f,brush)
            canvas.restoreToCount(saved)
            markerX=x(f[2]+.5f); markerY=y(f[3]+.5f)
            markerRadius=(scale*2f).coerceIn(14f,30f)
            if(showMarker) {
                brush.color=Color.argb(162,11,26,42)
                canvas.drawCircle(markerX,markerY,markerRadius,brush)
                brush.color=amber; brush.style=Paint.Style.STROKE
                brush.strokeWidth=2.5f
                canvas.drawCircle(markerX,markerY,markerRadius,brush)
                brush.style=Paint.Style.FILL
                canvas.drawLine(markerX-markerRadius*.45f,markerY,markerX+markerRadius*.45f,markerY,brush)
                canvas.drawLine(markerX,markerY-markerRadius*.45f,markerX,markerY+markerRadius*.45f,brush)
            }
        }
        override fun onTouchEvent(event: MotionEvent): Boolean {
            fun near() = kotlin.math.hypot(event.x-markerX,event.y-markerY) <= markerRadius+16f
            when(event.actionMasked) {
                MotionEvent.ACTION_DOWN -> { down=showMarker && near(); return down }
                MotionEvent.ACTION_UP -> { if(down && showMarker && near()) performClick(); down=false; return true }
                MotionEvent.ACTION_CANCEL -> { down=false; return true }
            }
            return down
        }
        override fun performClick(): Boolean = super.performClick()
    }
}
