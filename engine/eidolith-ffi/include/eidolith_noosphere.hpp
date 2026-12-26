/* SPDX-License-Identifier: Apache-2.0 */
#ifndef EIDOLITH_NOOSPHERE_HPP
#define EIDOLITH_NOOSPHERE_HPP

#include "eidolith_noosphere_v1.h"
#include <cstdint>
#include <vector>

namespace eidolith {

class NoosphereRuntime {
public:
    explicit NoosphereRuntime(const EidolithNoosphereConfigV1& cfg)
        : handle_(eidolith_noosphere_create_v1(&cfg)) {}

    ~NoosphereRuntime() {
        if (handle_) {
            eidolith_noosphere_destroy_v1(handle_);
        }
    }

    NoosphereRuntime(const NoosphereRuntime&) = delete;
    NoosphereRuntime& operator=(const NoosphereRuntime&) = delete;

    NoosphereRuntime(NoosphereRuntime&& other) noexcept : handle_(other.handle_) {
        other.handle_ = nullptr;
    }

    bool valid() const { return handle_ != nullptr; }
    EidolithNoosphereHandle* raw() { return handle_; }
    const EidolithNoosphereHandle* raw() const { return handle_; }

    int32_t step() { return eidolith_noosphere_step_v1(handle_); }

    bool stats(EidolithNoosphereStatsV1& out) const {
        out.abi_version = EIDOLITH_NOOSPHERE_ABI_VERSION;
        out.struct_size = sizeof(EidolithNoosphereStatsV1);
        return eidolith_noosphere_stats_v1(handle_, &out) == EIDOLITH_NOOSPHERE_ERR_OK;
    }

    std::vector<uint8_t> encode_checkpoint() const {
        size_t needed = 0;
        if (eidolith_noosphere_encode_checkpoint_v1(handle_, nullptr, 0, &needed) != EIDOLITH_NOOSPHERE_ERR_OK) {
            return {};
        }
        std::vector<uint8_t> buf(needed);
        size_t written = 0;
        if (eidolith_noosphere_encode_checkpoint_v1(handle_, buf.data(), buf.size(), &written) != EIDOLITH_NOOSPHERE_ERR_OK) {
            return {};
        }
        buf.resize(written);
        return buf;
    }

    bool restore_checkpoint(const std::vector<uint8_t>& bytes) {
        return eidolith_noosphere_restore_checkpoint_v1(handle_, bytes.data(), bytes.size()) ==
               EIDOLITH_NOOSPHERE_ERR_OK;
    }

private:
    EidolithNoosphereHandle* handle_ = nullptr;
};

} // namespace eidolith

#endif /* EIDOLITH_NOOSPHERE_HPP */
