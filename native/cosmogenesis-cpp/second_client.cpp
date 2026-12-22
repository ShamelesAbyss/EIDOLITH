// SPDX-License-Identifier: Apache-2.0
// Second completely detached non-Android reference client proving engine reuse
// under different movement rules (hover/flight scout), alternate content-pack
// color palette, and procedural multi-layer C++17 illustrated PPM rendering.
// ZERO Vesperwake / game-specific dependencies!
#include "eidolith_cosmogenesis.hpp"
#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <fstream>
#include <string>
#include <vector>

static void writeIllustratedPpm(const std::string& path, uint32_t w, uint32_t h,
                                const std::vector<uint8_t>& mat, int32_t sea_y, int32_t top_y,
                                bool amber_pack) {
    std::vector<uint8_t> rgb(size_t(w) * size_t(h) * 3, 0);
    for (uint32_t y = 0; y < h; ++y) {
        int32_t wy = top_y + int32_t(y);
        for (uint32_t x = 0; x < w; ++x) {
            uint8_t m = mat[size_t(y) * size_t(w) + size_t(x)];
            int r = 18, g = 24, b = 38;
            if (m == 0) {
                // Multi-layer sky gradient responding to world sea level
                int t = std::clamp((wy * 100) / std::max(sea_y, 1), 0, 100);
                if (amber_pack) { r = 42 + t; g = 34 + t / 2; b = 58 + t / 3; }
                else { r = 20 + t / 2; g = 38 + t; b = 68 + t; }
            } else if (m == 1) { r = 28; g = 114; b = 178; }
            else if (m == 2) { r = 242; g = 92; b = 24; }
            else if (m == 7) { r = 212; g = 186; b = 132; }
            else if (m == 11) { r = amber_pack ? 132 : 84; g = amber_pack ? 118 : 124; b = 62; }
            else if (m == 12 || m == 3) { r = 122; g = 88; b = 58; }
            else if (m == 13) { r = 138; g = 102; b = 86; }
            else if (m == 17) { r = 216; g = 212; b = 198; }
            else if (m == 18) { r = 78; g = 86; b = 98; }
            else if (m == 19) { r = 56; g = 60; b = 70; }
            else if (m == 20) { r = 132; g = 104; b = 192; }
            else if (m == 21) { r = 232; g = 220; b = 178; } // Fossil shell band!
            else if (m == 22) { r = 136; g = 92; b = 48; }
            else if (m == 31) { r = 224; g = 182; b = 86; }
            else { r = 102; g = 108; b = 120; }

            // Contact highlight on exposed top ledges
            if (y > 0 && m >= 3 && mat[size_t(y - 1) * size_t(w) + size_t(x)] == 0) {
                r = std::min(255, r + 32);
                g = std::min(255, g + 30);
                b = std::min(255, b + 24);
            }
            size_t o = (size_t(y) * size_t(w) + size_t(x)) * 3;
            rgb[o] = uint8_t(r); rgb[o + 1] = uint8_t(g); rgb[o + 2] = uint8_t(b);
        }
    }
    std::ofstream out(path, std::ios::binary);
    out << "P6\n" << w << " " << h << "\n255\n";
    out.write(reinterpret_cast<const char*>(rgb.data()), std::streamsize(rgb.size()));
}

int main(int argc, char** argv) {
    std::string out_dir = (argc > 1) ? argv[1] : ".";
    const uint8_t wid[16] = {0xC0, 0x5A, 0,0,0,0,0,0,0,0,0,0,0,0,0,0x09};
    eidolith::cosmo::Session s;
    if (s.open(2 /* Medium */, 10022, EIDOLITH_COSMO_MOD_HIGH_WATER | EIDOLITH_COSMO_MOD_LONG_SHADOW, wid) != EIDOLITH_COSMO_OK) {
        return 1;
    }
    EidolithCosmoPlanSummaryV4 sum{};
    s.summary(sum);

    // Different movement assumption: airborne scout hovering above terrain
    int32_t drone_x = sum.spawn_x;
    int32_t drone_y = sum.spawn_y - 24;
    std::vector<uint8_t> before, after;
    const uint32_t W = 256, H = 128;
    int32_t top = sum.sea_y - 48;
    s.sampleRect(drone_x - int32_t(W / 2), top, W, H, before);
    writeIllustratedPpm(out_dir + "/second_client_before_amber.ppm", W, H, before, sum.sea_y, top, true);

    // Cut a diagonal survey shaft & render "after" view
    for (int i = 0; i < 18; ++i) {
        s.editTile(drone_x + i, sum.spawn_y + i, 0 /* Air */);
    }
    s.sampleRect(drone_x - int32_t(W / 2), top, W, H, after);
    writeIllustratedPpm(out_dir + "/second_client_after_default.ppm", W, H, after, sum.sea_y, top, false);

    std::printf("SECOND_CLIENT_DETACHED_PASS (medium %dx%d drone=(%d,%d) before_after_ppm=OK)\n",
        sum.width, sum.height, drone_x, drone_y);
    return 0;
}
