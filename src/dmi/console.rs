//! 运行时控制台：在终端输入和界面绘制循环之间传递命令。
//! Runtime console: terminal JSON lines bridged to the UI frame loop.

use crate::dmi::call::{self, DMIComplexity, DMIFailure, fail_response};
use egui::{Context, Ui};
use std::io::{Stdin, Write};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 等待一条命令结果的最长时间，取值 10 秒。
/// Console response timeout in seconds, fixed at ten.
pub const CONSOLE_TIMEOUT_SECONDS: f32 = 10.0;

/// 控制台层错误：UI 未在超时内消费命令（区别于 call_dmi 的命令级错误）。
/// Console-layer failure: the frame loop never answered in time.
pub const CONSOLE_TIMEOUT: DMIFailure = DMIFailure {
    code: "CONSOLE_TIMEOUT",
    reason: "Console timeout.",
    suggestion: "Check that the app calls DMIConsole::pump each frame.",
};

/// 一次 DMI 调用：原始命令与程序应答。
/// One DMI call: the raw command and the response the program produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DMILogEntry {
    /// 控制台收到的完整命令文本。
    pub command: String,
    /// 程序送回并打印的完整应答文本。
    pub response: String,
}

/// 线程与界面共享的数据：待处理命令、结果送回通道、超时与调用日志。
/// Shared core: inbox, reply channels, timeout and the call log.
struct ConsoleShared {
    /// 待处理命令列表：控制台线程写入，界面每帧结束时取走。
    /// Inbox: pushed by the reader thread, drained at frame start.
    inbox: Mutex<Vec<(String, Sender<String>)>>,
    /// 等待结果返回的最长时间（秒）。 / Reply wait timeout in seconds.
    timeout_seconds: f32,
    /// 按调用顺序保存的命令与应答。 / Command and response pairs in order.
    log: Mutex<Vec<DMILogEntry>>,
    /// 是否已经完成第一帧绘制。 / Whether the first frame has been drawn.
    first_frame: Mutex<bool>,
}

