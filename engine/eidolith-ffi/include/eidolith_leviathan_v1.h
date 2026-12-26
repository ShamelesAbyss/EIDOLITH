/* SPDX-License-Identifier: Apache-2.0 */
#ifndef EIDOLITH_LEVIATHAN_V1_H
#define EIDOLITH_LEVIATHAN_V1_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EIDOLITH_LEVIATHAN_ABI_VERSION 1u
#define EIDOLITH_ENGINE_VERSION_MAJOR 0u
#define EIDOLITH_ENGINE_VERSION_MINOR 4u
#define EIDOLITH_ENGINE_VERSION_PATCH 0u

typedef struct EidolithLeviathanHandle EidolithLeviathanHandle;

typedef struct EidolithProjectileSpawnV1 {
    uint8_t kind;
    uint8_t element;
    uint8_t faction;
    uint8_t pierce;
    uint8_t bounces;
    uint8_t _pad[3];
    uint32_t owner_id;
    float x;
    float y;
    float vx;
    float vy;
    float damage;
    float aoe_radius;
    uint16_t life_ticks;
    uint16_t _pad2;
    uint32_t flags;
} EidolithProjectileSpawnV1;

typedef struct EidolithProjectileSnapV1 {
    uint32_t handle_index;
    uint32_t handle_gen;
    uint8_t kind;
    uint8_t element;
    uint8_t faction;
    uint8_t stuck;
    float x;
    float y;
    float vx;
    float vy;
    float radius;
} EidolithProjectileSnapV1;

typedef struct EidolithLeviathanStatsV1 {
    uint32_t abi_version;
    uint32_t active_projectiles;
    uint32_t eco_entities;
    uint32_t living_active_chunks;
    uint32_t active_particles;
    uint32_t last_terrain_transfers;
    uint32_t last_terrain_reactions;
    uint32_t quality_preset;
} EidolithLeviathanStatsV1;

/* Create/destroy an isolated Leviathan v0.4.0 native simulation runtime. */
EidolithLeviathanHandle* eidolith_leviathan_create_v1(
    uint32_t max_projectiles,
    uint32_t max_eco_entities,
    uint32_t max_particles);

void eidolith_leviathan_destroy_v1(EidolithLeviathanHandle* handle);

/* Spawn one projectile; returns 0 on success, negative on invalid args or full pool. */
int32_t eidolith_leviathan_spawn_projectile_v1(
    EidolithLeviathanHandle* handle,
    const EidolithProjectileSpawnV1* spec,
    uint32_t* out_index,
    uint32_t* out_gen);

/* Advance projectiles, living terrain, and particles by one fixed tick. */
int32_t eidolith_leviathan_step_v1(
    EidolithLeviathanHandle* handle,
    float dt_secs);

/* Snapshot active projectiles into caller-owned array; returns count written. */
int32_t eidolith_leviathan_read_projectiles_v1(
    const EidolithLeviathanHandle* handle,
    EidolithProjectileSnapV1* out_snaps,
    uint32_t cap);

/* Query runtime counters and ABI version. */
int32_t eidolith_leviathan_stats_v1(
    const EidolithLeviathanHandle* handle,
    EidolithLeviathanStatsV1* out_stats);

/* Set LUMEN II quality preset (0=Low, 1=Medium, 2=High, 3=Ultra). */
int32_t eidolith_leviathan_set_quality_v1(
    EidolithLeviathanHandle* handle,
    uint32_t preset);

/* Place one living terrain cell (matter id 0..=31). */
int32_t eidolith_leviathan_set_matter_v1(
    EidolithLeviathanHandle* handle,
    int32_t wx,
    int32_t wy,
    uint8_t matter_id,
    uint8_t protected_flag);

/* Query current ABI version number (`1`). */
uint32_t eidolith_leviathan_abi_version_v1(void);

#ifdef __cplusplus
}
#endif

#endif /* EIDOLITH_LEVIATHAN_V1_H */
