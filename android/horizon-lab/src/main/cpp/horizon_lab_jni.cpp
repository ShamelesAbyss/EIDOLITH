// SPDX-License-Identifier: Apache-2.0
// Full JNI bridge exposing EIDOLITH Horizon v2 + Direct Vulkan surface presenter.
#include "eidolith_horizon_v2.h"
#include "eidolith_cosmogenesis_v4.h"
#include "horizon_vk_surface.hpp"

#include <android/native_window_jni.h>
#include <jni.h>
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <mutex>
#include <string>
#include <vector>

static std::string to_string(JNIEnv* env, jstring js) {
    if (!js) return {};
    const char* c = env->GetStringUTFChars(js, nullptr);
    std::string out = c ? c : "";
    if (c) env->ReleaseStringUTFChars(js, c);
    return out;
}

static HorizonVkSurface g_vk;
static std::mutex g_vk_mu;
// Persistent reusable frame scratch buffers (zero heap alloc on steady warmed frames!)
static std::vector<uint8_t> g_cells_buf;
static std::vector<uint32_t> g_rgba_buf;
static std::vector<uint8_t> g_cosmo_mat_buf;
static std::mutex g_scratch_mu;

static void color_for_cosmo_matter(uint8_t m, int32_t wx, int32_t wy, int& r, int& g, int& b) {
    int grain = (((wx * 73856093) ^ (wy * 19349663)) & 15) - 8;
    switch (m) {
        case 0:  r = 24;  g = 36;  b = 58;  break;
        case 1:  r = 28;  g = 114; b = 178 + (wx & 3) * 4; break;
        case 2:  r = 242; g = 92;  b = 24;  break;
        case 3:  r = 112 + grain; g = 82 + grain; b = 54 + grain; break;
        case 4:  r = 110 + grain; g = 116 + grain; b = 126 + grain; break;
        case 5:  r = 172; g = 224; b = 245; break;
        case 6:  r = 178; g = 126; b = 116; break;
        case 7:  r = 212 + grain; g = 186 + grain; b = 132 + grain; break;
        case 8:  r = 152; g = 168; b = 210; break;
        case 9:  r = 42;  g = 34;  b = 58;  break;
        case 10: r = 24;  g = 22;  b = 30;  break;
        case 11: r = 86 + grain;  g = 108 + grain; b = 62;  break; // Topsoil
        case 12: r = 126 + grain; g = 90 + grain;  b = 58;  break; // Loam
        case 13: r = 138 + grain; g = 102; b = 86;  break; // WetClay
        case 14: r = 158 + grain; g = 140; b = 114; break; // Silt
        case 15: r = 132 + grain; g = 128 + grain; b = 122; break; // Gravel
        case 16: r = 68;  g = 54;  b = 42;  break; // Peat
        case 17: r = 216 + grain; g = 212 + grain; b = 198; break; // Chalk
        case 18: r = 78 + grain;  g = 86 + grain;  b = 98;  break; // Shale
        case 19: r = 56 + grain;  g = 60 + grain;  b = 70;  break; // Basalt
        case 20: r = 128; g = 104; b = 186 + (wx & 7) * 4; break; // CrystalHost
        case 21: r = 228; g = 216; b = 178; break; // ShellBand
        case 22: r = 134; g = 90;  b = 48;  break; // Timber
        case 23: r = 44;  g = 38;  b = 36;  break; // CharredWood
        case 24: r = 220; g = 232; b = 240; break; // Steam
        case 25: r = 82;  g = 78;  b = 86;  break; // Smoke
        case 26: r = 48;  g = 38;  b = 28;  break; // Oil
        case 27: r = 132; g = 228; b = 72;  break; // Corrosive
        case 28: r = 72;  g = 54;  b = 52;  break; // Crust
        case 29: r = 120; g = 118; b = 116; break; // Ash
        case 30: r = 212; g = 146; b = 46;  break; // Resin
        case 31: r = 216; g = 178; b = 86;  break; // OreVein
        default: r = 215; g = 48;  b = 178; break; // Missing/unavailable sentinel
    }
}

