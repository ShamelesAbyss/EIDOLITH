#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
abi="${1:-arm64-v8a}"
case "$abi" in
  arm64-v8a) target=aarch64-linux-android; linker=CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER ;;
  x86_64) target=x86_64-linux-android; linker=CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER ;;
  *) printf 'Unsupported ABI: %s\n' "$abi" >&2; exit 2 ;;
esac
sdk="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-}}"
ndk="${ANDROID_NDK_HOME:-${sdk:+$sdk/ndk/27.2.12479018}}"
: "${ndk:?Set ANDROID_NDK_HOME, ANDROID_SDK_ROOT, or ANDROID_HOME}"
case "$(uname -s)" in
  Linux) host=linux-x86_64 ;;
  Darwin) host=darwin-x86_64 ;;
  *) printf 'Use a recognized Linux or macOS NDK host.\n' >&2; exit 2 ;;
esac
bin="$ndk/toolchains/llvm/prebuilt/$host/bin"
cc="$bin/${target}26-clang"
test -x "$cc"
rustup target add "$target"
export "$linker=$cc"
export CARGO_TARGET_DIR="$root/engine/eidolith-ffi/target"
cargo build --features vesperwake-adapter --manifest-path "$root/engine/eidolith-ffi/Cargo.toml" --locked --release --target "$target"
test -s "$CARGO_TARGET_DIR/$target/release/libeidolith_ffi.a"
