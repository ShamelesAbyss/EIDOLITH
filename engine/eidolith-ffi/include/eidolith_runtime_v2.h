/* SPDX-License-Identifier: Apache-2.0 */
#ifndef EIDOLITH_RUNTIME_V2_H
#define EIDOLITH_RUNTIME_V2_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define EIDOLITH_RUNTIME_V2_ABI_VERSION 2u
typedef struct EidolithRuntime EidolithRuntime;
typedef struct EidolithAudioStream EidolithAudioStream;

/* Initialize abi_version and struct_size. Zero any reserved fields unless
 * sending a known lifecycle state in StepInput.reserved[0] (see SENTINEL's
 * LifecycleState). Do not pack these standard platform C ABI structures. */
typedef struct EidolithRuntimeConfigV2 {
    uint32_t abi_version;
    uint32_t struct_size;
    uint64_t seed;
    uint32_t world_preset;
    uint32_t max_resident_chunks;
    uint32_t display_hz;
    uint32_t sim_tick_hz;
    uint32_t frame_arena_bytes;
    float sample_rate_hz;
} EidolithRuntimeConfigV2;

typedef struct EidolithRuntimeStepInputV2 {
    uint32_t abi_version;
    uint32_t struct_size;
    uint64_t timestamp_us;
    uint32_t display_hz;
    uint8_t thermal_severity;
    uint8_t audio_focus;
    uint8_t jump_pressed;
    uint8_t jump_held;
    uint8_t fold_transition;
    uint8_t reserved[3];
    float move_x;
    float move_y;
} EidolithRuntimeStepInputV2;

typedef struct EidolithRuntimeStepOutputV2 {
    uint32_t abi_version;
    uint32_t struct_size;
    uint32_t sim_ticks_run;
    uint32_t cpu_duration_us;
    uint64_t aegis_overhead_ns;
    uint32_t resident_chunks;
    float quality_scale;
    float render_alpha;
    uint8_t over_budget;
    uint8_t reserved[3];
    int64_t player_anchor_x;
    int64_t player_anchor_y;
} EidolithRuntimeStepOutputV2;

/* One simulation thread owns each runtime. Take each audio stream at most
 * once and transfer exclusive ownership to the audio callback. Stop the
 * callback before destroying its stream. Runtime destruction signals the
 * independent stream to shut down. Never reuse a destroyed handle.
 * Each buffer must remain valid for its declared length and be exclusively
 * owned while written. Stereo PCM requires two floats per frame. See
 * src/runtime_v2.rs for return codes, enum values, and call contracts. */
EidolithRuntime * eidolith_runtime_create_v2(const EidolithRuntimeConfigV2 * config);

EidolithAudioStream * eidolith_runtime_take_audio_stream_v2(EidolithRuntime * handle);

int32_t eidolith_runtime_set_audio_paused_v2(EidolithRuntime * handle,
    uint8_t paused);

void eidolith_runtime_destroy_v2(EidolithRuntime * handle);

int32_t eidolith_audio_stream_render_v2(EidolithAudioStream * stream,
    float * out_stereo,
    size_t frames);

void eidolith_audio_stream_destroy_v2(EidolithAudioStream * stream);

int32_t eidolith_runtime_step_v2(EidolithRuntime * handle,
    const EidolithRuntimeStepInputV2 * input,
    EidolithRuntimeStepOutputV2 * output);

int32_t eidolith_runtime_export_sentinel_json_v2(EidolithRuntime * handle,
    uint8_t * out_buf,
    size_t out_cap);

int32_t eidolith_runtime_sync_world_v2(EidolithRuntime * handle,
    uint64_t seed,
    int64_t player_x,
    int64_t player_y,
    uint64_t hp,
    uint64_t inv_count);

int64_t eidolith_runtime_apply_tile_edit_v2(EidolithRuntime * handle,
    int64_t tile_x,
    int64_t tile_y,
    uint16_t new_material,
    float player_x,
    float player_y);

int64_t eidolith_runtime_apply_tile_edit_event_v2(EidolithRuntime * handle,
    uint64_t event_id,
    int64_t tile_x,
    int64_t tile_y,
    uint16_t new_material,
    float player_x,
    float player_y);

uint64_t eidolith_runtime_begin_world_session_v2(EidolithRuntime * handle,
    uint64_t seed);

int32_t eidolith_runtime_set_qa_reject_edits_v2(EidolithRuntime * handle,
    uint8_t reject);

