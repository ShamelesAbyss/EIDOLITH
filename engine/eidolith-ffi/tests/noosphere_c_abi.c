/* SPDX-License-Identifier: Apache-2.0 */
#include "eidolith_noosphere_v1.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    assert(eidolith_noosphere_abi_version_v1() == 1u);

    EidolithNoosphereConfigV1 cfg = {0};
    cfg.abi_version = EIDOLITH_NOOSPHERE_ABI_VERSION;
    cfg.struct_size = sizeof(cfg);
    cfg.world_seed = 20261226ULL;
    cfg.world_width = 256;
    cfg.world_height = 256;
    cfg.max_agents = 64;
    cfg.max_resident_regions = 32;
    cfg.max_dirty_bio_chunks = 16;

    /* Null safety checks */
    assert(eidolith_noosphere_create_v1(NULL) == NULL);
    assert(eidolith_noosphere_step_v1(NULL) == EIDOLITH_NOOSPHERE_ERR_NULL);

    EidolithNoosphereHandle* h = eidolith_noosphere_create_v1(&cfg);
    assert(h != NULL);

    uint32_t idx = 0, gen = 0;
    assert(eidolith_noosphere_spawn_agent_v1(h, 1001ULL, 15, 10, 1, &idx, &gen) == 0);
    assert(eidolith_noosphere_set_water_v1(h, 15, 10, 20, 600) == 0);
    assert(eidolith_noosphere_set_water_v1(h, 16, 10, 10, 0) == 0);

    float inputs[4] = {0.5f, -0.25f, 0.8f, 0.1f};
    float scores[4] = {0};
    uint32_t action = 0;
    assert(eidolith_noosphere_infer_agent_v1(h, idx, gen, inputs, 4, scores, 4, &action) == 0);
    assert(action < 4u);
    assert(eidolith_noosphere_learn_agent_v1(h, idx, gen, action, 0.75f) == 0);

    /* Stale generation rejected */
    assert(eidolith_noosphere_infer_agent_v1(h, idx, gen + 1, inputs, 4, scores, 4, &action) != 0);

    /* HEREDITAS v1 deterministic recombination */
    uint16_t pa[4] = {100, 200, 300, 400};
    uint16_t pb[4] = {500, 600, 700, 800};
    uint16_t c1[4] = {0}, c2[4] = {0};
    assert(eidolith_noosphere_recombine_traits_v1(42ULL, 7ULL, pa, pb, 4, c1) == 0);
    assert(eidolith_noosphere_recombine_traits_v1(42ULL, 7ULL, pa, pb, 4, c2) == 0);
    for (int i = 0; i < 4; ++i) assert(c1[i] == c2[i]);

    assert(eidolith_noosphere_step_v1(h) == 0);

    EidolithNoosphereStatsV1 stats = {0};
    assert(eidolith_noosphere_stats_v1(h, &stats) == 0);
    assert(stats.tick == 1ULL);
    assert(stats.live_agents == 1u);
    assert(stats.expected_water_mass == 600);

    /* Two-call capacity-query APIs */
    size_t edge_len = 0;
    assert(eidolith_noosphere_inspect_edges_v1(h, idx, gen, NULL, 0, &edge_len) == 0);
    assert(edge_len > 0);
    EidolithSampledEdgeV1* edges = (EidolithSampledEdgeV1*)malloc(edge_len * sizeof(EidolithSampledEdgeV1));
    assert(edges != NULL);
    assert(eidolith_noosphere_inspect_edges_v1(h, idx, gen, edges, 1, &edge_len) == EIDOLITH_NOOSPHERE_ERR_BUFFER_TOO_SMALL);
    assert(eidolith_noosphere_inspect_edges_v1(h, idx, gen, edges, edge_len, &edge_len) == 0);
    free(edges);

    size_t ck_len = 0;
    assert(eidolith_noosphere_encode_checkpoint_v1(h, NULL, 0, &ck_len) == 0);
    assert(ck_len > 0);
    uint8_t* ck = (uint8_t*)malloc(ck_len);
    assert(ck != NULL);
    assert(eidolith_noosphere_encode_checkpoint_v1(h, ck, ck_len, &ck_len) == 0);
    assert(eidolith_noosphere_restore_checkpoint_v1(h, ck, ck_len) == 0);
    /* Corrupt checkpoint must fail without modifying live state */
    ck[0] ^= 0xFF;
    assert(eidolith_noosphere_restore_checkpoint_v1(h, ck, ck_len) == EIDOLITH_NOOSPHERE_ERR_CORRUPT);
    free(ck);

    eidolith_noosphere_destroy_v1(h);
    printf("NOOSPHERE_C_ABI_PASS edges=%zu checkpoint_bytes=%zu\n", edge_len, ck_len);
    return 0;
}
