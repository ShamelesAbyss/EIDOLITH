// SPDX-License-Identifier: Apache-2.0
// Interactive C++17 First-Ten-Minutes Survey Probe Client (standalone SDK consumer).
// Exercises: descriptor -> plan summary -> zoomed tile continuity -> survey probe
// movement with real collision -> excavate wet clay -> step Alchemy ticks ->
// save EHS2 -> switch to same-seed twin (untouched) -> reopen edited world!
#include "eidolith_cosmogenesis.hpp"
#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

static uint8_t COSMO_IS_SOLID(uint8_t m) {
    return (m >= 3 && m <= 23 && m != 0 && m != 1 && m != 2) || m >= 28;
}

int main(int argc, char** argv) {
    std::string store_dir = (argc > 1) ? argv[1] : "./cosmo_probe_store";
    const uint8_t world_a[16] = {0xA1, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0,0,0,0,0,0,0,1};
    const uint8_t world_b[16] = {0xB2, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0,0,0,0,0,0,0,2};
    const int64_t seed = -71432969;

    // 1. Open World A (Cosmogenesis Titanic)
    eidolith::cosmo::Session a;
    if (a.open(6 /* Titanic */, seed, EIDOLITH_COSMO_MOD_FAULT_SEASON, world_a) != EIDOLITH_COSMO_OK) {
        std::fprintf(stderr, "FAIL: open World A\n");
        return 1;
    }
    EidolithCosmoPlanSummaryV4 sum{};
    a.summary(sum);
    std::printf("World A opened: %dx%d sea=%d spawn=(%d,%d) faults=%u reservoirs=%u plan=%uB\n",
        sum.width, sum.height, sum.sea_y, sum.spawn_x, sum.spawn_y,
        sum.fault_count, sum.reservoir_count, sum.plan_bytes);

    // 2. Move survey probe with real solid collision (never fly through stone!)
    int32_t px = sum.spawn_x;
    int32_t py = sum.spawn_y;
    for (int step = 0; step < 8; ++step) {
        EidolithCosmoCellV4 ahead{};
        a.sample(px + 1, py, ahead);
        if (!COSMO_IS_SOLID(ahead.matter)) {
            px += 1;
        }
    }

    // 3. Excavate & place a barrier, then step physics
    const int32_t edit_x = px;
    const int32_t edit_y = py + 4;
    a.editTile(edit_x, edit_y, 13 /* WetClay */);
    a.editTile(edit_x + 1, edit_y, 7 /* Sand */);
    uint64_t sim_tick = 0;
    uint32_t moves = 0, reacts = 0;
    a.step(4, sim_tick, moves, reacts);

    // 4. Save atomically to EHS2
    if (a.save(store_dir) != EIDOLITH_COSMO_OK) {
        std::fprintf(stderr, "FAIL: save EHS2\n");
        return 2;
    }

    // 5. Switch to same-seed twin World B -> MUST be untouched!
    eidolith::cosmo::Session twin;
    if (twin.open(6, seed, EIDOLITH_COSMO_MOD_FAULT_SEASON, world_b) != EIDOLITH_COSMO_OK) {
        std::fprintf(stderr, "FAIL: open twin B\n");
        return 3;
    }
    EidolithCosmoCellV4 cell_a{}, cell_b{};
    a.sample(edit_x, edit_y, cell_a);
    twin.sample(edit_x, edit_y, cell_b);
    if (cell_a.matter != 13) {
        std::fprintf(stderr, "FAIL: edit missing in World A (got %u)\n", cell_a.matter);
        return 4;
    }
    if (cell_b.matter == 13) {
        std::fprintf(stderr, "FAIL: twin World B leaked World A edit!\n");
        return 5;
    }

    // 6. Reopen fresh session on World A & verify edit persisted
    eidolith::cosmo::Session reopened;
    reopened.open(6, seed, EIDOLITH_COSMO_MOD_FAULT_SEASON, world_a);
    if (reopened.load(store_dir) != EIDOLITH_COSMO_OK) {
        std::fprintf(stderr, "FAIL: load EHS2\n");
        return 6;
    }
    EidolithCosmoCellV4 cell_r{};
    reopened.sample(edit_x, edit_y, cell_r);
    if (cell_r.matter != 13) {
        std::fprintf(stderr, "FAIL: reopened edit mismatch (got %u)\n", cell_r.matter);
        return 7;
    }

    std::printf("COSMOGENESIS_PROBE_CPP17_PASS (tick=%llu moves=%u reacts=%u probe=(%d,%d))\n",
        (unsigned long long)sim_tick, moves, reacts, px, py);
    return 0;
}
