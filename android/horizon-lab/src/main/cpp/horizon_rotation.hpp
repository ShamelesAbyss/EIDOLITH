// SPDX-License-Identifier: Apache-2.0
#pragma once
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <vulkan/vulkan_core.h>

namespace horizon {
// preTransform describes the clockwise rotation already applied to the pixels.
// Input uses the same top-left origin as Android view-local touch coordinates.
inline void copyWithTransform(const uint32_t* src, int32_t in_w, int32_t in_h,
                       uint32_t* dst, VkSurfaceTransformFlagBitsKHR tx) {
    if (tx == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR) {
        const int32_t out_w = in_h;
        for (int32_t y = 0; y < in_h; ++y) {
            for (int32_t x = 0; x < in_w; ++x) {
                int32_t dx = in_h - 1 - y;
                int32_t dy = x;
                dst[std::size_t(dy) * std::size_t(out_w) + std::size_t(dx)] = src[std::size_t(y) * std::size_t(in_w) + std::size_t(x)];
            }
        }
    } else if (tx == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR) {
        const int32_t out_w = in_h;
        for (int32_t y = 0; y < in_h; ++y) {
            for (int32_t x = 0; x < in_w; ++x) {
                int32_t dx = y;
                int32_t dy = in_w - 1 - x;
                dst[std::size_t(dy) * std::size_t(out_w) + std::size_t(dx)] = src[std::size_t(y) * std::size_t(in_w) + std::size_t(x)];
            }
        }
    } else if (tx == VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR) {
        for (int32_t y = 0; y < in_h; ++y) {
            for (int32_t x = 0; x < in_w; ++x) {
                int32_t dx = in_w - 1 - x;
                int32_t dy = in_h - 1 - y;
                dst[std::size_t(dy) * std::size_t(in_w) + std::size_t(dx)] = src[std::size_t(y) * std::size_t(in_w) + std::size_t(x)];
            }
        }
    } else {
        std::memcpy(dst, src, std::size_t(in_w) * std::size_t(in_h) * 4);
    }
}

} // namespace horizon
