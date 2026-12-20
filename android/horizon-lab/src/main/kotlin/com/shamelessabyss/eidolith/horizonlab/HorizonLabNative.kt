// SPDX-License-Identifier: Apache-2.0
package com.shamelessabyss.eidolith.horizonlab

object HorizonLabNative {
    init {
        System.loadLibrary("eidolith_horizon_lab")
    }

    external fun openWorld(storeRoot: String, seed: Long, worldTag: Int, profile: Int): Long
    external fun closeDurable(handle: Long): Int
    external fun stepView(handle: Long, left: Int, top: Int, right: Int, bottom: Int, outCells: ByteArray): Int
    external fun applyEdit(handle: Long, x: Int, y: Int, material: Int): Int
    external fun checkpoint(handle: Long): Long
    external fun queryStats(handle: Long): LongArray
}
