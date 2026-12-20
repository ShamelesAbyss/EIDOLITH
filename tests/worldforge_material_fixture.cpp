// SPDX-License-Identifier: Apache-2.0
#include "worldforge_material.hpp"

#include <array>
#include <cstdlib>
#include <cstdint>
#include <fstream>
#include <string>
#include <vector>

namespace material = eidolith::worldforge_material;
static_assert(material::byteCount(1, 1) == 4);
static_assert(material::byteCount(256, 256) == 262144);
static_assert(material::byteCount(256, 257) == 0);
static_assert(material::byteCount(0, 0) == 0);

int main(int argc, char** argv) {
    if (argc != 2) return 2;
    const auto fixture = [&](const char* name, std::uint32_t w, std::uint32_t h) {
        std::vector<std::uint8_t> bytes(material::byteCount(w, h));
        constexpr std::array<std::uint8_t, 5> extremes{{0, 1, 127, 254, 255}};
        for (std::size_t j = 0; j < bytes.size() / 4; ++j) {
            bytes[j * 4] = static_cast<std::uint8_t>(j % 12);
            bytes[j * 4 + 1] = extremes[(j / 12) % extremes.size()];
            bytes[j * 4 + 2] = extremes[(j / (12 * 5)) % extremes.size()];
            bytes[j * 4 + 3] = extremes[(j / (12 * 5 * 5)) % extremes.size()];
        }
        if (!material::validPlane(bytes.data(), bytes.size(), w, h)) std::abort();
        std::ofstream f(std::string(argv[1]) + "/" + name, std::ios::binary);
        f.write(reinterpret_cast<const char*>(bytes.data()), static_cast<std::streamsize>(bytes.size()));
        f.close();
        if (!f) std::abort();
    };
    const std::array<std::uint8_t, 4> air{{0, 0, 0, 0}};
    if (material::shade(air.data()) != std::array<std::uint8_t, 4>{{87, 135, 165, 255}}) return 1;
    fixture("one.bin", 1, 1);
    fixture("partial.bin", 13, 7);
    fixture("maximum.bin", 256, 256);
}
