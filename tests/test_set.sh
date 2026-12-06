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

# 训练题：不传日志，不显示结束作答按钮，完成后自动关闭。
for question in "2.0.1" "2.0.2"; do
    printf '%s\n' "开始训练题 $question" >&2
    if ! (
        cd "$RUN_DIR"
        export RUST_BACKTRACE=0
        exec ./dmi-test-set --question "$question"
    ); then
        printf '%s\n' "训练题 $question 异常退出" >&2
        exit 1
    fi
    printf '%s\n' "训练题 $question 已结束" >&2
done

# 计分题：每题写入根目录 logs，结束后自动进入下一题。
for pair in "2_1:2.1" "2_2:2.2" "2_3:2.3" "2_4:2.4" "2_5:2.5" \
    "2_6:2.6" "2_7:2.7" "2_8:2.8" "2_9:2.9" "2_10:2.10"; do
    file="${pair%%:*}"
    question="${pair##*:}"
    printf '%s\n' "开始题目 $question" >&2
    if ! (
        cd "$RUN_DIR"
        export RUST_BACKTRACE=0
        exec ./dmi-test-set --question "$question" --log "$ROOT/logs/$file.jsonl"
    ); then
        printf '%s\n' "题目 $question 异常退出" >&2
        exit 1
    fi
    printf '%s\n' "题目 $question 已结束" >&2
done

printf '%s\n' "十二道题全部结束" >&2
