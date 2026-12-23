// SPDX-License-Identifier: Apache-2.0
package com.shamelessabyss.eidolith.rupture

import android.graphics.Bitmap
import java.nio.ByteBuffer
import java.nio.ByteOrder

internal object RuptureNative {
    init { System.loadLibrary("rupture") }
    @JvmStatic external fun capture(seed: Long, mode: Int): ByteArray?
}

internal data class Frame(val state: IntArray, val bitmap: Bitmap)
internal data class Recording(
    val seed: Long, val rate: Int, val parity: Boolean, val biomass: Int,
    val frames: List<Frame>, val samples: ShortArray
) {
    companion object {
        fun parse(data: ByteArray): Recording {
            require(data.size in 40..2_097_152)
            val buf = ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN)
            require(buf.int == 0x31505552)
            val seed = buf.long
            val width = buf.int
            val height = buf.int
            val count = buf.int
            val rate = buf.int
            val samples = buf.int
            val parity = buf.int == 1
            val biomass = buf.int
            require(width == 128 && height == 64 && count in 1..24 && rate == 48000)
            require(samples in 0..144000 && samples % 2 == 0)
            require(buf.remaining() == count * (14 + width * height) * 4 + samples * 2)
            val frames = List(count) {
                val state = IntArray(14) { buf.int }
                val pixels = IntArray(width * height) { buf.int }
                Frame(state, Bitmap.createBitmap(pixels, width, height, Bitmap.Config.ARGB_8888))
            }
            return Recording(seed, rate, parity, biomass, frames, ShortArray(samples) { buf.short })
        }
    }
}
