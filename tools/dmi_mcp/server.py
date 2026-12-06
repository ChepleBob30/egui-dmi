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
from collections import deque
from pathlib import Path
from typing import Any, Deque, Optional

SERVER_NAME = "dmi-terminal"
SERVER_VERSION = "2.0.0"
DEFAULT_PROTOCOL = "2024-11-05"

PROJECT_ROOT = Path(__file__).resolve().parents[2]

# 题号到日志文件名的映射；训练题不写日志。
# Question id to log file name; training questions have no log.
QUESTION_LOGS = {
    "2.0.1": None,
    "2.0.2": None,
    "2.1": "2_1.jsonl",
    "2.2": "2_2.jsonl",
    "2.3": "2_3.jsonl",
    "2.4": "2_4.jsonl",
    "2.5": "2_5.jsonl",
    "2.6": "2_6.jsonl",
    "2.7": "2_7.jsonl",
    "2.8": "2_8.jsonl",
    "2.9": "2_9.jsonl",
    "2.10": "2_10.jsonl",
}

# 按顺序查找测试集二进制；只使用项目内的相对位置。
# Test-program candidates in order; only project-relative locations are used.
BINARY_CANDIDATES = [
    PROJECT_ROOT / "target/dmi_test_set/run/dmi-test-set",
    PROJECT_ROOT / "target/release/dmi-test-set",
    PROJECT_ROOT / "target/debug/dmi-test-set",
]


def log(message: str) -> None:
    """把调试信息写入标准错误，避免污染 MCP 通道。"""
    sys.stderr.write(message + "\n")
    sys.stderr.flush()


class TerminalSession:
    """一个受管的测试集进程。 / One managed test-set process."""

    def __init__(self, arguments: list[str], cwd: Path) -> None:
        self.arguments = arguments
        self.proc = subprocess.Popen(
            arguments,
            cwd=str(cwd),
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


def find_binary() -> Path:
    """在项目内查找最新的测试集二进制。 / Finds the newest test binary."""
    available = [candidate for candidate in BINARY_CANDIDATES if candidate.is_file()]
    if available:
        return max(available, key=lambda path: path.stat().st_mtime)
    raise RuntimeError(
        "dmi-test-set binary not found; run tests/test_set.sh once to prepare it"
    )


def tool_terminal_start(arguments: dict[str, Any]) -> str:
    """按题号启动测试程序，不接受自定义命令。"""
    global SESSION
    question = arguments.get("question")
    if not isinstance(question, str) or question not in QUESTION_LOGS:
        raise RuntimeError("question must be one of " + ", ".join(QUESTION_LOGS))
    if SESSION is not None and SESSION.running():
        raise RuntimeError("a test process is already running; call terminal_stop first")
    binary = find_binary()
    command = [str(binary), "--question", question]
    log_file = QUESTION_LOGS[question]
    if log_file is not None:
        logs_dir = PROJECT_ROOT / "logs"
        logs_dir.mkdir(parents=True, exist_ok=True)
        command += ["--log", str(logs_dir / log_file)]
    SESSION = TerminalSession(command, PROJECT_ROOT)
    return f"started question={question} pid={SESSION.proc.pid}"


def require_session() -> TerminalSession:
    """取出现有会话；读取可在进程退出后进行。"""
    if SESSION is None:
        raise RuntimeError("no test session; call terminal_start first")
    return SESSION


def tool_dmi_command(arguments: dict[str, Any]) -> str:
    """发送一条 DMI JSON 命令并等待一行应答。"""
    session = require_session()
    command = arguments.get("command")
    if isinstance(command, (dict, list)):
        line = json.dumps(command, ensure_ascii=False, separators=(",", ":"))
    elif isinstance(command, str):
        line = command
    else:
        raise RuntimeError("command must be a JSON object or a string")
    timeout_ms = int(arguments.get("timeout_ms", 5000))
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
        "description": "Start the DMI test program for one question id. No custom shell command is accepted.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "question": {
                    "type": "string",
                    "enum": list(QUESTION_LOGS),
                    "description": "Question id such as 2.1, 2.7 or 2.0.1.",
                }
            },
            "required": ["question"],
        },
    },
    {
        "name": "dmi_command",
        "description": "Send one DMI JSON command to the running test program and return its response line.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "command": {
                    "type": ["object", "string"],
                    "description": "DMI command object or a complete JSON string.",
                },
                "timeout_ms": {"type": "integer", "default": 5000},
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
        return response(message_id, {"tools": TOOLS})
    if method == "tools/call":
        return handle_call(message_id, params)
    return error(message_id, -32601, f"method not found: {method}")


def main() -> None:
    """标准输入循环；一行一条 JSON-RPC 消息。"""
    log(f"{SERVER_NAME} {SERVER_VERSION} started")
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
