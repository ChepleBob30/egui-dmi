#!/bin/sh
# 拒绝一切本地 shell / 文件读写工具；只放行 MCP 工具。
cat >/dev/null
printf '%s' '{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"本地 shell/文件工具已被策略禁用，请使用 MCP 工具"}}'
