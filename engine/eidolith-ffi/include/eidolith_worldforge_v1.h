#ifndef EIDOLITH_WORLDFORGE_V1_H
#define EIDOLITH_WORLDFORGE_V1_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct WorldForgeV1 WorldForgeV1;
typedef struct WorldForgeSpecV1 {
    uint32_t abi_version; /* must be 1 */
    uint32_t size_index; /* Tiny..Titanic, 0..6 */
    int64_t seed;
    uint8_t world_id[16]; /* nonzero durable slot ID, distinct from seed */
    uint32_t chunk_limit;
    uint32_t edit_limit;
} WorldForgeSpecV1;
typedef struct WorldForgeRectV1 {
    int32_t left, top, right, bottom; /* inclusive, 128x128 maximum */
} WorldForgeRectV1;
/* One owner thread, no overlapping calls. Close exactly once. Existing
 * VSPR data must go through its legacy reader. New slots pass NULL,0. */
WorldForgeV1 *eidolith_worldforge_open_v1(const WorldForgeSpecV1 *, const uint8_t *, size_t);
/* Explicit generator selection: 1 Classic, 2 Continental. */
WorldForgeV1 *eidolith_worldforge_open_profile_v1(const WorldForgeSpecV1 *, uint32_t, const uint8_t *, size_t);
void eidolith_worldforge_close_v1(WorldForgeV1 *);
/* 1 ready, 0 pending, negative error. */
int32_t eidolith_worldforge_advance_v1(WorldForgeV1 *, WorldForgeRectV1, uint32_t);
/* Explicit host palette in GENESIS Matter order (air, water, lava, soil,
 * stone, ice, reef, sand, aetherstone, obsidian, bedrock). Returns byte count,
 * 0 if not ready, or negative error. No output written on nonpositive result.
 * Deposits are not exposed by this baseline palette bridge. */
int32_t eidolith_worldforge_project_v1(const WorldForgeV1 *, WorldForgeRectV1,
                                      const uint8_t palette[11], uint8_t *, size_t);
int32_t eidolith_worldforge_edit_v1(WorldForgeV1 *, int32_t, int32_t, uint8_t);
int32_t eidolith_worldforge_save_v1(const WorldForgeV1 *, uint8_t *, size_t);
#ifdef __cplusplus
}
#endif
#endif
