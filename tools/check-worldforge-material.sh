#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Requires Vulkan headers and loader, a CPU ICD (Mesa lavapipe), C++17, glslc.
set -euo pipefail
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
src="$root/native/compute"

# On Debian/Ubuntu, pick lavapipe if the caller did not specify an installed ICD.
if [[ -z ${VK_DRIVER_FILES:-} && -z ${VK_ICD_FILENAMES:-} ]]; then
    for icd in /usr/share/vulkan/icd.d/lvp_icd*.json; do
        if [[ -f "$icd" ]]; then
            export VK_DRIVER_FILES="$icd"
            break
        fi
    done
fi

if [[ -n ${WORLDFORGE_SPIRV:-} ]]; then
    cp -- "$WORLDFORGE_SPIRV" "$scratch/material.spv"
else
    "${GLSLC:-glslc}" --target-env=vulkan1.1 -O "$src/worldforge_material.comp" -o "$scratch/material.spv"
fi
"${CXX:-c++}" -std=c++17 -O2 -Wall -Wextra -Werror ${WORLDFORGE_VULKAN_CXXFLAGS:-} \
    "$src/worldforge_material_host.cpp" ${WORLDFORGE_VULKAN_LIBS:--lvulkan} -o "$scratch/check"
"${CXX:-c++}" -std=c++17 -O2 -Wall -Wextra -Werror -I"$src" \
    "$root/tests/worldforge_material_fixture.cpp" -o "$scratch/fixture"
"$scratch/fixture" "$scratch"

run() { timeout 30s "$scratch/check" "$1" "$2" "$3" "$scratch/material.spv" "$4"; }
run 1 1 "$scratch/one.bin" "$scratch/one.ppm"
run 13 7 "$scratch/partial.bin" "$scratch/partial.ppm"
run 256 256 "$scratch/maximum.bin" "$scratch/maximum.ppm"

expect_failure() {
    local status=0
    run "$1" "$2" "$3" "$scratch/rejected.ppm" >"$scratch/fail.log" 2>&1 || status=$?
    if [[ "$status" != 1 ]] || [[ -e "$scratch/rejected.ppm" ]] || ! grep -Fq "$4" "$scratch/fail.log"; then
        cat "$scratch/fail.log" >&2
        echo "unexpected malformed plane result (status $status)" >&2
        exit 1
    fi
}
expect_failure 0 1 "$scratch/one.bin" "invalid dimension"
expect_failure 257 256 "$scratch/maximum.bin" "invalid dimension"
expect_failure 4294967296 1 "$scratch/one.bin" "invalid dimension"
expect_failure 2 2 "$scratch/one.bin" "wrong input plane byte count"
expect_failure 1 1 "$scratch/partial.bin" "wrong input plane byte count"
printf '\014\000\000\000' > "$scratch/unknown.bin"
expect_failure 1 1 "$scratch/unknown.bin" "class is unsupported"
echo "WORLDFORGE_MATERIAL_INPUT_GATES_PASS"

# With a destination, exercise the authoritative Rust producer, not only fixtures.
if [[ $# == 1 ]]; then
    mkdir -p -- "$1"
    dest=$(cd -- "$1" && pwd)
    manifest="$root/engine/eidolith/Cargo.toml"
    capture() {
        cargo run --manifest-path "$manifest" --locked --offline --release \
            --example worldforge_render_snapshot -- "$2" "$3" "$4" 256 256 "$scratch/$1.bin"
        run 256 256 "$scratch/$1.bin" "$dest/$1.ppm"
    }
    capture seed82-coast 82 -1600 210
    capture seedm17-inland -17 -128 210
    capture seed82-infernum 82 -128 768
    exit 0
fi

# Optional exact raw plane exported by the Rust survey/material CLI.
if [[ $# == 4 ]]; then
    run "$@"
elif [[ $# != 0 ]]; then
    echo "usage: $0 [CAPTURE_DIR | WIDTH HEIGHT INPUT.bin OUTPUT.ppm]" >&2
    exit 2
fi
