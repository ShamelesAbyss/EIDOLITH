// SPDX-License-Identifier: Apache-2.0
// Noncopyable RAII C++17 owner wrapper for EIDOLITH Cosmogenesis C ABI v4.
#pragma once

#include "eidolith_cosmogenesis_v4.h"
#include <cstdint>
#include <string>
#include <vector>

namespace eidolith::cosmo {

class Session final {
public:
    Session() = default;
    ~Session() { reset(); }

    Session(const Session&) = delete;
    Session& operator=(const Session&) = delete;

    Session(Session&& other) noexcept : handle_(other.handle_) { other.handle_ = nullptr; }
    Session& operator=(Session&& other) noexcept {
        if (this != &other) {
            reset();
            handle_ = other.handle_;
            other.handle_ = nullptr;
        }
        return *this;
    }

    int32_t open(uint32_t size_index, int64_t seed, uint32_t modifiers, const uint8_t world_id[16]) {
        reset();
        EidolithCosmoDescV4 desc{};
        desc.struct_size = sizeof(desc);
        desc.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
        desc.size_index = size_index;
        desc.modifiers = modifiers;
        desc.seed = seed;
        for (int i = 0; i < 16; ++i) desc.world_id[i] = world_id[i];
        return eidolith_cosmo_v4_open(&desc, &handle_);
    }

    void reset() noexcept {
        if (handle_) {
            eidolith_cosmo_v4_close(handle_);
            handle_ = nullptr;
        }
    }

    bool valid() const noexcept { return handle_ != nullptr; }

    int32_t summary(EidolithCosmoPlanSummaryV4& out) const {
        out.struct_size = sizeof(out);
        out.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
        return eidolith_cosmo_v4_plan_summary(handle_, &out);
    }

    int32_t sample(int32_t x, int32_t y, EidolithCosmoCellV4& out) const {
        return eidolith_cosmo_v4_sample_cell(handle_, x, y, &out);
    }

    int32_t sampleRect(int32_t left, int32_t top, uint32_t w, uint32_t h, std::vector<uint8_t>& out) const {
        out.resize(static_cast<size_t>(w) * static_cast<size_t>(h));
        return eidolith_cosmo_v4_sample_rect_matter(handle_, left, top, w, h, out.data(), out.size());
    }

    int32_t editTile(int32_t x, int32_t y, uint8_t matter) {
        return eidolith_cosmo_v4_edit_tile(handle_, x, y, matter);
    }

    int32_t step(uint32_t ticks, uint64_t& out_tick, uint32_t& out_moves, uint32_t& out_reactions) {
        return eidolith_cosmo_v4_sim_step(handle_, ticks, &out_tick, &out_moves, &out_reactions);
    }

    int32_t save(const std::string& dir) const {
        return eidolith_cosmo_v4_save_ehs2(handle_, dir.c_str());
    }

    int32_t load(const std::string& dir) {
        return eidolith_cosmo_v4_load_ehs2(handle_, dir.c_str());
    }

private:
    EidolithCosmoSessionV4* handle_ = nullptr;
};

} // namespace eidolith::cosmo
