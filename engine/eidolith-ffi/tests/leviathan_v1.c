#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "eidolith_leviathan_v1.h"

int main(void) {
    assert(eidolith_leviathan_abi_version_v1() == 1u);
    EidolithLeviathanHandle* h = eidolith_leviathan_create_v1(256u, 128u, 512u);
    assert(h != NULL);

    /* Place stone floor and falling water/lava */
    assert(eidolith_leviathan_set_matter_v1(h, 4, 6, 4u, 1u) == 0); /* Stone */
    assert(eidolith_leviathan_set_matter_v1(h, 4, 5, 2u, 0u) == 0); /* Lava */
    assert(eidolith_leviathan_set_matter_v1(h, 5, 5, 1u, 0u) == 0); /* Water */

    EidolithProjectileSpawnV1 sp;
    memset(&sp, 0, sizeof(sp));
    sp.kind = 0u; /* Arrow */
    sp.element = 0u;
    sp.faction = 0u;
    sp.owner_id = 1u;
    sp.x = 0.0f;
    sp.y = 0.0f;
    sp.vx = 18.0f;
    sp.vy = 0.0f;
    sp.damage = 20.0f;
    sp.life_ticks = 120u;
    uint32_t idx = 0, gen = 0;
    assert(eidolith_leviathan_spawn_projectile_v1(h, &sp, &idx, &gen) == 0);

    for (int t = 0; t < 12; ++t) {
        assert(eidolith_leviathan_step_v1(h, 1.0f / 60.0f) >= 0);
    }

    EidolithProjectileSnapV1 snaps[4];
    int32_t n = eidolith_leviathan_read_projectiles_v1(h, snaps, 4u);
    assert(n == 1);
    assert(snaps[0].x > 2.5f);

    EidolithLeviathanStatsV1 stats;
    assert(eidolith_leviathan_stats_v1(h, &stats) == 0);
    assert(stats.abi_version == 1u);
    assert(stats.active_projectiles == 1u);
    assert(eidolith_leviathan_set_quality_v1(h, 3u) == 0);
    eidolith_leviathan_destroy_v1(h);
    printf("LEVIATHAN_C_ABI_PASS\n");
    return 0;
}
