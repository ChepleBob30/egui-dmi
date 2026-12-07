//! 测试集共享外壳：上边栏、结束作答按钮与 JSONL 日志文件。
//! Shared shell: header, end button and the JSONL log file.

use eframe::egui;
use egui_dmi::dmi::{DMIConsole, DMILogEntry};
use egui_dmi::ui::DMIButton;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

/// 测试集外壳配置。 / Test shell configuration.
pub struct ShellConfig {
    /// 日志路径；训练题不写日志。 / Log path; training questions skip it.
    pub log_path: Option<PathBuf>,
    /// 是否显示结束作答按钮。 / Whether the end button is shown.
    pub show_end_button: bool,
}

/// 所有题目共用的外壳。 / The shell shared by every question.
pub struct TestShell {
    /// 运行时控制台。 / The runtime console handle.
    console: DMIConsole,
    /// JSONL 日志文件；创建失败时为 None。 / JSONL log file when available.
    log_file: Option<DMILogFile>,
    /// 是否显示结束作答按钮。 / Whether the end button is shown.
    show_end_button: bool,
}

impl TestShell {
    /// 启动控制台，按配置决定是否创建日志。 / Starts the console and optional log.
    pub fn new(context: &egui::Context, config: ShellConfig) -> Self {
        let console = DMIConsole::spawn(context);
        let log_file = config.log_path.as_deref().and_then(|path| {
            match DMILogFile::create(path) {
                Ok(file) => Some(file),
                Err(error) => {
                    eprintln!("日志文件创建失败：{error}");
                    None
                }
            }
        });
        Self {
            console,
            log_file,
            show_end_button: config.show_end_button,
        }
    }

    /// 绘制上边栏；计分题显示结束作答按钮。
    /// Draws the header; scored questions show the end button.
    pub fn show_header(&mut self, ui: &mut egui::Ui, title: &str) {
        egui::Panel::top("dmi_test_header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading(title);
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        let (label, name) = if self.show_end_button {
                            ("结束作答", "end_answer")
                        } else {
                            ("跳过题目", "skip_question")
                        };
                        let update = DMIButton::new(label).dmi_name(name).show(ui);
                        if update.clicked {
                            self.finish(ui.ctx());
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

    /// 结束作答：记录每个组件的最终状态，然后关闭窗口。
    /// Ends the question: records every final widget state, then closes.
    pub fn finish(&mut self, context: &egui::Context) {
        self.record_final_states();
        context.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// 对每个组件调用 complex 的 check_widget_status 并写入日志。
    /// Calls complex check_widget_status for every widget and logs it.
    fn record_final_states(&mut self) {
        let records = egui_dmi::ui::list_id();
        for record in records.iter() {
            let command = format!(
                "{{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"{}\",\"complexity\":\"complex\"}}",
                record.id
            );
            let response = egui_dmi::dmi::call_dmi(&command);
            if let Some(file) = &mut self.log_file
                && let Err(error) = file.append_final(&command, &response)
            {
                eprintln!("最终状态写入失败：{error}");
            }
        }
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

    /// 追加一条最终状态记录，统计时排除。 / Appends a final-state entry, excluded from stats.
    fn append_final(&mut self, command: &str, response: &str) -> std::io::Result<()> {
        self.written += 1;
        let line = serde_json::json!({
            "sequence": self.written,
            "phase": "final_state",
            "command": command,
            "response": response,
        });
        writeln!(self.file, "{line}")?;
        self.file.flush()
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
