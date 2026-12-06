//! 测试集共享外壳：上边栏、结束作答按钮与 JSONL 日志文件。
//! Shared shell: header, end button and the JSONL log file.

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
}

impl TestShell {
    /// 启动控制台并创建日志文件。 / Starts the console and creates the log file.
    pub fn new(context: &egui::Context, log_path: PathBuf) -> Self {
        let console = DMIConsole::spawn(context);
        let log_file = match DMILogFile::create(&log_path) {
            Ok(file) => Some(file),
            Err(error) => {
                eprintln!("日志文件创建失败：{error}");
                None
            }
        };
        Self { console, log_file }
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

    /// 读取终端控制台的新记录并追加写入日志文件。
    /// Reads new terminal entries and appends them to the log file.
    pub fn sync_log(&mut self) {
        let Some(file) = &mut self.log_file else {
            return;
        };
        let snapshot = self.console.log_snapshot();
        if snapshot.len() <= file.written {
            return;
        }
        let new_entries = &snapshot[file.written..];
        if let Err(error) = file.append_new(new_entries) {
            eprintln!("日志写入失败：{error}");
        }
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
