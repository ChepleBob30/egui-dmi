#!/usr/bin/env python3
"""DMI 测试集 MCP：按题号启动测试程序，逐条发送 DMI 指令并读取应答。
DMI test-set MCP: start the test program by question id, send DMI commands and read replies.

只使用 Python 标准库。JSON-RPC 走标准输出，调试信息走标准错误。
Uses only the Python standard library. JSON-RPC goes to stdout; logs go to stderr.
"""

import json
import os
import signal
import subprocess
import sys
import threading
import time
import tomllib
from collections import deque
from pathlib import Path
from typing import Any, Deque, Optional

SERVER_NAME = "dmi-terminal"
SERVER_VERSION = "3.2.0"
DEFAULT_PROTOCOL = "2024-11-05"

PROJECT_ROOT = Path(__file__).resolve().parents[2]

# 一个 MCP 进程只接受这一种复杂度；由环境变量控制，并支持热更新。
# One MCP process accepts only this complexity; it can be reloaded at runtime.
CONFIG_PATH = Path(os.environ.get("DMI_MCP_CONFIG", Path.home() / ".codex/config.toml"))
SERVER_FILE = Path(__file__).resolve()
ENV_KEYS = ("DMI_MODEL_NAME", "DMI_COMPLEXITY", "MODEL_NAME", "AI_NAME", "CODEX_MODEL")
BASE_ENV: dict[str, str] = {
    key: os.environ[key] for key in ENV_KEYS if key in os.environ
}
RUNTIME_ENV: dict[str, str] = dict(BASE_ENV)
ALLOWED_COMPLEXITY = RUNTIME_ENV.get("DMI_COMPLEXITY", "complex").strip().lower()
if ALLOWED_COMPLEXITY not in {"simple", "standard", "complex"}:
    ALLOWED_COMPLEXITY = "complex"
LAST_CONFIG_MTIME: Optional[int] = None


def log(message: str) -> None:
    """把调试信息写入标准错误，避免污染 MCP 通道。"""
    sys.stderr.write(message + "\n")
    sys.stderr.flush()


def refresh_environment() -> None:
    """每次调用前重新读取 Codex 配置里的本服务环境变量。"""
    global ALLOWED_COMPLEXITY, LAST_CONFIG_MTIME
    try:
        mtime = CONFIG_PATH.stat().st_mtime_ns
    except OSError:
        return
    if LAST_CONFIG_MTIME == mtime:
        return
    LAST_CONFIG_MTIME = mtime
    try:
        with CONFIG_PATH.open("rb") as handle:
            data = tomllib.load(handle)
    except Exception as exc:
        log(f"cannot read config {CONFIG_PATH}: {exc}")
        return
    servers = data.get("mcp_servers", {})
    chosen = None
    if isinstance(servers, dict):
        for name, entry in servers.items():
            if not isinstance(entry, dict):
                continue
            args = entry.get("args", [])
            matches_file = False
            if isinstance(args, list):
                for argument in args:
                    try:
                        if Path(str(argument)).resolve() == SERVER_FILE:
                            matches_file = True
                            break
                    except OSError:
                        continue
            if matches_file or name == os.environ.get("DMI_MCP_SERVER_NAME", "dmi_terminal"):
                chosen = entry
                break
    if chosen is None:
        return
    env = chosen.get("env", {})
    if not isinstance(env, dict):
        env = {}
    RUNTIME_ENV.clear()
    RUNTIME_ENV.update({str(key): str(value) for key, value in env.items()})
    # 进程环境变量优先于配置文件，避免旧配置覆盖 shell 设置。
    # Process environment wins over the config file.
    RUNTIME_ENV.update(BASE_ENV)
    model_name = chosen.get("model_name")
    if isinstance(model_name, str) and model_name.strip():
        RUNTIME_ENV["DMI_MODEL_NAME"] = model_name.strip()
    complexity = RUNTIME_ENV.get("DMI_COMPLEXITY", "complex").strip().lower()
    if complexity not in {"simple", "standard", "complex"}:
        complexity = "complex"
    if complexity != ALLOWED_COMPLEXITY:
        log(f"DMI_COMPLEXITY changed to {complexity}")
    ALLOWED_COMPLEXITY = complexity
    update_tool_description()


