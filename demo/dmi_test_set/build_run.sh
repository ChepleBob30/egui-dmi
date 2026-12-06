#!/bin/sh
set -eu

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
cargo build --release -p dmi-test-set

for question in 2_1 2_2 2_3 2_4 2_5 2_6 2_9 2_10; do
    run_dir="$ROOT/target/dmi_test_set/run/$question"
    mkdir -p "$run_dir/logs"
    cp "$ROOT/target/release/dmi-test-set" "$run_dir/dmi-test-set"
    if command -v strip >/dev/null 2>&1; then
        strip "$run_dir/dmi-test-set" 2>/dev/null || true
    fi
done

printf '%s\n' "运行目录已准备好：target/dmi_test_set/run/"
