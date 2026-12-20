// SPDX-License-Identifier: Apache-2.0
// Independent C++17 consumer linking ONLY against the staged Horizon v2 SDK.
// Zero reach-through into Cargo sources or private engine headers.
#include "eidolith_horizon_v2.h"

#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

static void require(bool cond, const char* msg) {
    if (!cond) {
        std::fprintf(stderr, "FAIL: %s\n", msg);
        std::exit(1);
    }
}

int main(int argc, char** argv) {
    const std::string store_root = (argc > 1) ? argv[1] : ".";

    EidolithHorizonOpenDescV2 desc{};
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.profile = EIDOLITH_HORIZON_V2_PROFILE_CONTINENTAL;
    desc.size_index = 6; // Titanic
    desc.seed = 90012026;
    desc.world_id[0] = 0x51;
    desc.world_id[1] = 0xE7;
    desc.worker_count = 4;
    desc.prefetch_rings = 1;
    desc.eviction_policy = 1;
    desc.prefetch_strategy = 1;
    desc.max_history = 2;
    desc.store_root_utf8 = store_root.c_str();
    desc.budget.struct_size = sizeof(desc.budget);
    desc.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.budget.total_bytes = 32ULL * 1024ULL * 1024ULL;
    desc.budget.max_resident_chunks = 64;
    desc.budget.max_edit_pages = 16;
    desc.budget.max_dirty_bytes = 8ULL * 1024ULL * 1024ULL;
    desc.budget.max_leases = 4;
    desc.budget.max_in_flight_bytes = 4ULL * 1024ULL * 1024ULL;
    desc.budget.max_ready_bytes = 4ULL * 1024ULL * 1024ULL;

    // Session 1: cut a 5-step stair across region boundary x = -1..0
    EidolithHorizonV2* h = nullptr;
    require(eidolith_horizon_v2_open(&desc, &h) == EIDOLITH_HORIZON_V2_OK, "open session 1");

    EidolithHorizonRectV2 view{-16, 1200, 15, 1231};
    require(eidolith_horizon_v2_retarget(h, view, nullptr) == EIDOLITH_HORIZON_V2_OK, "retarget");

    EidolithHorizonViewHeaderV2 hdr{};
    require(eidolith_horizon_v2_acquire_view(h, view, &hdr, nullptr, 0) == EIDOLITH_HORIZON_V2_OK, "query view");
    std::vector<uint8_t> pixels(hdr.required_bytes);
    for (int i = 0; i < 1000; ++i) {
        eidolith_horizon_v2_poll(h, 64, nullptr);
        require(eidolith_horizon_v2_acquire_view(h, view, &hdr, pixels.data(), pixels.size()) == EIDOLITH_HORIZON_V2_OK, "acquire view");
        if (hdr.available_tiles == hdr.total_tiles) break;
    }
    require(hdr.available_tiles == hdr.total_tiles, "viewport became ready");

    std::vector<EidolithHorizonEditV2> stair;
    for (int step = -2; step <= 2; ++step) {
        stair.push_back(EidolithHorizonEditV2{step, 1210 - step, 8 /* Aetherstone */, {0, 0, 0}});
    }
    uint64_t acc = 0, dur = 0;
    uint32_t changed = 0;
    require(eidolith_horizon_v2_edit_batch(h, stair.data(), stair.size(), &acc, &changed) == EIDOLITH_HORIZON_V2_OK, "edit stair");
    require(changed == stair.size(), "all stair steps changed");
    require(eidolith_horizon_v2_checkpoint(h, &dur) == EIDOLITH_HORIZON_V2_OK, "checkpoint");
    require(dur == 1, "durable rev 1");
    require(eidolith_horizon_v2_close_durable(h) == EIDOLITH_HORIZON_V2_OK, "close durable");

    // Session 2: reopen cold, check lazy startup, and verify every step of the stair
    h = nullptr;
    require(eidolith_horizon_v2_open(&desc, &h) == EIDOLITH_HORIZON_V2_OK, "open session 2");
    EidolithHorizonStatsV2 stats{};
    require(eidolith_horizon_v2_stats(h, &stats) == EIDOLITH_HORIZON_V2_OK, "stats");
    require(stats.files_opened <= 3, "lazy startup opened <= 3 files");
    require(stats.total_durable_edits == 5, "exact edit count");
    for (int step = -2; step <= 2; ++step) {
        uint8_t mat = 0;
        require(eidolith_horizon_v2_sample(h, step, 1210 - step, &mat) == EIDOLITH_HORIZON_V2_OK, "sample step");
        require(mat == 8, "stair step survived restart");
    }
    require(eidolith_horizon_v2_close_discard(h) == EIDOLITH_HORIZON_V2_OK, "close discard");

    std::puts("HORIZON_V2_CPP17_STAGED_PASS");
    return 0;
}
