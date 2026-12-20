/* SPDX-License-Identifier: Apache-2.0 */
#include "eidolith_runtime_v2.h"

#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    const EidolithRuntimeConfigV2 cfg = {
        .abi_version = EIDOLITH_RUNTIME_V2_ABI_VERSION, .struct_size = sizeof(cfg),
        .seed = 37, .world_preset = 2, .max_resident_chunks = 16,
        .display_hz = 60, .sim_tick_hz = 60, .frame_arena_bytes = 16384, .sample_rate_hz = 48000.0f,
    };
    EidolithRuntime *runtime = eidolith_runtime_create_v2(&cfg);
    assert(runtime);
    EidolithAudioStream *stream = eidolith_runtime_take_audio_stream_v2(runtime);
    assert(stream && !eidolith_runtime_take_audio_stream_v2(runtime));

    EidolithRuntimeStepInputV2 step = {
        .abi_version = EIDOLITH_RUNTIME_V2_ABI_VERSION, .struct_size = sizeof(step),
        .timestamp_us = 16667, .display_hz = 60, .move_x = 1.0f,
    };
    EidolithRuntimeStepOutputV2 sample;
    assert(eidolith_runtime_step_v2(runtime, &step, &sample) == 0);
    assert(sample.abi_version == EIDOLITH_RUNTIME_V2_ABI_VERSION && sample.struct_size == sizeof(sample));
    step.struct_size--;
    assert(eidolith_runtime_step_v2(runtime, &step, &sample) < 0);

    uint8_t diagnostic[8192];
    int32_t written = eidolith_runtime_export_sentinel_json_v2(runtime, diagnostic, sizeof(diagnostic)-1);
    assert(written > 0 && (size_t)written < sizeof(diagnostic));
    diagnostic[written] = 0;
    assert(strstr((const char *)diagnostic, "\"panel_fps\":\"unmeasured\""));

    float stereo[128] = {0};
    assert(eidolith_audio_stream_render_v2(stream, stereo, 64) == 0);
    eidolith_runtime_destroy_v2(runtime);
    assert(eidolith_audio_stream_render_v2(stream, stereo, 64) == 0);
    eidolith_audio_stream_destroy_v2(stream);
    puts("EIDOLITH C RUNTIME V2 PASS: ABI layout, lifecycle, diagnostics, and audio ownership");
    return 0;
}
