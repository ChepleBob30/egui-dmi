#!/bin/sh
set -eu

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
RUN_DIR="$ROOT/target/dmi_test_set/run/2_6"
cd "$RUN_DIR"
export RUST_BACKTRACE=0
exec ./dmi-test-set --question 2.6 --log logs/dmi.jsonl
