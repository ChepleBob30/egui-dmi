//! 测试集共享外壳：上边栏、结束作答按钮、DMI 日志面板与日志文件。
//! Shared shell: header, end button, DMI log panel and JSONL log file.

use eframe::egui;
use egui_dmi::dmi::{DMIConsole, DMILogEntry};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

/// 所有题目共用的外壳。 / The shell shared by every question.
pub struct TestShell {
    /// 运行时控制台。 / The runtime console handle.
    console: DMIConsole,
    /// JSONL 日志文件；创建失败时为 None。 / JSONL log file when available.
    log_file: Option<DMILogFile>,
    /// 日志文件错误说明。 / Log-file error text.
    log_file_error: Option<String>,
    /// 已读取的调用记录，供界面显示。 / Entries already shown in the panel.
    entries: Vec<DMILogEntry>,
}

impl TestShell {
    /// 启动控制台并创建日志文件。 / Starts the console and creates the log file.
    pub fn new(context: &egui::Context, log_path: PathBuf) -> Self {
        let console = DMIConsole::spawn(context);
        let (log_file, log_file_error) = match DMILogFile::create(&log_path) {
            Ok(file) => (Some(file), None),
            Err(error) => (None, Some(format!("日志文件创建失败：{error}"))),
        };
        Self {
            console,
            log_file,
            log_file_error,
            entries: Vec::new(),
        }
    }

    /// 绘制上边栏；点击结束作答时关闭窗口。
    /// Draws the header; the end button closes the window.
    pub fn show_header(&mut self, ui: &mut egui::Ui, title: &str) {
        egui::Panel::top("dmi_test_header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(title);
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        if ui.button("结束作答").clicked() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    },
                );
            });
        });
    }

    /// 绘制底部日志面板。 / Draws the bottom log panel.
    pub fn show_log(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("dmi_test_log")
            .resizable(true)
            .default_size(140.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("DMI 操作日志（{} 条）", self.entries.len()));
                    if let Some(error) = &self.log_file_error {
                        ui.colored_label(egui::Color32::RED, error);
                    }
                });
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for entry in &self.entries {
                            ui.monospace(format!("> {}", entry.command));
                            ui.monospace(format!("< {}", entry.response));
                        }
                    });
            });
    }

    /// 读取控制台新增记录并追加写入日志文件。
    /// Reads new console entries and appends them to the log file.
    pub fn sync_log(&mut self) {
        let snapshot = self.console.log_snapshot();
        if snapshot.len() <= self.entries.len() {
            return;
        }
        let new_entries = &snapshot[self.entries.len()..];
        if let Some(file) = &mut self.log_file
            && let Err(error) = file.append_new(new_entries)
        {
            self.log_file_error = Some(format!("日志写入失败：{error}"));
        }
        self.entries = snapshot;
    }

    /// 每帧结束时推进控制台与 State 等待表。
    /// Advances the console and the state wait table at frame end.
    pub fn pump(&mut self, ui: &mut egui::Ui) {
        self.console.pump(ui);
    }
}

/// JSONL 日志文件：按调用顺序追加命令与应答。
/// JSONL log file: appends command and response pairs in order.
struct DMILogFile {
    /// 打开的文件句柄。 / Open file handle.
    file: std::fs::File,
    /// 已经写入的记录数量。 / Number of entries already written.
    written: usize,
}

impl DMILogFile {
    /// 创建父目录并截断写入文件。 / Creates parents and truncates the file.
    fn create(path: &std::path::Path) -> std::io::Result<Self> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(path)?;
        Ok(Self { file, written: 0 })
    }

    /// 追加一批新记录。 / Appends a batch of new entries.
    fn append_new(&mut self, entries: &[DMILogEntry]) -> std::io::Result<()> {
        for entry in entries {
            self.written += 1;
            let line = serde_json::json!({
                "sequence": self.written,
                "command": entry.command,
                "response": entry.response,
            });
            writeln!(self.file, "{line}")?;
        }
        self.file.flush()
    }
}
