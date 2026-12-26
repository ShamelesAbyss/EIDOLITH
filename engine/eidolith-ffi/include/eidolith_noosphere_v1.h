/* SPDX-License-Identifier: Apache-2.0 */
#ifndef EIDOLITH_NOOSPHERE_V1_H
#define EIDOLITH_NOOSPHERE_V1_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EIDOLITH_NOOSPHERE_ABI_VERSION 1u
#define EIDOLITH_NOOSPHERE_ERR_OK 0
#define EIDOLITH_NOOSPHERE_ERR_NULL -1
#define EIDOLITH_NOOSPHERE_ERR_BAD_ARG -2
#define EIDOLITH_NOOSPHERE_ERR_FULL -3
#define EIDOLITH_NOOSPHERE_ERR_BUFFER_TOO_SMALL -4
#define EIDOLITH_NOOSPHERE_ERR_CORRUPT -5
#define EIDOLITH_NOOSPHERE_ERR_PANIC -6

/* Opaque, generation-checked NOOSPHERE runtime handle owned by the host. */
typedef struct EidolithNoosphereHandle EidolithNoosphereHandle;

/* Fixed-width POD configuration passed to `eidolith_noosphere_create_v1`. */
typedef struct EidolithNoosphereConfigV1 {
    uint32_t abi_version;
    uint32_t struct_size;
    uint64_t world_seed;
    int32_t world_width;
    int32_t world_height;
    uint32_t max_agents;
    uint32_t max_resident_regions;
    uint32_t max_dirty_bio_chunks;
    uint32_t _reserved;
} EidolithNoosphereConfigV1;

/* Fixed-width POD summary returned by `eidolith_noosphere_stats_v1`. */
typedef struct EidolithNoosphereStatsV1 {
    uint32_t abi_version;
    uint32_t struct_size;
    uint64_t tick;
    uint64_t state_hash;
    uint32_t live_agents;
    uint32_t resident_regions;
    uint32_t dirty_bio_chunks;
    uint32_t full_entities;
    uint32_t reduced_entities;
    uint32_t dormant_entities;
    uint64_t aggregated_pop_estimate;
    int64_t expected_water_mass;
    uint64_t tracked_total_bytes;
} EidolithNoosphereStatsV1;

/* Read-only sampled edge packet for Neural Observatory hosts. */
typedef struct EidolithSampledEdgeV1 {
    uint8_t layer;
    uint8_t _pad;
    uint16_t src;
    uint16_t dst;
    uint16_t _pad2;
    float base_weight;
    float delta_weight;
} EidolithSampledEdgeV1;

/* Return ABI version (1). */
uint32_t eidolith_noosphere_abi_version_v1(void);

/* Create/destroy an isolated NOOSPHERE runtime (never shares global state). */
EidolithNoosphereHandle* eidolith_noosphere_create_v1(
    const EidolithNoosphereConfigV1* config);
void eidolith_noosphere_destroy_v1(EidolithNoosphereHandle* handle);

/* Spawn an adaptive agent with a CORTEX brain, HYPERION entity & MNEMOSYNE bank. */
int32_t eidolith_noosphere_spawn_agent_v1(
    EidolithNoosphereHandle* handle,
    uint64_t stable_id,
    int32_t x,
    int32_t y,
    uint8_t allocate_plasticity,
    uint32_t* out_slot_index,
    uint32_t* out_slot_gen);

/* Advance one deterministic tick across BIOSPHERE II + HYPERION. */
int32_t eidolith_noosphere_step_v1(EidolithNoosphereHandle* handle);

/* Run single-agent observe -> infer -> propose action (masked). */
int32_t eidolith_noosphere_infer_agent_v1(
    EidolithNoosphereHandle* handle,
    uint32_t slot_index,
    uint32_t slot_gen,
    const float* inputs,
    size_t input_len,
    float* out_scores,
    size_t score_cap,
    uint32_t* out_selected_action);

/* Commit executed action & bounded reward in [-1, 1] and apply budgeted learning. */
int32_t eidolith_noosphere_learn_agent_v1(
    EidolithNoosphereHandle* handle,
    uint32_t slot_index,
    uint32_t slot_gen,
    uint32_t executed_action,
    float reward);

/* Recombine two parent numeric traits deterministically via HEREDITAS v1. */
int32_t eidolith_noosphere_recombine_traits_v1(
    uint64_t world_seed,
    uint64_t birth_ordinal,
    const uint16_t* parent_a,
    const uint16_t* parent_b,
    size_t count,
    uint16_t* out_child);

/* Set water milli-units in BIOSPHERE II top-down elevation grid. */
int32_t eidolith_noosphere_set_water_v1(
    EidolithNoosphereHandle* handle,
    int32_t x,
    int32_t y,
    int16_t elevation,
    uint16_t water);

/* Query bounded simulation stats (read-only). */
int32_t eidolith_noosphere_stats_v1(
    const EidolithNoosphereHandle* handle,
    EidolithNoosphereStatsV1* out_stats);

/* Two-call capacity-query API: pass out_edges=NULL to retrieve required count in out_len. */
int32_t eidolith_noosphere_inspect_edges_v1(
    const EidolithNoosphereHandle* handle,
    uint32_t slot_index,
    uint32_t slot_gen,
    EidolithSampledEdgeV1* out_edges,
    size_t edge_cap,
    size_t* out_len);

/* Two-call capacity-query API for MNEMOSYNE + ENCP binary checkpoint encoding. */
int32_t eidolith_noosphere_encode_checkpoint_v1(
    const EidolithNoosphereHandle* handle,
    uint8_t* out_bytes,
    size_t byte_cap,
    size_t* out_len);

/* Transactional restore of MNEMOSYNE + ENCP checkpoint bytes (leaves live state untouched on error). */
int32_t eidolith_noosphere_restore_checkpoint_v1(
    EidolithNoosphereHandle* handle,
    const uint8_t* bytes,
    size_t byte_len);

#ifdef __cplusplus
}
#endif

#endif /* EIDOLITH_NOOSPHERE_V1_H */
