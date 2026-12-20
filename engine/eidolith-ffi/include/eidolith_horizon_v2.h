/* SPDX-License-Identifier: Apache-2.0
 * EIDOLITH Horizon Runtime C ABI v2 (opt-in companion to WorldForge v1).
 *
 * Thread affinity:
 *   - All functions taking an `EidolithHorizonV2 *` handle must be called from
 *     one owner thread without overlapping calls on the same handle.
 *   - Background terrain preparation runs internally on engine-owned workers
 *     and never touches caller-owned buffers.
 *
 * Lifetime & ownership:
 *   - Call `eidolith_horizon_v2_close_durable` or
 *     `eidolith_horizon_v2_close_discard` exactly once for every non-null handle.
 *   - No caller pointer is retained after a function returns.
 *   - Material value `255` in viewport outputs explicitly marks an unavailable
 *     tile (never fabricated air or stone).
 */
#ifndef EIDOLITH_HORIZON_V2_H
#define EIDOLITH_HORIZON_V2_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EIDOLITH_HORIZON_V2_ABI_VERSION 2u

#define EIDOLITH_HORIZON_V2_PROFILE_CLASSIC     1u
#define EIDOLITH_HORIZON_V2_PROFILE_CONTINENTAL 2u

/* Status codes */
#define EIDOLITH_HORIZON_V2_OK                   0
#define EIDOLITH_HORIZON_V2_ERR_INVALID_INPUT   -1
#define EIDOLITH_HORIZON_V2_ERR_INVALID_COORDS  -2
#define EIDOLITH_HORIZON_V2_ERR_BAD_VERSION     -3
#define EIDOLITH_HORIZON_V2_ERR_BAD_GENERATOR   -4
#define EIDOLITH_HORIZON_V2_ERR_WRONG_WORLD     -5
#define EIDOLITH_HORIZON_V2_ERR_NOT_READY       -6
#define EIDOLITH_HORIZON_V2_ERR_BACKPRESSURE    -7
#define EIDOLITH_HORIZON_V2_ERR_BUDGET          -8
#define EIDOLITH_HORIZON_V2_ERR_LOCK_CONFLICT   -9
#define EIDOLITH_HORIZON_V2_ERR_STALE_SESSION  -10
#define EIDOLITH_HORIZON_V2_ERR_CANCELLED      -11
#define EIDOLITH_HORIZON_V2_ERR_STORAGE_UNAVAIL -12
#define EIDOLITH_HORIZON_V2_ERR_CORRUPT        -13
#define EIDOLITH_HORIZON_V2_ERR_AMBIGUOUS      -14
#define EIDOLITH_HORIZON_V2_ERR_ACTIVE_LEASES  -15
#define EIDOLITH_HORIZON_V2_ERR_CLOSED         -16
#define EIDOLITH_HORIZON_V2_ERR_CAPACITY       -17
#define EIDOLITH_HORIZON_V2_ERR_IO             -18
#define EIDOLITH_HORIZON_V2_ERR_SHORT_BUFFER   -19
#define EIDOLITH_HORIZON_V2_ERR_PANIC          -20

typedef struct EidolithHorizonV2 EidolithHorizonV2;

typedef struct EidolithHorizonBudgetV2 {
    uint32_t struct_size;          /* sizeof(EidolithHorizonBudgetV2) */
    uint32_t abi_version;          /* must be 2 */
    uint64_t total_bytes;          /* >= 524288 */
    uint32_t max_resident_chunks;  /* >= 1 */
    uint32_t max_edit_pages;       /* >= 1 */
    uint64_t max_dirty_bytes;
    uint32_t max_leases;           /* >= 1 */
    uint32_t reserved;
    uint64_t max_in_flight_bytes;
    uint64_t max_ready_bytes;
} EidolithHorizonBudgetV2;

typedef struct EidolithHorizonOpenDescV2 {
    uint32_t struct_size;          /* sizeof(EidolithHorizonOpenDescV2) */
    uint32_t abi_version;          /* must be 2 */
    uint32_t profile;              /* 1 Classic, 2 Continental */
    uint32_t size_index;           /* Tiny..Titanic, 0..6 */
    int64_t  seed;
    uint8_t  world_id[16];         /* nonzero durable ID distinct from seed */
    uint32_t worker_count;         /* 0 = inline deterministic, 1..16 = threads */
    uint32_t prefetch_rings;       /* 0..4 */
    uint32_t eviction_policy;      /* 0 = LRU, 1 = Segmented LRU */
    uint32_t prefetch_strategy;    /* 0 = Symmetric, 1 = LeadingEdgeVelocity */
    uint32_t recover_stale_lock;   /* 0 or 1 */
    uint32_t max_history;          /* 0..8 pinned checkpoints */
    const char *store_root_utf8;   /* null-terminated UTF-8 directory path */
    EidolithHorizonBudgetV2 budget;
} EidolithHorizonOpenDescV2;

typedef struct EidolithHorizonRectV2 {
    int32_t left;
    int32_t top;
    int32_t right;
    int32_t bottom;
} EidolithHorizonRectV2;