int64_t eidolith_runtime_authorize_tile_edit_v2(EidolithRuntime * handle,
    uint64_t session_id,
    uint64_t event_id,
    int64_t tile_x,
    int64_t tile_y,
    uint16_t new_material,
    float player_x,
    float player_y);

int32_t eidolith_runtime_step_authoritative_body_v2(EidolithRuntime * handle,
    double x,
    double y,
    double vy,
    uint8_t jump_held,
    double move_axis,
    uint8_t jump_pressed,
    uint32_t solid_mask_5x5,
    double * out_state);

int32_t eidolith_runtime_set_audio_volumes_v2(EidolithRuntime * handle,
    uint8_t master,
    uint8_t music,
    uint8_t ambience,
    uint8_t sfx,
    uint8_t muted);

int32_t eidolith_runtime_set_music_state_v2(EidolithRuntime * handle,
    uint8_t track_id,
    uint8_t target_gain_pct);

int32_t eidolith_runtime_set_ambience_state_v2(EidolithRuntime * handle,
    uint8_t biome_id,
    uint8_t rain_pct,
    uint8_t underground,
    uint8_t target_gain_pct);

int32_t eidolith_runtime_play_sound_v2(EidolithRuntime * handle,
    uint32_t sound_id,
    uint8_t priority,
    float gain,
    float dx,
    float dy);

int32_t eidolith_runtime_seal_save_v2(EidolithRuntime * handle,
    const uint8_t * payload,
    size_t payload_len,
    uint8_t * out_tag_32);

int32_t eidolith_runtime_verify_save_v2(EidolithRuntime * handle,
    const uint8_t * payload,
    size_t payload_len,
    const uint8_t * tag_32);

int32_t eidolith_runtime_set_gpu_duration_us_v2(EidolithRuntime * handle,
    uint8_t has_sample,
    uint64_t gpu_us);

/* Declarations only: these symbols require the linked Rust library to be
 * built with --features vesperwake-adapter. */
#ifdef EIDOLITH_ENABLE_VESPERWAKE_ADAPTER
uint64_t eidolith_world_begin_v2(EidolithRuntime * handle,
    int64_t seed);

uint64_t eidolith_world_decode_v2(EidolithRuntime * handle,
    const uint8_t * bytes,
    size_t len);

int32_t eidolith_world_encode_v2(EidolithRuntime * handle,
    uint8_t * out_buf,
    size_t out_cap);

int32_t eidolith_world_step_tick_v2(EidolithRuntime * handle,
    double move_axis,
    uint8_t jump_pressed,
    double * out_pose_3,
    int64_t * out_meta_3);

int32_t eidolith_world_work_mine_v2(EidolithRuntime * handle,
    uint64_t session_id,
    uint64_t event_id,
    int32_t tx,
    int32_t ty);

int32_t eidolith_world_place_v2(EidolithRuntime * handle,
    uint64_t session_id,
    uint64_t event_id,
    int32_t tx,
    int32_t ty,
    uint8_t tile);

int32_t eidolith_world_craft_v2(EidolithRuntime * handle,
    uint32_t recipe_id,
    int32_t amount);

int32_t eidolith_world_craft_pick_v2(EidolithRuntime * handle);

int32_t eidolith_world_build_camp_v2(EidolithRuntime * handle,
    int32_t x0,
    int32_t y0);

int32_t eidolith_world_build_switchback_v2(EidolithRuntime * handle,
    int32_t x0,
    int32_t y0,
    int32_t dir);

int32_t eidolith_world_pilot_cut_v2(EidolithRuntime * handle,
    int32_t tx,
    int32_t ty,
    int32_t dir);

int32_t eidolith_world_spend_lumen_v2(EidolithRuntime * handle);

int32_t eidolith_world_read_snapshot_v2(EidolithRuntime * handle,
    double * out_pose_3,
    int32_t * out_inv_6,
    int64_t * out_meta_4);

int32_t eidolith_world_sample_viewport_v2(EidolithRuntime * handle,
    int32_t left,
    int32_t top,
    size_t cols,
    size_t rows,
    uint8_t * out_cells);

int32_t eidolith_world_bell_begin_v2(EidolithRuntime * handle,
    int32_t x,
    int32_t y,
    int32_t lamp_x,
    int32_t warning_window);

int32_t eidolith_world_bell_tick_v2(EidolithRuntime * handle,
    uint8_t guard_pressed,
    int64_t * out_view_6);

void eidolith_world_bell_cancel_v2(EidolithRuntime * handle);
#endif

#ifdef __cplusplus
}
#endif
#endif
