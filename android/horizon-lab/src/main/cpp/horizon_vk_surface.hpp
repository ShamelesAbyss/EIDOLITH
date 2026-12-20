// SPDX-License-Identifier: Apache-2.0
// Direct Vulkan (VK_KHR_android_surface) presenter for EIDOLITH Horizon Lab.
// All Vulkan calls execute strictly on the caller's dedicated render thread.
#pragma once

#include <android/native_window.h>
#include <cstdint>
#include <string>

struct HorizonVkStats {
    uint64_t frames_presented;
    uint64_t swapchain_recreations;
    uint64_t swapchain_generation;
    uint64_t suboptimal_presents;
    uint64_t out_of_date_count;
    int64_t last_gpu_pass_us;   // -1 if GPU timestamps unsupported or pending
    int64_t last_cpu_upload_us;
    uint32_t swapchain_w;
    uint32_t swapchain_h;
    uint32_t active;            // 1 if direct Vulkan swapchain active, 0 otherwise
    uint32_t timestamp_supported;
    uint32_t pre_transform;     // VkSurfaceTransformFlagBitsKHR used by swapchain
    uint32_t current_transform; // Latest observed VkSurfaceTransformFlagBitsKHR
};

class HorizonVkSurface {
public:
    HorizonVkSurface();
    ~HorizonVkSurface();

    HorizonVkSurface(const HorizonVkSurface&) = delete;
    HorizonVkSurface& operator=(const HorizonVkSurface&) = delete;

    bool attach(ANativeWindow* window, int32_t width, int32_t height);
    void resize(int32_t width, int32_t height);
    void detach();

    // Uploads RGBA8 frame (src_w x src_h), pre-rotates to match swapchain
    // preTransform when supported, and presents via nearest-neighbor blit.
    // Returns true on VK_SUCCESS / VK_SUBOPTIMAL_KHR present; false if lost/missing.
    bool presentRgba(const uint32_t* pixels, int32_t src_w, int32_t src_h);

    HorizonVkStats stats() const;
    std::string deviceName() const;
    std::string lastError() const;

private:
    struct Impl;
    Impl* impl_;
};