impl ConsoleShared {
    /// 等待第一帧绘制，确保注册表已有组件。
    /// Waits for the first frame so the registry is populated.
    fn wait_first_frame(&self, seconds: f32) -> bool {
        let deadline = std::time::Instant::now() + Duration::from_secs_f32(seconds);
        loop {
            if *self
                .first_frame
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
            {
                return true;
            }
            if std::time::Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

/// 运行时控制台：保存共享数据；控制台线程由 spawn 启动。
/// Runtime console handle; the reader thread starts with `spawn`.
pub struct DMIConsole {
    /// 与控制台线程共享的数据。 / Core shared with the console thread.
    shared: Arc<ConsoleShared>,
}

impl DMIConsole {
    /// 启动控制台线程；没有终端输入时，线程直接安静地结束。
    /// Spawns the reader thread; silent exit when stdin is unavailable.
    pub fn spawn(ctx: &Context) -> Self {
        Self::spawn_with_timeout(ctx, CONSOLE_TIMEOUT_SECONDS)
    }

    /// 带自定义超时的启动入口（测试注入短超时）。
    /// Spawn with a custom timeout, used by tests for fast timeout paths.
    fn spawn_with_timeout(ctx: &Context, timeout_seconds: f32) -> Self {
        let shared = Arc::new(ConsoleShared {
            inbox: Mutex::new(Vec::new()),
            timeout_seconds,
            log: Mutex::new(Vec::new()),
            first_frame: Mutex::new(false),
        });
        let thread_shared = Arc::clone(&shared);
        let repaint_context = ctx.clone();
        std::thread::spawn(move || console_loop(thread_shared, repaint_context));
        Self { shared }
    }

    /// 读取从启动到现在的全部调用日志，返回一份副本。
    /// Returns a copy of every call recorded since startup.
    pub fn log_snapshot(&self) -> Vec<DMILogEntry> {
        self.shared
            .log
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// 每帧绘制结束时调用：取出全部命令逐条执行，随后推进 State 等待表。
    /// Frame-end pump: run queued commands, then advance the state wait table.
    pub fn pump(&self, ui: &mut Ui) {
        *self
            .shared
            .first_frame
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        let batch: Vec<(String, Sender<String>)> = {
            let mut inbox = self
                .shared
                .inbox
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            std::mem::take(&mut *inbox)
        };
        let had_commands = !batch.is_empty();
        for (command, sender) in batch {
            call::execute(&command, sender);
        }
        // 等待表每帧检查超时；有命令时请求下一帧，保证可见性切换及时生效。
        // The wait table checks timeouts; commands ask for the next repaint.
        crate::dmi::state::step_sessions();
        if had_commands {
            ui.ctx().request_repaint();
        }
    }
}

/// 整理一行输入：去掉空白；空行返回 None，不做应答。
/// Normalizes one input line; blank input is skipped silently.
fn normalize_line(line: &str) -> Option<String> {
    let command = line.trim().to_owned();
    (!command.is_empty()).then_some(command)
}

/// 等待一条命令的结果；超时则返回 CONSOLE_TIMEOUT 应答。
/// Waits the paired reply; a timeout becomes a CONSOLE_TIMEOUT response.
fn wait_outcome(receiver: &Receiver<String>, seconds: f32) -> String {
    receiver
        .recv_timeout(Duration::from_secs_f32(seconds))
        .unwrap_or_else(|_| fail_response(&CONSOLE_TIMEOUT, DMIComplexity::Standard))
}

/// 控制台线程主循环：读一行、排队、唤醒界面、等待结果、打印。
/// Reader loop: line in, paired response out, until stdin reaches EOF.
fn console_loop(shared: Arc<ConsoleShared>, ctx: Context) {
    let stdin: Stdin = std::io::stdin();
    let mut line = String::new();
    loop {
        line.clear();
        match stdin.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let Some(command) = normalize_line(&line) else {
            continue;
        };
        let (sender, receiver) = mpsc::channel();
        // 观察类命令不依赖界面帧，窗口被遮挡时也能立即应答。
        // Observation commands reply immediately even when the window is occluded.
        if call::requires_frame(&command) {
            {
                let mut inbox = shared
                    .inbox
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                inbox.push((command.clone(), sender));
            }
            ctx.request_repaint();
        } else {
            // 启动早期先等第一帧，避免注册表为空时返回空列表。
            // Wait for the first frame early so the registry is populated.
            if !shared.wait_first_frame(shared.timeout_seconds) {
                let _ = sender.send(fail_response(&CONSOLE_TIMEOUT, DMIComplexity::Standard));
                continue;
            }
            call::execute(&command, sender);
        }
        let response = wait_outcome(&receiver, shared.timeout_seconds);
        {
            let mut log = shared
                .log
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            log.push(DMILogEntry {
                command,
                response: response.clone(),
            });
        }
        let mut output = std::io::stdout().lock();
        let _ = writeln!(output, "{response}");
        let _ = output.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 创建不启动线程的控制台对象，供队列逻辑测试使用。
    /// Threadless console handle with a controllable timeout.
    fn test_console(timeout_seconds: f32) -> DMIConsole {
        DMIConsole {
            shared: Arc::new(ConsoleShared {
                inbox: Mutex::new(Vec::new()),
                timeout_seconds,
                log: Mutex::new(Vec::new()),
                first_frame: Mutex::new(false),
            }),
        }
    }

    /// 模拟终端注入一条命令，返回它的结果接收端。
    /// Submits one command exactly like the reader thread would.
    fn submit(shared: &Arc<ConsoleShared>, command: &str) -> Receiver<String> {
        let (sender, receiver) = mpsc::channel();
        shared
            .inbox
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push((command.to_owned(), sender));
        receiver
    }

    /// 命令在 pump 调用中全部执行，结果按原顺序送回。
    /// Commands run inside the pumping frame; replies keep pairing order.
    #[test]
    fn pump_answers_commands_within_the_frame() {
        let console = test_console(10.0);
        let greet = submit(
            &console.shared,
            "{\"request_type\":\"OBSERVATION\",\"interface\":\"greet\",\"target_id\":0,\"complexity\":\"simple\"}",
        );
        let broken = submit(&console.shared, "{not json");
        egui::__run_test_ui(|ui| {
            console.pump(ui);
        });
        assert_eq!(
            greet.recv().unwrap(),
            "{\"result\":\"OK\",\"greet_text\":\"hello.\"}"
        );
        assert!(broken.recv().unwrap().contains("COMMAND_JSON_INVALID"));
    }

    /// 没有执行 pump 时，等待超时会得到 CONSOLE_TIMEOUT。
    /// Unanswered commands resolve to CONSOLE_TIMEOUT via recv timeout.
    #[test]
    fn unanswered_command_times_out() {
        let console = test_console(0.2);
        let receiver = submit(&console.shared, "{\"request_type\":\"OBSERVATION\"}");
        let response = wait_outcome(&receiver, console.shared.timeout_seconds);
        assert!(response.contains("CONSOLE_TIMEOUT"), "{response}");
    }

    /// 日志入口按调用顺序返回命令与应答。
    /// The log accessor returns command and response pairs in order.
    #[test]
    fn log_snapshot_returns_entries_in_order() {
        let console = test_console(10.0);
        {
            let mut log = console
                .shared
                .log
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            log.push(DMILogEntry {
                command: "first".to_owned(),
                response: "one".to_owned(),
            });
            log.push(DMILogEntry {
                command: "second".to_owned(),
                response: "two".to_owned(),
            });
        }
        let entries = console.log_snapshot();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].command, "first");
        assert_eq!(entries[1].response, "two");
    }

    /// 空行被忽略；普通行去掉空白后作为命令处理。
    /// Blank lines skip; content lines are trimmed into commands.
    #[test]
    fn blank_lines_are_skipped() {
        assert_eq!(normalize_line("   \n"), None);
        assert_eq!(normalize_line(" {} \r\n"), Some("{}".to_owned()));
    }
}
