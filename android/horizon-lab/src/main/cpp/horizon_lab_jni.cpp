// SPDX-License-Identifier: Apache-2.0
// JNI bridge exposing EIDOLITH Horizon v2 streaming runtime to Horizon Lab.
#include "eidolith_horizon_v2.h"
#include <jni.h>
#include <cstdint>
#include <cstring>
#include <string>
#include <vector>

static std::string to_string(JNIEnv* env, jstring js) {
    if (!js) return {};
    const char* c = env->GetStringUTFChars(js, nullptr);
    std::string out = c ? c : "";
    if (c) env->ReleaseStringUTFChars(js, c);
    return out;
}

extern "C" {

JNIEXPORT jlong JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_openWorld(
    JNIEnv* env, jclass, jstring storeRoot, jlong seed, jint worldTag, jint profile) {
    std::string root = to_string(env, storeRoot);
    EidolithHorizonOpenDescV2 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.profile = static_cast<uint32_t>(profile);
    desc.size_index = 6; // Titanic
    desc.seed = static_cast<int64_t>(seed);
    desc.world_id[0] = 0xE1;
    desc.world_id[1] = 0xD0;
    desc.world_id[15] = static_cast<uint8_t>(worldTag & 0xFF);
    if (desc.world_id[15] == 0) desc.world_id[15] = 1;
    desc.worker_count = 2;
    desc.prefetch_rings = 1;
    desc.eviction_policy = 1; // Segmented LRU
    desc.prefetch_strategy = 1; // LeadingEdgeVelocity
    desc.max_history = 2;
    desc.store_root_utf8 = root.c_str();
    desc.budget.struct_size = sizeof(desc.budget);
    desc.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.budget.total_bytes = 32ULL * 1024ULL * 1024ULL;
    desc.budget.max_resident_chunks = 96;
    desc.budget.max_edit_pages = 24;
    desc.budget.max_dirty_bytes = 8ULL * 1024ULL * 1024ULL;
    desc.budget.max_leases = 4;
    desc.budget.max_in_flight_bytes = 4ULL * 1024ULL * 1024ULL;
    desc.budget.max_ready_bytes = 4ULL * 1024ULL * 1024ULL;

    EidolithHorizonV2* h = nullptr;
    int32_t rc = eidolith_horizon_v2_open(&desc, &h);
    if (rc != EIDOLITH_HORIZON_V2_OK) return 0;
    return reinterpret_cast<jlong>(h);
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_closeDurable(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    return eidolith_horizon_v2_close_durable(reinterpret_cast<EidolithHorizonV2*>(handle));
}

JNIEXPORT jint JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_stepView(
    JNIEnv* env, jclass, jlong handle, jint left, jint top, jint right, jint bottom, jbyteArray outCells) {
    if (handle == 0 || !outCells) return EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT;
    auto* h = reinterpret_cast<EidolithHorizonV2*>(handle);
    EidolithHorizonRectV2 rect{left, top, right, bottom};
    eidolith_horizon_v2_retarget(h, rect, nullptr);
    eidolith_horizon_v2_poll(h, 64, nullptr);
    EidolithHorizonViewHeaderV2 hdr{};
    jsize cap = env->GetArrayLength(outCells);
    std::vector<uint8_t> tmp(static_cast<size_t>(cap));
    int32_t rc = eidolith_horizon_v2_acquire_view(h, rect, &hdr, tmp.data(), tmp.size());
    if (rc == EIDOLITH_HORIZON_V2_OK) {
        env->SetByteArrayRegion(outCells, 0, static_cast<jsize>(hdr.required_bytes),
                                reinterpret_cast<const jbyte*>(tmp.data()));
        return static_cast<jint>(hdr.available_tiles);
    }
    return rc;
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

JNIEXPORT jlong JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_checkpoint(
    JNIEnv*, jclass, jlong handle) {
    if (handle == 0) return -1;
    uint64_t rev = 0;
    int32_t rc = eidolith_horizon_v2_checkpoint(reinterpret_cast<EidolithHorizonV2*>(handle), &rev);
    return (rc == EIDOLITH_HORIZON_V2_OK) ? static_cast<jlong>(rev) : static_cast<jlong>(rc);
}

JNIEXPORT jlongArray JNICALL
Java_com_shamelessabyss_eidolith_horizonlab_HorizonLabNative_queryStats(
    JNIEnv* env, jclass, jlong handle) {
    jlongArray arr = env->NewLongArray(10);
    if (!arr || handle == 0) return arr;
    EidolithHorizonStatsV2 s{};
    if (eidolith_horizon_v2_stats(reinterpret_cast<EidolithHorizonV2*>(handle), &s) == EIDOLITH_HORIZON_V2_OK) {
        jlong vals[10] = {
            static_cast<jlong>(s.session_gen),
            static_cast<jlong>(s.accepted_revision),
            static_cast<jlong>(s.durable_revision),
            static_cast<jlong>(s.total_durable_edits),
            static_cast<jlong>(s.resident_chunks),
            static_cast<jlong>(s.cached_edit_pages),
            static_cast<jlong>(s.dirty_edit_pages),
            static_cast<jlong>(s.peak_mem_bytes),
            static_cast<jlong>(s.files_opened),
            static_cast<jlong>(s.queue_depth),
        };
        env->SetLongArrayRegion(arr, 0, 10, vals);
    }
    return arr;
}

} // extern "C"
