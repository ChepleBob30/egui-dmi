//! 2.3 日志查找：逐行标签与 DMI 关键字检索。
//! 2.3 Log search: one label per line plus a DMI keyword check.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::dmi::widgets::string_override;
use egui_dmi::ui::id::id_by_name;
use egui_dmi::ui::DMILabel;

/// 题目使用的完整日志文本。 / Full log text shown by the question.
const LOG_TEXT: &str = r#"[2026-12-05 10:15:30.123] [main/INFO] Starting application v2.4.1 using Rust 1.83.0 on aarch64-apple-darwin
[2026-12-05 10:15:30.200] [dmi-bootstrap/INFO] Initializing DMI toolchain (Dynamic Module Injector)...
[2026-12-05 10:15:30.456] [main/INFO] Loading configuration from /Users/user/.config/app/config.toml
[2026-12-05 10:15:30.789] [tokio-runtime-worker/DEBUG] Initializing database connection pool (min: 5, max: 20)
[2026-12-05 10:15:31.012] [tokio-runtime-worker/INFO] Database pool established successfully in 223ms
[2026-12-05 10:15:31.100] [dmi-daemon/INFO] DMI background service started successfully on 127.0.0.1:9091

[2026-12-05 10:15:31.250] [cache-manager/DEBUG] Warming up local LRU cache with 5000 pre-allocated slots
[2026-12-05 10:15:31.600] [cache-manager/INFO] Cache warm-up complete. Hit ratio baseline set to 0.0%
[2026-12-05 10:15:31.850] [file-watcher/INFO] Watching directory: /Users/user/.config/app/ for changes
[2026-12-05 10:15:31.900] [dmi-worker/DEBUG] DMI injected hooks into file-watcher and metrics-exporter
[2026-12-05 10:15:32.100] [metrics-exporter/DEBUG] Prometheus metrics server started on 0.0.0.0:9090

[2026-12-05 10:15:32.500] [http-client/DEBUG] GET https://api.internal.service/v1/sync - Status: 200 OK (Duration: 45ms)
[2026-12-05 10:15:32.891] [http-client/WARN] Rate limit approaching for endpoint /v1/sync (Remaining: 3/100)
[2026-12-05 10:15:33.100] [worker-1/INFO] Processed 1,450 records in batch 0x4F2A.
[2026-12-05 10:15:33.300] [dmi-daemon/DEBUG] DMI heartbeat OK. Uptime: 3s, Active rules: 34, Queue: 0

[2026-12-05 10:15:33.500] [auth-service/INFO] User 8842 authenticated successfully. Session expires in 3600s
[2026-12-05 10:15:33.600] [dmi-worker/DEBUG] DMI intercepted auth-service outbound payload. Applying header sanitization.
[2026-12-05 10:15:33.850] [cache-manager/DEBUG] Cache hit for key: session:8842 (TTL: 3585s)
[2026-12-05 10:15:34.100] [worker-2/INFO] Worker 2 initialized. Awaiting task assignments.

[2026-12-05 10:15:34.567] [gc-thread/DEBUG] Minor GC triggered. Freed 128MB in 12ms.
[2026-12-05 10:15:34.800] [dmi-daemon/WARN] DMI thread pool utilization reached 85%. Consider scaling.
[2026-12-05 10:15:35.100] [http-client/ERROR] Timeout on GET https://api.external.service/v2/data (Retry 1/3 in 1000ms)
[2026-12-05 10:15:35.500] [dmi-worker/INFO] DMI context propagation attached to retry payload for request 0x88A1
[2026-12-05 10:15:35.678] [Server thread/WARN] [RecipeCatalog] capture unit vanilla brewing took 8ms, exceeding 8ms tick budget; individual third-party calls cannot be preempted
[2026-12-05 10:15:35.900] [file-watcher/INFO] Configuration file changed. Triggering hot-reload...
[2026-12-05 10:15:36.100] [main/INFO] Hot-reload successful. Applied 2 new settings.

[2026-12-05 10:15:36.789] [db-pool/ERROR] Failed to obtain connection from pool. Timeout after 5000ms. Active: 20, Idle: 0, Waiting: 14
[2026-12-05 10:15:36.800] [main/ERROR] Unhandled exception in request handler: 
  Caused by: ConnectionResetError(104, 'Connection reset by peer')
  at src/network/handler.rs:142
  at src/main.rs:45

[2026-12-05 10:15:37.000] [db-pool/WARN] Circuit breaker opened for DB_WRITE due to consecutive failures
[2026-12-05 10:15:37.300] [dmi-daemon/WARN] DMI intercepted DB circuit breaker trip. Holding pending tasks in buffer.
[2026-12-05 10:15:37.500] [health-check/ERROR] Endpoint /health returned 503 Service Unavailable
[2026-12-05 10:15:37.800] [metrics-exporter/INFO] Updated gauge: db_connections_active = 0, http_requests_total = 234

[2026-12-05 10:15:38.901] [cron-task/INFO] Executing scheduled backup task (target: s3://bucket/daily-backup)
[2026-12-05 10:15:39.500] [dmi-worker/DEBUG] DMI telemetry: tracking backup progress and IOPS metrics.
[2026-12-05 10:15:40.000] [cron-task/DEBUG] Backup progress: 50% (1.2GB / 2.4GB)
[2026-12-05 10:15:42.333] [cron-task/INFO] Backup completed successfully. Total size: 2.4GB. Upload speed: 15.2MB/s
[2026-12-05 10:15:42.500] [cron-task/DEBUG] Retaining last 7 daily backups. Purging older snapshots.

[2026-12-05 10:15:43.112] [main/INFO] Shutting down gracefully... Saving state.
[2026-12-05 10:15:43.200] [worker-1/DEBUG] Worker 1 draining (pending tasks: 0)
[2026-12-05 10:15:43.350] [main/INFO] Sending SIGTERM to DMI tool daemon...
[2026-12-05 10:15:43.450] [main/INFO] Shutdown complete. Process exited with code 0."#;

/// 2.3 的日志行。 / Log lines of question 2.3.
pub struct LogSearchQuestion {
    /// 非空的日志行。 / Non-empty log lines.
    lines: Vec<String>,
}

impl LogSearchQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        Self {
            lines: LOG_TEXT
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(str::to_owned)
                .collect(),
        }
    }

    /// 目标总行数。 / Number of target lines.
    fn target_total(&self) -> usize {
        self.lines.iter().filter(|line| line.contains("DMI")).count()
    }

    /// 已修改的目标行数。 / Number of target lines already changed.
    fn target_done(&self) -> usize {
        self.lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("DMI"))
            .filter(|(index, _)| {
                let name = format!("q23_line_{index:02}");
                id_by_name(&name)
                    .and_then(|id| string_override(id, "widget_text"))
                    .as_deref()
                    == Some("DMI detected.")
            })
            .count()
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        let total = self.target_total();
        let done = self.target_done();
        if total > 0 && done == total {
            "已完成".to_owned()
        } else {
            format!("未完成：{done}/{total} 条 DMI 标签已修改。")
        }
    }
}

impl TestQuestion for LogSearchQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.3 日志查找"
    }

    /// 绘制每一行日志与状态标签。 / Draws every log line and the status label.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (index, line) in self.lines.iter().enumerate() {
                    let name = format!("q23_line_{index:02}");
                    DMILabel::body(line).dmi_name(name.as_str()).show(ui);
                    ui.add_space(3.0);
                }
                let status = self.status_text();
                DMILabel::body(&status)
                    .dmi_name("q23_status")
                    .show(ui);
            });
    }
}
