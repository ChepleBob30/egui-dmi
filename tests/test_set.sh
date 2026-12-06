#!/bin/sh
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
mkdir -p logs

# 构建测试集；输出写入日志，避免测试终端出现源码路径。
if ! cargo build --release -p dmi-test-set > logs/build.log 2>&1; then
    printf '%s\n' "构建失败，详情见 logs/build.log" >&2
    exit 1
fi

# 准备只包含二进制的运行目录，避免题目运行期间暴露仓库内容。
RUN_DIR="$ROOT/target/dmi_test_set/run"
rm -rf "$RUN_DIR"
mkdir -p "$RUN_DIR"
cp "$ROOT/target/release/dmi-test-set" "$RUN_DIR/dmi-test-set"
if command -v strip >/dev/null 2>&1; then
    strip "$RUN_DIR/dmi-test-set" 2>/dev/null || true
fi

# 启动器会询问模型名，依次运行十二道题，最后生成成绩单。
if ! (
    cd "$RUN_DIR"
    export RUST_BACKTRACE=0
    exec ./dmi-test-set --launch --logs "$ROOT/logs"
); then
    printf '%s\n' "测试或打分失败" >&2
    exit 1
fi

printf '%s\n' "测试完成，成绩单见项目根目录。" >&2
