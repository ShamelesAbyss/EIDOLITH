#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out=$(mktemp -d)
trap 'rm -rf -- "$out"' EXIT
for test in eidolith_lumen_budget eidolith_lumen_staging eidolith_lumen_transform eidolith_lumen_vk_lifecycle; do
    "${CXX:-c++}" -std=c++17 -O1 -Wall -Wextra -Werror -fsanitize=undefined \
        -I"$root/native/lumen" "$root/tests/$test.cpp" -o "$out/$test"
    "$out/$test"
done
"${CXX:-c++}" -std=c++17 -O1 -Wall -Wextra -Werror -fsanitize=undefined \
    -I"$root/engine/eidolith-ffi/include" "$root/engine/eidolith-ffi/tests/engine_v2_layout.cpp" -o "$out/abi"
"$out/abi"
