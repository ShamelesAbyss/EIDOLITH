// SPDX-License-Identifier: Apache-2.0
// c++ -std=c++17 -I/path/to/Vulkan-Headers/include tests/horizon_rotation.cpp -o rotation
#include "../android/horizon-lab/src/main/cpp/horizon_rotation.hpp"
#include <utility>
#include <cstdio>
#include <numeric>
#include <vector>

int main() {
    constexpr VkSurfaceTransformFlagBitsKHR turns[] = {
        VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR, VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR,
        VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR, VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR
    };
    // Distinct corners and an asymmetric top row catch opposite quarter turns.
    const uint32_t expected[4][6] = {
        {1,2,3,4,5,6}, {4,1,5,2,6,3}, {6,5,4,3,2,1}, {3,6,2,5,1,4}
    };
    for (int q = 0; q < 4; ++q) {
        const uint32_t source[] = {1,2,3,4,5,6};
        uint32_t out[6]{};
        horizon::copyWithTransform(source, 3, 2, out, turns[q]);
        for (int i = 0; i < 6; ++i) {
            if (out[i] != expected[q][i]) {
                std::fprintf(stderr, "Rotation %d index %d expected %u got %u\n",
                             q*90, i, expected[q][i], out[i]);
                return 1;
            }
        }
        for (int w : {1, 64, 127, 128, 192}) {
            const int h = w == 1 ? 5 : w * 3 / 4;
            std::vector<uint32_t> input(w*h), stage(w*h);
            std::iota(input.begin(), input.end(), 1u);
            horizon::copyWithTransform(input.data(), w, h, stage.data(), turns[q]);
            // Undo the declared transform in display coordinates. Every visible
            // cell must match the tile selected in the unrotated Android view.
            int sw = q%2 ? h : w, sh = q%2 ? w : h;
            for (int j = 0; j < sw*sh; ++j) {
                int x = j%sw, y = j/sw, width = sw, height = sh;
                for (int k = 0; k < q; ++k) {
                    int nextY = width-1-x;
                    x = y;
                    y = nextY;
                    std::swap(width, height);
                }
                if (x < 0 || x >= w || y < 0 || y >= h || stage[j] != input[y*w+x]) return 2;
            }
        }
    }
    std::puts("HORIZON_ROTATION_PASS");
}
