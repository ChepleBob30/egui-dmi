//! DMI 测试集：一个窗口，按命令行参数选择八道题之一。
//! DMI test set: one window, selecting one of the eight questions by argument.

mod questions;
mod shell;

use eframe::egui;
use questions::{QuestionArgumentError, QuestionId};
use shell::TestShell;
use std::path::PathBuf;

/// 测试应用：题目与共享外壳。 / Test app: one question plus the shared shell.
struct TestApp {
    question: Box<dyn questions::TestQuestion>,
    shell: TestShell,
}

impl TestApp {
    /// 初始化设计语言、控制台、日志文件与题目状态。
    /// Initializes the design language, console, log file and question state.
    fn new(
        creation_context: &eframe::CreationContext<'_>,
        question: QuestionId,
        log_path: PathBuf,
    ) -> Self {
        egui_dmi::ui::DesignLanguages::install(&creation_context.egui_ctx);
        Self {
            question: question.build(),
            shell: TestShell::new(&creation_context.egui_ctx, log_path),
        }
    }
}

impl eframe::App for TestApp {
    /// 每帧绘制上边栏、日志面板与题目内容，并推进控制台。
    /// Draws header, log panel and question content, then pumps the console.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.shell.sync_log();
        self.shell.show_header(ui, self.question.title());
        self.shell.show_log(ui);
        egui::CentralPanel::default().show(ui, |ui| {
            self.question.show(ui);
        });
        self.shell.pump(ui);
    }
}

/// 打印命令行用法与题目清单。 / Prints usage and the question list.
fn print_help() {
    eprintln!("用法：dmi-test-set --question <题号> [--log <日志路径>]");
    eprintln!("题号：2.1、2.2、2.3、2.4、2.5、2.6、2.9、2.10");
    eprintln!("示例：dmi-test-set --question 2.1 --log logs/dmi.jsonl");
}

/// 程序入口：解析题号与日志路径，然后启动窗口。
/// Entry: parses the question and log path, then opens the window.
fn main() -> eframe::Result {
    let mut question_text: Option<String> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--question" => question_text = arguments.next(),
            "--log" => log_path = arguments.next().map(PathBuf::from),
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            other => {
                eprintln!("未知参数：{other}");
                print_help();
                std::process::exit(2);
            }
        }
    }
    let question = match question_text {
        Some(text) => match QuestionId::parse(&text) {
            Ok(question) => question,
            Err(error) => {
                eprintln!("{error}");
                print_help();
                std::process::exit(2);
            }
        },
        None => {
            eprintln!("{}", QuestionArgumentError::Missing);
            print_help();
            std::process::exit(2);
        }
    };
    let log_path = log_path.unwrap_or_else(|| PathBuf::from("logs/dmi.jsonl"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([980.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "DMI 测试集",
        options,
        Box::new(move |creation_context| {
            Ok(Box::new(TestApp::new(
                creation_context,
                question,
                log_path,
            )))
        }),
    )
}
