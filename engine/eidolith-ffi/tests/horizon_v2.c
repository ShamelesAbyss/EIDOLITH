/* SPDX-License-Identifier: Apache-2.0
 * C11 consumer test for EIDOLITH Horizon Runtime ABI v2.
 */
#include "eidolith_horizon_v2.h"
#include <assert.h>
#include <stdalign.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(EidolithHorizonRectV2) == 16, "rect size");
_Static_assert(alignof(EidolithHorizonBudgetV2) == 8, "budget align");
_Static_assert(offsetof(EidolithHorizonOpenDescV2, seed) == 16, "seed offset");
_Static_assert(offsetof(EidolithHorizonOpenDescV2, world_id) == 24, "world_id offset");
_Static_assert(sizeof(EidolithHorizonEditV2) == 12, "edit size");

int main(int argc, char **argv) {
    const char *store_root = (argc > 1) ? argv[1] : ".";

    /* Null / bad-version checks */
    EidolithHorizonV2 *h = NULL;
    assert(eidolith_horizon_v2_open(NULL, &h) == EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT);
    assert(eidolith_horizon_v2_is_retryable(EIDOLITH_HORIZON_V2_ERR_NOT_READY) == 1);
    assert(eidolith_horizon_v2_is_retryable(EIDOLITH_HORIZON_V2_ERR_CORRUPT) == 0);

    EidolithHorizonOpenDescV2 desc;
    memset(&desc, 0, sizeof(desc));
    desc.struct_size = sizeof(desc);
    desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.profile = EIDOLITH_HORIZON_V2_PROFILE_CONTINENTAL;
    desc.size_index = 2; /* Medium */
    desc.seed = 20261220;
    desc.world_id[0] = 0xAB;
    desc.world_id[15] = 0xCD;
    desc.worker_count = 2;
    desc.prefetch_rings = 1;
    desc.eviction_policy = 1; /* SLRU */
    desc.prefetch_strategy = 1; /* LeadingEdge */
    desc.max_history = 2;
    desc.store_root_utf8 = store_root;
    desc.budget.struct_size = sizeof(desc.budget);
    desc.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    desc.budget.total_bytes = 32ULL * 1024ULL * 1024ULL;
    desc.budget.max_resident_chunks = 64;
    desc.budget.max_edit_pages = 16;
    desc.budget.max_dirty_bytes = 8ULL * 1024ULL * 1024ULL;
    desc.budget.max_leases = 4;
    desc.budget.max_in_flight_bytes = 4ULL * 1024ULL * 1024ULL;
    desc.budget.max_ready_bytes = 4ULL * 1024ULL * 1024ULL;

    /* Bad version rejected */
    desc.abi_version = 99;
    assert(eidolith_horizon_v2_open(&desc, &h) == EIDOLITH_HORIZON_V2_ERR_BAD_VERSION);
    desc.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;

    /* Open valid world */
    assert(eidolith_horizon_v2_open(&desc, &h) == EIDOLITH_HORIZON_V2_OK);
    assert(h != NULL);

    EidolithHorizonRectV2 view = {-32, 300, 31, 363};
    uint32_t dispatched = 0;
    assert(eidolith_horizon_v2_retarget(h, view, &dispatched) == EIDOLITH_HORIZON_V2_OK);

    EidolithHorizonViewHeaderV2 hdr;
    memset(&hdr, 0, sizeof(hdr));
    /* Query required size */
    assert(eidolith_horizon_v2_acquire_view(h, view, &hdr, NULL, 0) == EIDOLITH_HORIZON_V2_OK);
    assert(hdr.required_bytes == 64u * 64u * 4u);

    uint8_t *buf = (uint8_t *)malloc(hdr.required_bytes);
    assert(buf != NULL);
    /* Short buffer check */
    assert(eidolith_horizon_v2_acquire_view(h, view, &hdr, buf, hdr.required_bytes - 1) == EIDOLITH_HORIZON_V2_ERR_SHORT_BUFFER);

    for (int i = 0; i < 500; ++i) {
        uint32_t admitted = 0;
        assert(eidolith_horizon_v2_poll(h, 64, &admitted) == EIDOLITH_HORIZON_V2_OK);
        assert(eidolith_horizon_v2_acquire_view(h, view, &hdr, buf, hdr.required_bytes) == EIDOLITH_HORIZON_V2_OK);
        if (hdr.available_tiles == hdr.total_tiles) break;
    }
    assert(hdr.available_tiles == hdr.total_tiles);

    /* Lease protection */
    uint64_t lease = 0;
    assert(eidolith_horizon_v2_acquire_lease(h, view, &lease) == EIDOLITH_HORIZON_V2_OK);
    assert(eidolith_horizon_v2_release_lease(h, lease) == EIDOLITH_HORIZON_V2_OK);

    /* Multi-region edit across x=-1..0 */
    EidolithHorizonEditV2 edits[2] = {
        {-1, 320, 8 /* Aetherstone */, {0, 0, 0}},
        { 0, 320, 9 /* Obsidian */,    {0, 0, 0}},
    };
    uint64_t acc_rev = 0;
    uint32_t changed = 0;
    assert(eidolith_horizon_v2_edit_batch(h, edits, 2, &acc_rev, &changed) == EIDOLITH_HORIZON_V2_OK);
    assert(changed == 2);

    uint64_t dur_rev = 0;
    assert(eidolith_horizon_v2_checkpoint(h, &dur_rev) == EIDOLITH_HORIZON_V2_OK);
    assert(dur_rev == 1);

    assert(eidolith_horizon_v2_close_durable(h) == EIDOLITH_HORIZON_V2_OK);

    /* Reopen and verify lazy startup + persistence */
    h = NULL;
    assert(eidolith_horizon_v2_open(&desc, &h) == EIDOLITH_HORIZON_V2_OK);
    EidolithHorizonStatsV2 stats;
    memset(&stats, 0, sizeof(stats));
    assert(eidolith_horizon_v2_stats(h, &stats) == EIDOLITH_HORIZON_V2_OK);
    assert(stats.durable_revision == 1);
    assert(stats.total_durable_edits == 2);
    assert(stats.files_opened <= 3);

    uint8_t m0 = 0, m1 = 0;
    assert(eidolith_horizon_v2_sample(h, -1, 320, &m0) == EIDOLITH_HORIZON_V2_OK);
    assert(eidolith_horizon_v2_sample(h,  0, 320, &m1) == EIDOLITH_HORIZON_V2_OK);
    assert(m0 == 8 && m1 == 9);

    assert(eidolith_horizon_v2_close_discard(h) == EIDOLITH_HORIZON_V2_OK);
    free(buf);
    puts("HORIZON_V2_C11_PASS");
    return 0;
}