class TerminalSession:
    """一个受管的测试集进程。 / One managed test-set process."""

    def __init__(self, arguments: list[str], cwd: Path, env: dict[str, str]) -> None:
        self.arguments = arguments
        self.proc = subprocess.Popen(
            arguments,
            cwd=str(cwd),
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
            start_new_session=True,
        )
        self.lines: Deque[str] = deque()
        self.condition = threading.Condition()
        self.closed = False
        threading.Thread(target=self._read_stdout, daemon=True).start()
        threading.Thread(target=self._read_stderr, daemon=True).start()

    def _read_stdout(self) -> None:
        """持续读取标准输出，按行放入队列。"""
        assert self.proc.stdout is not None
        for line in self.proc.stdout:
            with self.condition:
                self.lines.append(line.rstrip("\n"))
                self.condition.notify_all()
        with self.condition:
            self.closed = True
            self.condition.notify_all()

    def _read_stderr(self) -> None:
        """读取标准错误并转发到本服务的标准错误。"""
        assert self.proc.stderr is not None
        for line in self.proc.stderr:
            log("[child stderr] " + line.rstrip("\n"))

    def running(self) -> bool:
        """进程是否仍在运行。 / Whether the process is still running."""
        return self.proc.poll() is None

    def send(self, line: str) -> None:
        """向进程写入一行并立即刷新。 / Writes one line and flushes."""
        if not self.running():
            raise RuntimeError("the test process is not running")
        assert self.proc.stdin is not None
        self.proc.stdin.write(line + "\n")
        self.proc.stdin.flush()

    def read(self, timeout_seconds: float) -> Optional[str]:
        """等待一行输出；超时返回 None。 / Waits for one line, None on timeout."""
        deadline = time.monotonic() + timeout_seconds
        with self.condition:
            while not self.lines:
                if self.closed and not self.running():
                    return None
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    return None
                self.condition.wait(remaining)
            return self.lines.popleft()

    def stop(self) -> None:
        """终止整个进程组并清理管道。 / Stops the process group and pipes."""
        if self.proc.poll() is None:
            try:
                os.killpg(os.getpgid(self.proc.pid), signal.SIGTERM)
            except ProcessLookupError:
                pass
            try:
                self.proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                try:
                    os.killpg(os.getpgid(self.proc.pid), signal.SIGKILL)
                except ProcessLookupError:
                    pass
                self.proc.wait(timeout=3)
        for stream in (self.proc.stdin, self.proc.stdout, self.proc.stderr):
            if stream is not None:
                try:
                    stream.close()
                except Exception:
                    pass


SESSION: Optional[TerminalSession] = None


def resolve_model_name(environment: dict[str, str]) -> str:
    """按优先级取模型名。 / Picks the model name by priority."""
    for key in ("DMI_MODEL_NAME", "MODEL_NAME", "AI_NAME", "CODEX_MODEL"):
        value = environment.get(key, "").strip()
        if value:
            return value
    return "mcp-agent"


def tool_terminal_start(arguments: dict[str, Any]) -> str:
    """启动 tests/test_set.sh，由脚本和启动器负责切题。"""
    global SESSION
    if arguments:
        raise RuntimeError("terminal_start takes no arguments")
    if SESSION is not None and SESSION.running():
        raise RuntimeError("a test process is already running; call terminal_stop first")
    script = PROJECT_ROOT / "tests/test_set.sh"
    if not script.is_file():
        raise RuntimeError("tests/test_set.sh not found")
    refresh_environment()
    environment = os.environ.copy()
    environment.update(RUNTIME_ENV)
    environment["DMI_MODEL_NAME"] = resolve_model_name(RUNTIME_ENV)
    environment.setdefault("DMI_SCORE_DIR", str(PROJECT_ROOT / "score"))
    SESSION = TerminalSession(["/bin/sh", str(script)], PROJECT_ROOT, environment)
    return (
        f"started tests/test_set.sh pid={SESSION.proc.pid} "
        f"model={resolve_model_name(RUNTIME_ENV)} complexity={ALLOWED_COMPLEXITY}"
    )


def require_session() -> TerminalSession:
    """取出现有会话；读取可在进程退出后进行。"""
    if SESSION is None:
        raise RuntimeError("no test session; call terminal_start first")
    return SESSION


def validate_command(command: Any) -> str:
    """检查复杂度并返回要发送的 JSON 行。 / Validates complexity and returns the line."""
    if isinstance(command, str):
        try:
            parsed = json.loads(command)
        except json.JSONDecodeError as exc:
            raise RuntimeError(f"command must be valid JSON: {exc}") from exc
    elif isinstance(command, dict):
        parsed = command
    elif isinstance(command, list):
        parsed = command
    else:
        raise RuntimeError("command must be a JSON object or a string")
    if not isinstance(parsed, dict):
        raise RuntimeError("DMI command must be a JSON object")
    complexity = parsed.get("complexity")
    if not isinstance(complexity, str):
        raise RuntimeError(
            f"command must include complexity={ALLOWED_COMPLEXITY!r}"
        )
    if complexity != ALLOWED_COMPLEXITY:
        raise RuntimeError(
            f"rejected: complexity {complexity!r} does not match "
            f"DMI_COMPLEXITY={ALLOWED_COMPLEXITY!r}"
        )
    return json.dumps(parsed, ensure_ascii=False, separators=(",", ":"))


