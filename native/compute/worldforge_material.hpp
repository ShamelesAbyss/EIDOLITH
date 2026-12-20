// SPDX-License-Identifier: Apache-2.0
#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>

namespace eidolith::worldforge_material {
constexpr std::uint32_t kMaximumSide = 256;
constexpr std::uint32_t kCellBytes = 4;
constexpr std::uint32_t kWorkgroupSize = 64;
constexpr std::array<std::array<std::uint32_t, 3>, 12> kPalette{{
    {111, 172, 210}, {19, 103, 157}, {240, 82, 26}, {122, 80, 55},
    {103, 110, 126}, {192, 220, 235}, {72, 166, 158}, {204, 169, 104},
    {107, 137, 196}, {49, 38, 63}, {36, 31, 47}, {43, 53, 71},
}};

// Validate dimensions *before* multiplying, including on 32-bit hosts.
constexpr std::size_t byteCount(std::uint32_t w, std::uint32_t h) {
    if (w == 0 || h == 0 || w > kMaximumSide || h > kMaximumSide) return 0;
    return static_cast<std::size_t>(w) * h * kCellBytes;
}

inline bool validPlane(const std::uint8_t* bytes, std::size_t size,
                       std::uint32_t w, std::uint32_t h) {
    if (!bytes || size == 0 || size != byteCount(w, h)) return false;
    for (std::size_t i = 0; i < size; i += kCellBytes) {
        if (bytes[i] >= kPalette.size()) return false;
    }
    return true;
}

inline std::array<std::uint8_t, 4> shade(const std::uint8_t* cell) {
    const auto material = cell[0];
    if (material >= kPalette.size()) return {255, 0, 255, 255};
    const unsigned moisture = cell[1], light = cell[2], geology = cell[3];
    const bool illuminated = material == 0 || material == 2;
    const unsigned value = illuminated ? 200u + light / 5u : 80u + light * 175u / 255u;
    const std::array<unsigned, 3> tint{{geology / 5u, moisture / 6u,
                                        moisture / 4u + geology / 10u}};
    std::array<std::uint8_t, 4> out{{0, 0, 0, 255}};
    for (std::size_t c = 0; c < 3; ++c) {
        out[c] = static_cast<std::uint8_t>(std::min(
            ((kPalette[material][c] + tint[c]) * value + 127u) / 255u, 255u));
    }
    return out;
}
} // namespace eidolith::worldforge_material
