// SPDX-License-Identifier: Apache-2.0
package com.shamelessabyss.eidolith.horizonlab

import android.view.Surface

object HorizonLabNative {
    init {
        System.loadLibrary("eidolith_horizon_lab")
    }

    external fun openWorld(
        storeRoot: String,
        seed: Long,
        worldTag: Int,
        profile: Int,
        sizeIndex: Int,
        workerCount: Int,
        budgetBytes: Long
    ): Long

    external fun closeDurable(handle: Long): Int
    external fun closeDiscard(handle: Long): Int
    external fun setBudget(handle: Long, totalBytes: Long, maxChunks: Int, maxPages: Int): Int
    external fun trimMemory(handle: Long): Int
    external fun applyEdit(handle: Long, x: Int, y: Int, material: Int): Int
    external fun applyEditBatch(handle: Long, xs: IntArray, ys: IntArray, mats: ByteArray): Int
    external fun sampleTile(handle: Long, x: Int, y: Int): Int
    external fun checkpoint(handle: Long): Long

    external fun vkAttachSurface(surface: Surface, width: Int, height: Int): Boolean
    external fun vkResizeSurface(width: Int, height: Int)
    external fun vkDetachSurface()
    external fun renderVulkanFrame(
        handle: Long,
        left: Int,
        top: Int,
        width: Int,
        height: Int,
        showBoundaries: Boolean,
        cursorX: Int,
        cursorY: Int
    ): Int

    external fun queryStats(handle: Long): LongArray
    external fun queryVulkanDevice(): String

    // Opt-in Cosmogenesis v4 inspection, persistent EHS2 session & 32-material render path
    external fun cosmoOpenSession(seed: Long, sizeIndex: Int, modifiers: Int, worldTag: Int): Long
    external fun cosmoCloseSession(handle: Long): Int
    external fun cosmoEditTile(handle: Long, x: Int, y: Int, cosmoMatter: Int): Int
    external fun cosmoSaveEhs2(handle: Long, dir: String): Int
    external fun cosmoLoadEhs2(handle: Long, dir: String): Int
    external fun renderCosmoVulkanFrame(
        cosmoHandle: Long,
        left: Int,
        top: Int,
        width: Int,
        height: Int,
        showBoundaries: Boolean,
        cursorX: Int,
        cursorY: Int
    ): Int
    external fun cosmoInspectSummary(seed: Long, sizeIndex: Int, modifiers: Int, worldTag: Int): String
    external fun cosmoExplainCell(seed: Long, sizeIndex: Int, modifiers: Int, x: Int, y: Int): String
}