static uint32_t pack_rgba(int r, int g, int b) {
    r = std::clamp(r, 0, 255);
    g = std::clamp(g, 0, 255);
    b = std::clamp(b, 0, 255);
    return uint32_t(r) | (uint32_t(g) << 8u) | (uint32_t(b) << 16u) | 0xFF000000u;
}

extern "C" {

JNIEXPORT jlong JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_openWorld(
    JNIEnv* env, jclass, jstring storeRoot, jlong seed, jint worldTag,
    jint profile, jint sizeIndex, jint workerCount, jlong budgetBytes) {
    std::string root = to_string(env, storeRoot);
    EidolithHorizonOpenDescV2 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.profile = static_cast<uint32_t>(std::clamp(int(profile), 1, 2));
    desc.size_index = static_cast<uint32_t>(std::clamp(int(sizeIndex), 0, 6));
    desc.seed = static_cast<int64_t>(seed);
    desc.world_id[0] = 0xE1;
    desc.world_id[1] = 0xD0;
    desc.world_id[2] = static_cast<uint8_t>(sizeIndex & 0xFF);
    desc.world_id[15] = static_cast<uint8_t>((worldTag & 0xFF) == 0 ? 1 : (worldTag & 0xFF));
    desc.worker_count = static_cast<uint32_t>(std::clamp(int(workerCount), 0, 8));
    desc.prefetch_rings = 1;
    desc.eviction_policy = 1; // Segmented LRU
    desc.prefetch_strategy = 1; // LeadingEdgeVelocity
    desc.recover_stale_lock = 1;
    desc.max_history = 2;
    desc.store_root_utf8 = root.c_str();

    uint64_t cap = static_cast<uint64_t>(std::max<jlong>(budgetBytes, 2LL * 1024LL * 1024LL));
    desc.budget.struct_size = sizeof(desc.budget);
    desc.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.budget.total_bytes = cap;
    desc.budget.max_resident_chunks = (cap >= 48ULL * 1024ULL * 1024ULL) ? 192u : ((cap >= 24ULL * 1024ULL * 1024ULL) ? 96u : 48u);
    desc.budget.max_edit_pages = (cap >= 48ULL * 1024ULL * 1024ULL) ? 48u : ((cap >= 24ULL * 1024ULL * 1024ULL) ? 24u : 12u);
    desc.budget.max_dirty_bytes = std::max<uint64_t>(cap / 4, 512ULL * 1024ULL);
    desc.budget.max_leases = 4;
    desc.budget.max_in_flight_bytes = std::max<uint64_t>(cap / 8, 256ULL * 1024ULL);
    desc.budget.max_ready_bytes = std::max<uint64_t>(cap / 8, 256ULL * 1024ULL);

    EidolithHorizonV2* h = nullptr;
    if (eidolith_horizon_v2_open(&desc, &h) != EIDOLITH_HORIZON_V2_OK) return 0;
    return reinterpret_cast<jlong>(h);
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_closeDurable(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    return eidolith_horizon_v2_close_durable(reinterpret_cast<EidolithHorizonV2*>(handle));
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_closeDiscard(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    return eidolith_horizon_v2_close_discard(reinterpret_cast<EidolithHorizonV2*>(handle));
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_setBudget(
    JNIEnv*, jclass, jlong handle, jlong totalBytes, jint maxChunks, jint maxPages) {
    if (handle == 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    uint64_t cap = static_cast<uint64_t>(std::max<jlong>(totalBytes, 524288LL));
    EidolithHorizonBudgetV2 b{};
    b.struct_size = sizeof(b);
    b.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    b.total_bytes = cap;
    b.max_resident_chunks = static_cast<uint32_t>(std::max(1, int(maxChunks)));
    b.max_edit_pages = static_cast<uint32_t>(std::max(1, int(maxPages)));
    b.max_dirty_bytes = std::max<uint64_t>(cap / 4, 128ULL * 1024ULL);
    b.max_leases = 4;
    b.max_in_flight_bytes = std::max<uint64_t>(cap / 8, 128ULL * 1024ULL);
    b.max_ready_bytes = std::max<uint64_t>(cap / 8, 128ULL * 1024ULL);
    return eidolith_horizon_v2_set_budget(reinterpret_cast<EidolithHorizonV2*>(handle), &b);
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_trimMemory(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return 0;
    uint32_t evicted = 0;
    int32_t rc = eidolith_horizon_v2_trim(reinterpret_cast<EidolithHorizonV2*>(handle), &evicted);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jint>(evicted) : rc;
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_applyEdit(
    JNIEnv*, jclass, jlong handle, jint x, jint y, jint material) {
    if (handle == 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    EidolithHorizonEditV2 e{x, y, static_cast<uint8_t>(material & 0xFF), {0, 0, 0}};
    uint64_t rev = 0;
    uint32_t changed = 0;
    int32_t rc = eidolith_horizon_v2_edit_batch(reinterpret_cast<EidolithHorizonV2*>(handle), &e, 1, &rev, &changed);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jint>(changed) : rc;
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_applyEditBatch(
    JNIEnv* env, jclass, jlong handle, jintArray xs, jintArray ys, jbyteArray mats) {
    if (handle == 0 || !xs || !ys || !mats) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    jsize n = env->GetArrayLength(xs);
    if (n <= 0 || env->GetArrayLength(ys) != n || env->GetArrayLength(mats) != n) {
        return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    }
    std::vector<jint> vx(n), vy(n);
    std::vector<jbyte> vm(n);
    env->GetIntArrayRegion(xs, 0, n, vx.data());
    env->GetIntArrayRegion(ys, 0, n, vy.data());
    env->GetByteArrayRegion(mats, 0, n, vm.data());

    std::vector<EidolithHorizonEditV2> cmds(n);
    for (jsize i = 0; i < n; ++i) {
        cmds[i] = EidolithHorizonEditV2{vx[i], vy[i], static_cast<uint8_t>(vm[i] & 0xFF), {0, 0, 0}};
    }
    uint64_t rev = 0;
    uint32_t changed = 0;
    int32_t rc = eidolith_horizon_v2_edit_batch(
        reinterpret_cast<EidolithHorizonV2*>(handle), cmds.data(), static_cast<size_t>(n), &rev, &changed);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jint>(changed) : rc;
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_sampleTile(
    JNIEnv*, jclass, jlong handle, jint x, jint y) {
    if (handle == 0) return -1;
    uint8_t mat = 0;
    int32_t rc = eidolith_horizon_v2_sample(reinterpret_cast<EidolithHorizonV2*>(handle), x, y, &mat);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jint>(mat) : rc;
}

JNIEXPORT jlong JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_checkpoint(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return -1;
    uint64_t rev = 0;
    int32_t rc = eidolith_horizon_v2_checkpoint(reinterpret_cast<EidolithHorizonV2*>(handle), &rev);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jlong>(rev) : static_cast<jlong>(rc);
}

JNIEXPORT jboolean JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_vkAttachSurface(
    JNIEnv* env, jclass, jobject surface, jint width, jint height) {
    if (!surface) return JNI_FALSE;
    ANativeWindow* win = ANativeWindow_fromSurface(env, surface);
    if (!win) return JNI_FALSE;
    std::lock_guard<std::mutex> lock(g_vk_mu);
    bool ok = g_vk.attach(win, width, height);
    ANativeWindow_release(win); // HorizonVkSurface acquires its own ref
    return ok ? JNI_TRUE : JNI_FALSE;
}

JNIEXPORT void JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_vkResizeSurface(
    JNIEnv*, jclass, jint width, jint height) {
    std::lock_guard<std::mutex> lock(g_vk_mu);
    g_vk.resize(width, height);
}

JNIEXPORT void JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_vkDetachSurface(JNIEnv*, jclass) {
    std::lock_guard<std::mutex> lock(g_vk_mu);
    g_vk.detach();
}

// Steps Horizon streaming runtime and renders straight to the Vulkan swapchain.
// Returns available tile count (>= 0) on success, or negative error code.
JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_renderVulkanFrame(
    JNIEnv*, jclass, jlong handle, jint left, jint top, jint width, jint height,
    jboolean showBoundaries, jint cursorX, jint cursorY) {
    if (handle == 0 || width <= 0 || height <= 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    auto* h = reinterpret_cast<EidolithHorizonV2*>(handle);
    EidolithHorizonRectV2 rect{left, top, left + width - 1, top + height - 1};
    eidolith_horizon_v2_retarget(h, rect, nullptr);
    eidolith_horizon_v2_poll(h, 64, nullptr);

    EidolithHorizonViewHeaderV2 hdr{};
    const size_t cell_bytes = size_t(width) * size_t(height) * 4;
    const size_t px_count = size_t(width) * size_t(height);
    std::lock_guard<std::mutex> scratch_lk(g_scratch_mu);
    if (g_cells_buf.size() < cell_bytes) g_cells_buf.resize(cell_bytes);
    if (g_rgba_buf.size() < px_count) g_rgba_buf.resize(px_count);
    std::fill_n(g_cells_buf.data(), cell_bytes, uint8_t(255));
    int32_t rc = eidolith_horizon_v2_acquire_view(h, rect, &hdr, g_cells_buf.data(), cell_bytes);
    if (rc != EIDOLITH_HORIZON_V2_OK) return rc;

    auto& cells = g_cells_buf;
    auto& rgba = g_rgba_buf;
    for (int32_t y = 0; y < height; ++y) {
        int32_t wy = top + y;
        for (int32_t x = 0; x < width; ++x) {
            int32_t wx = left + x;
            size_t i = size_t(y) * size_t(width) + size_t(x);
            uint8_t mat = cells[i * 4 + 0];
            uint8_t moist = cells[i * 4 + 1];
            uint8_t light = cells[i * 4 + 2];

            int r = 255, g = 0, b = 255;
            if (mat == 0) {
                float t = float(y) / std::max(float(height), 1.0f);
                r = int(34.0f + t * 124.0f);
                g = int(48.0f + t * 138.0f);
                b = int(82.0f + t * 132.0f);
            } else if (mat == 1) { r = 22; g = 108 + (wx & 3) * 4; b = 172; }
            else if (mat == 2) { r = 238; g = 86; b = 24; }
            else if (mat == 3) { r = 120; g = 84 + moist / 16; b = 56; }
            else if (mat == 4) { int band = ((wy / 5) & 3) * 7 - 10; r = 102 + band; g = 109 + band; b = 124 + band; }
            else if (mat == 5) { r = 190; g = 220; b = 238; }
            else if (mat == 6) { r = 68; g = 164; b = 152; }
            else if (mat == 7) { r = 220; g = 184; b = 114; }
            else if (mat == 8) { r = ((wx ^ wy) & 3) == 0 ? 188 : 124; g = 150; b = 238; }
            else if (mat == 9) { r = 48; g = 36; b = 70; }
            else if (mat == 10) { r = 28; g = 24; b = 38; }
            else if (mat == 255) {
                bool hatch = ((wx + wy) & 3) < 2;
                r = hatch ? 215 : 36; g = hatch ? 48 : 14; b = hatch ? 178 : 44;
            }

            if (mat >= 3 && mat <= 10) {
                int shade = 148 + (int(light) * 107) / 255;
                r = (r * shade) / 255;
                g = (g * shade) / 255;
                b = (b * shade) / 255;
            }

            if (showBoundaries) {
                auto fmod = [](int a, int m) { int v = a % m; return v < 0 ? v + m : v; };
                if (fmod(wx, 256) == 0 || fmod(wy, 256) == 0) { r = 248; g = 204; b = 68; }
                else if (fmod(wx, 32) == 0 || fmod(wy, 32) == 0) { r = (r * 3 + 72) / 4; g = (g * 3 + 186) / 4; b = (b * 3 + 224) / 4; }
            }

            if (wx == cursorX && wy == cursorY) { r = 255; g = 90; b = 90; }
            rgba[i] = pack_rgba(r, g, b);
        }
    }

    {
        std::lock_guard<std::mutex> lock(g_vk_mu);
        (void)g_vk.presentRgba(rgba.data(), width, height);
    }
    return static_cast<jint>(hdr.available_tiles);
}

JNIEXPORT jlongArray JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_queryStats(
    JNIEnv* env, jclass, jlong handle) {
    jlongArray arr = env->NewLongArray(20);
    if (!arr || handle == 0) return arr;
    EidolithHorizonStatsV2 s{};
    HorizonVkStats vks{};
    {
        std::lock_guard<std::mutex> lock(g_vk_mu);
        vks = g_vk.stats();
    }
    if (eidolith_horizon_v2_stats(reinterpret_cast<EidolithHorizonV2*>(handle), &s) == EIDOLITH_HORIZON_V2_OK) {
        jlong vals[20] = {
            static_cast<jlong>(s.session_gen),
            static_cast<jlong>(s.accepted_revision),
            static_cast<jlong>(s.durable_revision),
            static_cast<jlong>(s.total_durable_edits),
            static_cast<jlong>(s.resident_chunks),
            static_cast<jlong>(s.cached_edit_pages),
            static_cast<jlong>(s.dirty_edit_pages),
            static_cast<jlong>(s.peak_mem_bytes),
            static_cast<jlong>(s.live_mem_bytes),
            static_cast<jlong>(s.files_opened),
            static_cast<jlong>(s.queue_depth),
            static_cast<jlong>(vks.frames_presented),
            static_cast<jlong>(vks.swapchain_recreations),
            static_cast<jlong>(vks.last_gpu_pass_us),
            static_cast<jlong>(vks.active),
            static_cast<jlong>(vks.timestamp_supported),
            static_cast<jlong>(vks.suboptimal_presents),
            static_cast<jlong>(vks.out_of_date_count),
            static_cast<jlong>(vks.pre_transform),
            static_cast<jlong>(vks.current_transform),
        };
        env->SetLongArrayRegion(arr, 0, 20, vals);
    }
    return arr;
}

JNIEXPORT jstring JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_queryVulkanDevice(
    JNIEnv* env, jclass) {
    std::lock_guard<std::mutex> lock(g_vk_mu);
    std::string info = g_vk.deviceName();
    if (!g_vk.lastError().empty()) info += " [err: " + g_vk.lastError() + "]";
    return env->NewStringUTF(info.c_str());
}

// Opt-in Cosmogenesis v4 JNI entry points (used by Pass Inspector, Matter Bench, Create).
JNIEXPORT jstring JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoInspectSummary(
    JNIEnv* env, jclass, jlong seed, jint sizeIndex, jint modifiers, jint worldTag) {
    EidolithCosmoDescV4 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
    desc.size_index = static_cast<uint32_t>(std::clamp(int(sizeIndex), 0, 6));
    desc.modifiers = static_cast<uint32_t>(modifiers & 0xF);
    desc.seed = static_cast<int64_t>(seed);
    desc.world_id[0] = 0xC0;
    desc.world_id[1] = 0x5A;
    desc.world_id[15] = static_cast<uint8_t>((worldTag & 0xFF) == 0 ? 1 : (worldTag & 0xFF));

    EidolithCosmoSessionV4* s = nullptr;
    if (eidolith_cosmo_v4_open(&desc, &s) != EIDOLITH_COSMO_OK || !s) {
        return env->NewStringUTF("COSMO_OPEN_FAILED");
    }
    EidolithCosmoPlanSummaryV4 sum{};
    eidolith_cosmo_v4_plan_summary(s, &sum);
    uint64_t dig = 0;
    uint32_t halo = 0;
    eidolith_cosmo_v4_pass_digest(s, sum.spawn_x, sum.spawn_y, 34, &dig, &halo);
    uint64_t sim_tick = 0;
    uint32_t moves = 0, reacts = 0;
    eidolith_cosmo_v4_edit_tile(s, sum.spawn_x, sum.spawn_y + 2, 7 /* Sand */);
    eidolith_cosmo_v4_sim_step(s, 2, &sim_tick, &moves, &reacts);
    eidolith_cosmo_v4_close(s);

    char buf[256];
    std::snprintf(buf, sizeof(buf),
        "Cosmogenesis %dx%d sea=%d spawn=(%d,%d) faults=%u res=%u tunnels=%u struct=%u/%u plan=%uB pass35=%08llx simMoves=%u",
        sum.width, sum.height, sum.sea_y, sum.spawn_x, sum.spawn_y,
        sum.fault_count, sum.reservoir_count, sum.tunnel_count,
        sum.structures_accepted, sum.structures_rejected, sum.plan_bytes,
        (unsigned long long)(dig & 0xFFFFFFFFULL), moves);
    return env->NewStringUTF(buf);
}

JNIEXPORT jstring JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoExplainCell(
    JNIEnv* env, jclass, jlong seed, jint sizeIndex, jint modifiers, jint x, jint y) {
    EidolithCosmoDescV4 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
    desc.size_index = static_cast<uint32_t>(std::clamp(int(sizeIndex), 0, 6));
    desc.modifiers = static_cast<uint32_t>(modifiers & 0xF);
    desc.seed = static_cast<int64_t>(seed);
    desc.world_id[0] = 0xC0;
    desc.world_id[15] = 0x01;
    EidolithCosmoSessionV4* s = nullptr;
    if (eidolith_cosmo_v4_open(&desc, &s) != EIDOLITH_COSMO_OK || !s) {
        return env->NewStringUTF("OUT_OF_BOUNDS");
    }
    EidolithCosmoCellV4 c{};
    int32_t rc = eidolith_cosmo_v4_sample_cell(s, x, y, &c);
    eidolith_cosmo_v4_close(s);
    if (rc != EIDOLITH_COSMO_OK) {
        return env->NewStringUTF("OUT_OF_BOUNDS");
    }
    char buf[192];
    std::snprintf(buf, sizeof(buf),
        "(%d,%d) mat=%u fam=%u void=%u hab=%u surf=%d faultOff=%d heat=%u moist=%u shell=%u res=%u",
        x, y, c.matter, c.family, c.void_kind, c.habitat,
        c.surface_y, c.fault_offset_y, c.heat, c.moisture, c.on_shell_band, c.inside_reservoir);
    return env->NewStringUTF(buf);
}

JNIEXPORT jlong JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoOpenSession(
    JNIEnv*, jclass, jlong seed, jint sizeIndex, jint modifiers, jint worldTag) {
    EidolithCosmoDescV4 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
    desc.size_index = static_cast<uint32_t>(std::clamp(int(sizeIndex), 0, 6));
    desc.modifiers = static_cast<uint32_t>(modifiers & 0xF);
    desc.seed = static_cast<int64_t>(seed);
    desc.world_id[0] = 0xC0;
    desc.world_id[1] = 0x5A;
    desc.world_id[15] = static_cast<uint8_t>((worldTag & 0xFF) == 0 ? 1 : (worldTag & 0xFF));
    EidolithCosmoSessionV4* s = nullptr;
    if (eidolith_cosmo_v4_open(&desc, &s) != EIDOLITH_COSMO_OK) return 0;
    return reinterpret_cast<jlong>(s);
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoCloseSession(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return EIDOLITH_COSMO_ERR_INVALID_INPUT;
    return eidolith_cosmo_v4_close(reinterpret_cast<EidolithCosmoSessionV4*>(handle));
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoEditTile(
    JNIEnv*, jclass, jlong handle, jint x, jint y, jint cosmoMatter) {
    if (handle == 0) return EIDOLITH_COSMO_ERR_INVALID_INPUT;
    return eidolith_cosmo_v4_edit_tile(
        reinterpret_cast<EidolithCosmoSessionV4*>(handle), x, y, static_cast<uint8_t>(cosmoMatter & 0xFF));
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoSaveEhs2(
    JNIEnv* env, jclass, jlong handle, jstring dir) {
    if (handle == 0 || !dir) return EIDOLITH_COSMO_ERR_INVALID_INPUT;
    std::string p = to_string(env, dir);
    return eidolith_cosmo_v4_save_ehs2(reinterpret_cast<EidolithCosmoSessionV4*>(handle), p.c_str());
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_cosmoLoadEhs2(
    JNIEnv* env, jclass, jlong handle, jstring dir) {
    if (handle == 0 || !dir) return EIDOLITH_COSMO_ERR_INVALID_INPUT;
    std::string p = to_string(env, dir);
    return eidolith_cosmo_v4_load_ehs2(reinterpret_cast<EidolithCosmoSessionV4*>(handle), p.c_str());
}

// Renders ALL 32 native CosmoMatter IDs (0..=31) directly with zero per-frame heap alloc!
JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_renderCosmoVulkanFrame(
    JNIEnv*, jclass, jlong cosmoHandle, jint left, jint top, jint width, jint height,
    jboolean showBoundaries, jint cursorX, jint cursorY) {
    if (cosmoHandle == 0 || width <= 0 || height <= 0) return EIDOLITH_COSMO_ERR_INVALID_INPUT;
    auto* s = reinterpret_cast<EidolithCosmoSessionV4*>(cosmoHandle);
    const size_t px_count = size_t(width) * size_t(height);
    std::lock_guard<std::mutex> scratch_lk(g_scratch_mu);
    if (g_cosmo_mat_buf.size() < px_count) g_cosmo_mat_buf.resize(px_count);
    if (g_rgba_buf.size() < px_count) g_rgba_buf.resize(px_count);
    int32_t rc = eidolith_cosmo_v4_sample_rect_matter(
        s, left, top, uint32_t(width), uint32_t(height), g_cosmo_mat_buf.data(), px_count);
    if (rc != EIDOLITH_COSMO_OK) return rc;

    for (int32_t y = 0; y < height; ++y) {
        int32_t wy = top + y;
        for (int32_t x = 0; x < width; ++x) {
            int32_t wx = left + x;
            size_t i = size_t(y) * size_t(width) + size_t(x);
            uint8_t m = g_cosmo_mat_buf[i];
            int r = 0, g = 0, b = 0;
            color_for_cosmo_matter(m, wx, wy, r, g, b);
            // Contact highlight along exposed surface ledge
            if (y > 0 && m >= 3 && m <= 31 && g_cosmo_mat_buf[i - size_t(width)] == 0) {
                r = std::min(255, r + 28);
                g = std::min(255, g + 26);
                b = std::min(255, b + 20);
            }
            if (showBoundaries) {
                auto fmod = [](int a, int mod) { int v = a % mod; return v < 0 ? v + mod : v; };
                if (fmod(wx, 256) == 0 || fmod(wy, 256) == 0) { r = 248; g = 204; b = 68; }
                else if (fmod(wx, 32) == 0 || fmod(wy, 32) == 0) { r = (r * 3 + 72) / 4; g = (g * 3 + 186) / 4; b = (b * 3 + 224) / 4; }
            }
            if (wx == cursorX && wy == cursorY) { r = 255; g = 90; b = 90; }
            g_rgba_buf[i] = pack_rgba(r, g, b);
        }
    }
    std::lock_guard<std::mutex> lock(g_vk_mu);
    return g_vk.presentRgba(g_rgba_buf.data(), width, height) ? static_cast<jint>(px_count) : -1;
}

} // extern "C"
