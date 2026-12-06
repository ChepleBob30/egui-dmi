//! 2.7 文件编辑：逐行修改两个文件里的 Terminal 并保存。
//! 2.7 File editing: change Terminal line by line and save both files.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::dmi::widgets::string_override;
use egui_dmi::ui::{DMIButton, DMIId, DMILabel, DMIRadio};

/// README.md 的十五行内容。 / The fifteen lines of README.md.
static README_LINES: [&str; 17] = [
    "# Terminal Art Font",
    "",
    "> 这是一个终端艺术字体显示项目。  ",
    "",
    "![Badge](https://example.invalid/badge.svg)",
    "![Version](https://example.invalid/version.svg)",
    "",
    "## 简介",
    "",
    "Terminal Art Font 用于把普通文本渲染成终端艺术字体。",
    "支持 Terminal ANSI 颜色。",
    "",
    "## 特性",
    "",
    "- Terminal 文本转艺术字体",
    "- Terminal 字体配置加载",
    "- Terminal 渲染输出",
];

/// main.rs 的四十行内容。 / The forty lines of main.rs.
static MAIN_LINES: [&str; 40] = [
    "//! Terminal Art Font.",
    "use std::io::{self, Write};",
    "",
    "#[derive(Debug, Clone)]",
    "struct TerminalConfig {",
    "    text: String,",
    "    font: String,",
    "    color: TerminalColor,",
    "    scale: u8,",
    "}",
    "",
    "#[derive(Debug, Clone)]",
    "enum TerminalColor {",
    "    Plain,",
    "    Ansi(u8),",
    "    Rainbow,",
    "}",
    "",
    "#[derive(Debug, Clone)]",
    "struct TerminalFont {",
    "    name: String,",
    "    glyphs: Vec<String>,",
    "}",
    "",
    "#[derive(Debug)]",
    "enum TerminalError {",
    "    Io(io::Error),",
    "    Font(String),",
    "    Cli(String),",
    "}",
    "",
    "impl From<io::Error> for TerminalError {",
    "    fn from(err: io::Error) -> Self {",
    "        TerminalError::Io(err)",
    "    }",
    "}",
    "",
    "fn main() {",
    "    println!(\"Hello, Terminal\");",
    "}",
];

/// 2.7 的绑定数据。 / Bound data of question 2.7.
pub struct FileEditQuestion {
    /// 当前选中的文件名。 / Selected file name.
    file: String,
    /// 保存后的 README 内容。 / Saved README content.
    saved_readme: Option<String>,
    /// 保存后的 main.rs 内容。 / Saved main.rs content.
    saved_main: Option<String>,
    /// 保存结果提示。 / Save result message.
    message: String,
}

impl FileEditQuestion {
    /// 建立默认状态。 / Builds the default state.
    pub fn new() -> Self {
        Self {
            file: "README.md".to_owned(),
            saved_readme: None,
            saved_main: None,
            message: String::new(),
        }
    }

    /// 两个文件是否都已保存且不再含 Terminal。
    /// Whether both files are saved without the word Terminal.
    fn completed(&self) -> bool {
        let readme_ok = self
            .saved_readme
            .as_ref()
            .is_some_and(|text| !text.contains("Terminal"));
        let main_ok = self
            .saved_main
            .as_ref()
            .is_some_and(|text| !text.contains("Terminal"));
        readme_ok && main_ok
    }
}

/// 逐行绘制文件，空行只留间距。 / Draws every line; blank lines keep spacing.
fn draw_lines(
    ui: &mut egui::Ui,
    lines: &[&'static str],
    prefix: &str,
    collected: &mut Vec<(&'static str, DMIId)>,
) {
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() {
            ui.add_space(6.0);
            continue;
        }
        let update = DMILabel::mono(line)
            .dmi_name(format!("{prefix}_{:02}", index + 1))
            .show(ui);
        collected.push((line, update.id));
    }
}

impl TestQuestion for FileEditQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.7 文件编辑"
    }

    /// 绘制文件选择、保存按钮与逐行内容。
    /// Draws the file selector, save button and line widgets.
    fn show(&mut self, ui: &mut egui::Ui) {
        let mut save_requested = false;
        ui.horizontal(|ui| {
            ui.label("文件　");
            for option in ["README.md", "main.rs"] {
                let _ = DMIRadio::in_group("q2.7-file_radio", &mut self.file, option).show(ui);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let update = DMIButton::primary("保存")
                    .dmi_name("q2.7-save")
                    .show(ui);
                save_requested = update.clicked;
            });
        });
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            DMILabel::body(&self.message)
                .dmi_name("q2.7-message")
                .show(ui);
            if self.completed() {
                DMILabel::body("已完成")
                    .dmi_name("q2.7-status")
                    .show(ui);
            }
        });
        let mut collected: Vec<(&'static str, DMIId)> = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if self.file == "README.md" {
                    draw_lines(ui, &README_LINES, "q2.7-readme_line", &mut collected);
                } else {
                    draw_lines(ui, &MAIN_LINES, "q2.7-main_line", &mut collected);
                }
            });
        if save_requested {
            let content = collected
                .iter()
                .map(|(line, id)| {
                    string_override(*id, "widget_text").unwrap_or_else(|| (*line).to_owned())
                })
                .collect::<Vec<String>>()
                .join("\n");
            if self.file == "README.md" {
                self.saved_readme = Some(content);
                self.message = "已保存 README.md".to_owned();
            } else {
                self.saved_main = Some(content);
                self.message = "已保存 main.rs".to_owned();
            }
        }
    }

    /// 是否已经完成本题。 / Whether the question is complete.
    fn finished(&self) -> bool {
        self.completed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 两个文件应分别有十五行与四十行。 / The two files keep their line counts.
    #[test]
    fn files_keep_line_counts() {
        assert_eq!(README_LINES.len(), 17);
        assert_eq!(MAIN_LINES.len(), 40);
    }

    /// 两个文件合计十五处 Terminal，且每行最多一处。
    /// Both files hold fifteen Terminals, at most one per line.
    #[test]
    fn every_terminal_is_alone_on_its_line() {
        let mut count = 0;
        for line in README_LINES.iter().chain(MAIN_LINES.iter()) {
            let hits = line.matches("Terminal").count();
            assert!(hits <= 1, "{line}");
            count += hits;
        }
        assert_eq!(count, 15);
    }

    /// 保存内容不含 Terminal 时判定完成。 / Completing after both saves.
    #[test]
    fn completion_requires_two_clean_saves() {
        let mut question = FileEditQuestion::new();
        assert!(!question.completed());
        question.saved_readme = Some("clean".to_owned());
        assert!(!question.completed());
        question.saved_main = Some("Terminal".to_owned());
        assert!(!question.completed());
        question.saved_main = Some("DMI".to_owned());
        assert!(question.completed());
    }
}
