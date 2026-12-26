/* SPDX-License-Identifier: Apache-2.0 */
#include "eidolith_noosphere.hpp"
#include <cassert>
#include <cstdio>

int main() {
    EidolithNoosphereConfigV1 cfg{};
    cfg.abi_version = EIDOLITH_NOOSPHERE_ABI_VERSION;
    cfg.struct_size = sizeof(cfg);
    cfg.world_seed = 99999ULL;
    cfg.world_width = 128;
    cfg.world_height = 128;
    cfg.max_agents = 16;
    cfg.max_resident_regions = 16;
    cfg.max_dirty_bio_chunks = 8;

    eidolith::NoosphereRuntime rt(cfg);
    assert(rt.valid());
    assert(rt.step() == 0);
    EidolithNoosphereStatsV1 s{};
    assert(rt.stats(s));
    assert(s.tick == 1ULL);
    auto ck = rt.encode_checkpoint();
    assert(!ck.empty());
    assert(rt.restore_checkpoint(ck));
    std::printf("NOOSPHERE_CPP_ABI_PASS tick=%llu checkpoint_bytes=%zu\n",
                static_cast<unsigned long long>(s.tick), ck.size());
    return 0;
}
