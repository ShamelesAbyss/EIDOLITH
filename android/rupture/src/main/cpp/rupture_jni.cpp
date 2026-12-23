// SPDX-License-Identifier: Apache-2.0
#include <jni.h>
#include <cstddef>
#include <cstdint>
extern "C" {
void* rupture_record(int64_t seed, int32_t mode);
std::size_t rupture_len(const void*);
const uint8_t* rupture_bytes(const void*);
void rupture_release(void*);
}

extern "C" JNIEXPORT jbyteArray JNICALL
Java_com_shamelessabyss_eidolith_rupture_RuptureNative_capture(
    JNIEnv* env, jclass, jlong seed, jint mode) {
    void* const handle = rupture_record(seed, mode);
    if (!handle) return nullptr;
    const auto n = rupture_len(handle);
    const auto* bytes = rupture_bytes(handle);
    jbyteArray result = nullptr;
    if (bytes && n <= 2u * 1024u * 1024u) {
        result = env->NewByteArray(static_cast<jsize>(n));
        if (result) env->SetByteArrayRegion(result, 0, static_cast<jsize>(n),
                                             reinterpret_cast<const jbyte*>(bytes));
    }
    rupture_release(handle);
    return result;
}
