/* SPDX-License-Identifier: Apache-2.0
 * EIDOLITH Cosmogenesis C ABI v4 (opt-in companion to WorldForge v1 & Horizon v2).
 *
 * Zero panic across ABI. Explicit struct_size, abi_version, capability bits,
 * ownership, null handling, and thread affinity.
 */
#ifndef EIDOLITH_COSMOGENESIS_V4_H
#define EIDOLITH_COSMOGENESIS_V4_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EIDOLITH_COSMO_V4_ABI_VERSION 4u

#define EIDOLITH_COSMO_OK                  0
#define EIDOLITH_COSMO_ERR_INVALID_INPUT  -1
#define EIDOLITH_COSMO_ERR_BAD_VERSION    -2
#define EIDOLITH_COSMO_ERR_BAD_DESCRIPTOR -3
#define EIDOLITH_COSMO_ERR_OUT_OF_BOUNDS  -4
#define EIDOLITH_COSMO_ERR_SHORT_BUFFER   -5
#define EIDOLITH_COSMO_ERR_IO             -6
#define EIDOLITH_COSMO_ERR_PANIC          -7

#define EIDOLITH_COSMO_MOD_HIGH_WATER   (1u << 0)
#define EIDOLITH_COSMO_MOD_OLD_BONES    (1u << 1)
#define EIDOLITH_COSMO_MOD_FAULT_SEASON (1u << 2)
#define EIDOLITH_COSMO_MOD_LONG_SHADOW  (1u << 3)

#define EIDOLITH_COSMO_CAP_35_PASSES    (1u << 0)
#define EIDOLITH_COSMO_CAP_ALCHEMY      (1u << 1)
#define EIDOLITH_COSMO_CAP_RIGID_BODIES (1u << 2)
#define EIDOLITH_COSMO_CAP_EHS2_ATOMIC  (1u << 3)
#define EIDOLITH_COSMO_CAP_OPEN_FRONTIER (1u << 4)

typedef struct EidolithCosmoSessionV4 EidolithCosmoSessionV4;

typedef struct EidolithCosmoDescV4 {
    uint32_t struct_size;
    uint32_t abi_version;
    uint32_t size_index;   /* 0=Tiny .. 6=Titanic */
    uint32_t modifiers;    /* EIDOLITH_COSMO_MOD_* bitmask */
    int64_t  seed;
    uint8_t  world_id[16]; /* nonzero durable save ID */
} EidolithCosmoDescV4;

typedef struct EidolithCosmoPlanSummaryV4 {
    uint32_t struct_size;
    uint32_t abi_version;
    uint64_t fingerprint;
    int32_t  width;
    int32_t  height;
    int32_t  sea_y;
    int32_t  spawn_x;
    int32_t  spawn_y;
    uint32_t region_count;
    uint32_t fault_count;
    uint32_t reservoir_count;
    uint32_t tunnel_count;
    uint32_t structures_accepted;
    uint32_t structures_rejected;
    uint32_t plan_bytes;
    uint32_t capabilities;
} EidolithCosmoPlanSummaryV4;

typedef struct EidolithCosmoCellV4 {
    uint8_t  matter;       /* CosmoMatter 0..31 */
    uint8_t  family;       /* TerrainFamily 0..6 */
    uint8_t  void_kind;    /* VoidKind 0..4 */
    uint8_t  habitat;      /* SubsurfaceHabitat 0..5 */
    int32_t  surface_y;
    int32_t  fault_offset_y;
    uint16_t heat;         /* 0..4096 */
    uint16_t moisture;     /* 0..4096 */
    uint8_t  on_shell_band;
    uint8_t  inside_reservoir;
    uint16_t reserved;
} EidolithCosmoCellV4;

int32_t eidolith_cosmo_v4_open(
    const EidolithCosmoDescV4 *desc,
    EidolithCosmoSessionV4 **out_session);

int32_t eidolith_cosmo_v4_close(EidolithCosmoSessionV4 *session);

int32_t eidolith_cosmo_v4_plan_summary(
    const EidolithCosmoSessionV4 *session,
    EidolithCosmoPlanSummaryV4 *out_summary);

int32_t eidolith_cosmo_v4_sample_cell(
    const EidolithCosmoSessionV4 *session,
    int32_t x,
    int32_t y,
    EidolithCosmoCellV4 *out_cell);

/* Pack a row-major viewport of CosmoMatter IDs (0..31, 255=out of bounds). */
int32_t eidolith_cosmo_v4_sample_rect_matter(
    const EidolithCosmoSessionV4 *session,
    int32_t left,
    int32_t top,
    uint32_t width,
    uint32_t height,
    uint8_t *out_matter,
    size_t out_cap);

int32_t eidolith_cosmo_v4_edit_tile(
    EidolithCosmoSessionV4 *session,
    int32_t x,
    int32_t y,
    uint8_t cosmo_matter);

int32_t eidolith_cosmo_v4_sim_step(
    EidolithCosmoSessionV4 *session,
    uint32_t ticks,
    uint64_t *out_sim_tick,
    uint32_t *out_moves,
    uint32_t *out_reactions);

int32_t eidolith_cosmo_v4_save_ehs2(
    const EidolithCosmoSessionV4 *session,
    const char *dir_utf8);

int32_t eidolith_cosmo_v4_load_ehs2(
    EidolithCosmoSessionV4 *session,
    const char *dir_utf8);

int32_t eidolith_cosmo_v4_pass_digest(
    const EidolithCosmoSessionV4 *session,
    int32_t x,
    int32_t y,
    uint32_t pass_index,
    uint64_t *out_digest,
    uint32_t *out_halo_radius);

/* Trace discrete terrain acoustics between source and listener against live edited world state. */
int32_t eidolith_cosmo_v4_trace_acoustics(
    const EidolithCosmoSessionV4 *session,
    int32_t src_x,
    int32_t src_y,
    int32_t dst_x,
    int32_t dst_y,
    uint32_t *out_occlusion_milli,
    uint32_t *out_enclosure_milli,
    uint32_t *out_occluded_tiles);

#ifdef __cplusplus
}
#endif

#endif /* EIDOLITH_COSMOGENESIS_V4_H */