typedef struct EidolithHorizonEditV2 {
    int32_t x;
    int32_t y;
    uint8_t material;  /* 0..9 in GENESIS Matter order; Bedrock(10) forbidden */
    uint8_t reserved[3];
} EidolithHorizonEditV2;

typedef struct EidolithHorizonViewHeaderV2 {
    uint32_t struct_size;
    uint32_t abi_version;
    uint64_t session_gen;
    uint64_t request_epoch;
    uint64_t visible_revision;
    uint64_t durable_revision;
    uint32_t width;
    uint32_t height;
    uint32_t available_tiles;
    uint32_t total_tiles;
    uint32_t required_bytes;       /* width * height * 4 */
    uint32_t reserved;
} EidolithHorizonViewHeaderV2;

typedef struct EidolithHorizonStatsV2 {
    uint32_t struct_size;
    uint32_t abi_version;
    uint64_t session_gen;
    uint64_t epoch;
    uint64_t accepted_revision;
    uint64_t visible_revision;
    uint64_t durable_revision;
    uint64_t total_durable_edits;
    uint64_t files_opened;
    uint64_t bytes_written;
    uint64_t bytes_read;
    uint64_t peak_mem_bytes;
    uint64_t live_mem_bytes;
    uint32_t resident_chunks;
    uint32_t cached_edit_pages;
    uint32_t dirty_edit_pages;
    uint32_t active_leases;
    uint32_t queue_depth;
    uint32_t reserved;
} EidolithHorizonStatsV2;

/* Open or create a persistent Horizon runtime session.
 * Writes handle to *out_handle on success. Returns status code. */
int32_t eidolith_horizon_v2_open(
    const EidolithHorizonOpenDescV2 *desc,
    EidolithHorizonV2 **out_handle);

/* Close cleanly after durably flushing any pending dirty pages. */
int32_t eidolith_horizon_v2_close_durable(EidolithHorizonV2 *handle);

/* Close immediately, explicitly discarding any uncommitted edits. */
int32_t eidolith_horizon_v2_close_discard(EidolithHorizonV2 *handle);

/* Retarget the camera viewport and dispatch prioritized background work. */
int32_t eidolith_horizon_v2_retarget(
    EidolithHorizonV2 *handle,
    EidolithHorizonRectV2 rect,
    uint32_t *out_dispatched);

/* Non-blocking drain of completed worker jobs. */
int32_t eidolith_horizon_v2_poll(
    EidolithHorizonV2 *handle,
    uint32_t max_items,
    uint32_t *out_admitted);

/* Copy out an immutable packed [material, moisture, light, geology] plane.
 * Passing out_cells == NULL and out_cap == 0 queries header->required_bytes.
 * Material 255 explicitly indicates an unavailable/unloaded tile. */
int32_t eidolith_horizon_v2_acquire_view(
    EidolithHorizonV2 *handle,
    EidolithHorizonRectV2 rect,
    EidolithHorizonViewHeaderV2 *out_header,
    uint8_t *out_cells,
    size_t out_cap);

/* Pin resident chunks intersecting rect until released. */
int32_t eidolith_horizon_v2_acquire_lease(
    EidolithHorizonV2 *handle,
    EidolithHorizonRectV2 rect,
    uint64_t *out_lease_id);

/* Release a previously acquired viewport lease. */
int32_t eidolith_horizon_v2_release_lease(
    EidolithHorizonV2 *handle,
    uint64_t lease_id);

/* Validate and atomically apply a batch of edits across regions. */
int32_t eidolith_horizon_v2_edit_batch(
    EidolithHorizonV2 *handle,
    const EidolithHorizonEditV2 *edits,
    size_t edit_count,
    uint64_t *out_accepted_rev,
    uint32_t *out_cells_changed);

/* Commit all dirty regions into one coherent durable checkpoint. */
int32_t eidolith_horizon_v2_checkpoint(
    EidolithHorizonV2 *handle,
    uint64_t *out_durable_rev);

/* Authoritatively sample a single cell from base + paged edit overlay. */
int32_t eidolith_horizon_v2_sample(
    EidolithHorizonV2 *handle,
    int32_t x,
    int32_t y,
    uint8_t *out_material);

/* Update runtime memory budget and trim excess unpinned entries. */
int32_t eidolith_horizon_v2_set_budget(
    EidolithHorizonV2 *handle,
    const EidolithHorizonBudgetV2 *budget);

/* Reclaim unpinned memory without discarding dirty edits. */
int32_t eidolith_horizon_v2_trim(
    EidolithHorizonV2 *handle,
    uint32_t *out_evicted);

/* Query current runtime statistics and memory accounting. */
int32_t eidolith_horizon_v2_stats(
    const EidolithHorizonV2 *handle,
    EidolithHorizonStatsV2 *out_stats);

/* Returns 1 if error code is retryable, 0 otherwise. */
int32_t eidolith_horizon_v2_is_retryable(int32_t status_code);

#ifdef __cplusplus
}
#endif

#endif /* EIDOLITH_HORIZON_V2_H */