def tool_dmi_command(arguments: dict[str, Any]) -> str:
    """发送一条 DMI JSON 命令并等待一行应答。"""
    refresh_environment()
    session = require_session()
    line = validate_command(arguments.get("command"))
    timeout_ms = int(arguments.get("timeout_ms", 15000))
    session.send(line)
    reply = session.read(timeout_ms / 1000.0)
    if reply is None:
        return "(timeout waiting for a response)"
    return reply


def tool_terminal_stop(arguments: dict[str, Any]) -> str:
    """终止测试进程并关闭会话。"""
    global SESSION
    if SESSION is None:
        return "no session"
    pid = SESSION.proc.pid
    SESSION.stop()
    SESSION = None
    return f"stopped pid={pid}"


TOOLS = [
    {
        "name": "terminal_start",
        "description": "Start tests/test_set.sh. The script and launcher control question switching; no arguments are accepted.",
        "inputSchema": {"type": "object", "properties": {}},
    },
    {
        "name": "dmi_command",
        "description": f"Send one DMI JSON command and return its response. Every command must use complexity={ALLOWED_COMPLEXITY}.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "command": {
                    "type": ["object", "string"],
                    "description": "DMI command object or a complete JSON string.",
                },
                "timeout_ms": {"type": "integer", "default": 15000},
            },
            "required": ["command"],
        },
    },
    {
        "name": "terminal_stop",
        "description": "Stop the running test process and close the session.",
        "inputSchema": {"type": "object", "properties": {}},
    },
]

HANDLERS = {
    "terminal_start": tool_terminal_start,
    "dmi_command": tool_dmi_command,
    "terminal_stop": tool_terminal_stop,
}


def response(message_id: Any, result: Any) -> dict[str, Any]:
    """构造成功应答。 / Builds a success response."""
    return {"jsonrpc": "2.0", "id": message_id, "result": result}


def error(message_id: Any, code: int, message: str) -> dict[str, Any]:
    """构造 JSON-RPC 错误应答。 / Builds a JSON-RPC error response."""
    return {"jsonrpc": "2.0", "id": message_id, "error": {"code": code, "message": message}}


def handle_call(message_id: Any, params: dict[str, Any]) -> dict[str, Any]:
    """执行一次工具调用。 / Runs one tool call."""
    name = params.get("name")
    arguments = params.get("arguments") or {}
    handler = HANDLERS.get(name)
    if handler is None:
        return error(message_id, -32602, f"unknown tool: {name}")
    try:
        text = handler(arguments)
        return response(
            message_id,
            {"content": [{"type": "text", "text": text}], "isError": False},
        )
    except Exception as exc:  # 工具失败按 MCP 约定放在结果里。
        return response(
            message_id,
            {"content": [{"type": "text", "text": f"error: {exc}"}], "isError": True},
        )


def update_tool_description() -> None:
    """刷新 dmi_command 描述中的复杂度。 / Refreshes the complexity in the tool text."""
    for tool in TOOLS:
        if tool["name"] == "dmi_command":
            tool["description"] = (
                "Send one DMI JSON command and return its response. "
                f"Every command must use complexity={ALLOWED_COMPLEXITY}."
            )


def handle(message: dict[str, Any]) -> Optional[dict[str, Any]]:
    """处理一条 MCP 消息。 / Handles one MCP message."""
    if "id" not in message:
        return None
    message_id = message.get("id")
    method = message.get("method")
    params = message.get("params") or {}
    if method == "initialize":
        version = params.get("protocolVersion")
        if not isinstance(version, str):
            version = DEFAULT_PROTOCOL
        return response(
            message_id,
            {
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": SERVER_NAME, "version": SERVER_VERSION},
            },
        )
    if method == "ping":
        return response(message_id, {})
    if method == "tools/list":
        refresh_environment()
        return response(message_id, {"tools": TOOLS})
    if method == "tools/call":
        return handle_call(message_id, params)
    return error(message_id, -32601, f"method not found: {method}")


def main() -> None:
    """标准输入循环；一行一条 JSON-RPC 消息。"""
    log(f"{SERVER_NAME} {SERVER_VERSION} started; DMI_COMPLEXITY={ALLOWED_COMPLEXITY}")
    for raw in sys.stdin:
        raw = raw.strip()
        if not raw:
            continue
        try:
            message = json.loads(raw)
        except json.JSONDecodeError as exc:
            log(f"invalid json: {exc}")
            continue
        reply = handle(message)
        if reply is not None:
            sys.stdout.write(json.dumps(reply, ensure_ascii=False) + "\n")
            sys.stdout.flush()
    global SESSION
    if SESSION is not None:
        SESSION.stop()


if __name__ == "__main__":
    main()
