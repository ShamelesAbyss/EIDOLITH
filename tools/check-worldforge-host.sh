#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
target=${CARGO_TARGET_DIR:-"$temp/target"}
CARGO_TARGET_DIR="$target" cargo build \
    --manifest-path "$root/engine/eidolith-ffi/Cargo.toml" --locked --offline --release
"${CC:-cc}" -std=c11 -Wall -Wextra -Werror -fsanitize=undefined \
    -I"$root/engine/eidolith-ffi/include" "$root/engine/eidolith-ffi/tests/worldforge_v1.c" \
    "$target/release/libeidolith_ffi.a" -ldl -lpthread -lm -o "$temp/worldforge_host"
"$temp/worldforge_host"
