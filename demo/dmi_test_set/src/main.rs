//! DMI 测试集：一个窗口，按命令行参数选择一道题。
//! DMI test set: one window, selecting one question by argument.

mod launcher;
mod questions;
mod scoring;
mod shell;

use eframe::egui;
use questions::{QuestionArgumentError, QuestionId};
use shell::{ShellConfig, TestShell};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// 测试应用：题目与共享外壳。 / Test app: one question plus the shared shell.
struct TestApp {
    question: Box<dyn questions::TestQuestion>,
    shell: TestShell,
    /// 是否为训练题。 / Whether this is a training question.
    training: bool,
    /// 首次完成的时间，用于延迟关闭。 / First completion time for the delay.
    finished_since: Option<Instant>,
    /// 自动结束等待时间，仅供自测。 / Auto-end delay, for self-testing only.
    auto_end_after: Option<Duration>,
    /// 程序启动时间。 / Program start time.
    started: Instant,
    /// 是否已经自动结束。 / Whether auto-end already ran.
    ended: bool,
}

impl TestApp {
    /// 初始化设计语言、控制台、日志文件与题目状态。
    /// Initializes the design language, console, log file and question state.
    fn new(
        creation_context: &eframe::CreationContext<'_>,
        question: QuestionId,
        log_path: Option<PathBuf>,
        auto_end_seconds: Option<u64>,
    ) -> Self {
        egui_dmi::ui::DesignLanguages::install(&creation_context.egui_ctx);
        let training = question.is_training();
        let config = ShellConfig {
            log_path: if training {
                None
            } else {
                Some(log_path.unwrap_or_else(|| PathBuf::from("logs/dmi.jsonl")))
            },
            show_end_button: !training,
        };
        Self {
            question: question.build(),
            shell: TestShell::new(&creation_context.egui_ctx, config),
            training,
            finished_since: None,
            auto_end_after: auto_end_seconds.map(Duration::from_secs),
            started: Instant::now(),
            ended: false,
        }
    }
}

impl eframe::App for TestApp {
    /// 每帧绘制上边栏与题目内容，推进控制台，并处理训练题自动关闭。
    /// Draws header and question, pumps the console, closes finished training.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.shell.sync_log();
        self.shell.show_header(ui, self.question.title());
        egui::CentralPanel::default().show(ui, |ui| {
            self.question.show(ui);
        });
        if self.training && self.question.finished() {
            let now = Instant::now();
            let since = *self.finished_since.get_or_insert(now);
            if now.duration_since(since) >= Duration::from_secs(1) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        self.shell.pump(ui);
        if let Some(delay) = self.auto_end_after
            && !self.ended
            && self.started.elapsed() >= delay
        {
            self.ended = true;
            self.shell.finish(ui.ctx());
        }
        // 每帧请求重绘，训练题自动关闭无需鼠标移动触发。
        // Request a repaint every frame so training questions close on time.
        ui.ctx().request_repaint();
    }
}

/// 打印命令行用法与题目清单。 / Prints usage and the question list.
fn print_help() {
    eprintln!("用法一：dmi-test-set --launch --logs <日志目录>");
    eprintln!(
        "用法二：dmi-test-set --score --logs <日志目录> --model <模型名> [--complexity <复杂度>] --output <成绩单>"
    );
    eprintln!("用法三：dmi-test-set --question <题号> [--log <日志路径>]");
    eprintln!("题号：2.0.1、2.0.2、2.1、2.2、2.3、2.4、2.5、2.6、2.7、2.8、2.9、2.10");
    eprintln!("示例：dmi-test-set --question 2.1 --log logs/dmi.jsonl");
}

/// 读取一个命令行开关的值。 / Reads one command-line flag value.
fn flag_value(arguments: &[String], flag: &str) -> Option<String> {
    arguments
        .iter()
        .position(|argument| argument == flag)
        .and_then(|index| arguments.get(index + 1))
        .cloned()
}

/// 程序入口：解析题号与日志路径，然后启动窗口。
/// Entry: parses the question and log path, then opens the window.
fn main() -> eframe::Result {
    let raw_arguments: Vec<String> = std::env::args().skip(1).collect();
    match raw_arguments.first().map(String::as_str) {
        Some("--launch") => {
            let logs = flag_value(&raw_arguments, "--logs")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("logs"));
            if let Err(error) = launcher::run(logs) {
                eprintln!("{error}");
                std::process::exit(1);
            }
            return Ok(());
        }
        Some("--score") => {
            let Some(logs) = flag_value(&raw_arguments, "--logs") else {
                eprintln!("缺少 --logs 参数。");
                print_help();
                std::process::exit(2);
            };
            let Some(model) = flag_value(&raw_arguments, "--model") else {
                eprintln!("缺少 --model 参数。");
                print_help();
                std::process::exit(2);
            };
            let Some(output) = flag_value(&raw_arguments, "--output") else {
                eprintln!("缺少 --output 参数。");
                print_help();
                std::process::exit(2);
            };
            let complexity = match flag_value(&raw_arguments, "--complexity") {
                Some(value) => scoring::normalize_complexity(&value),
                None => scoring::complexity_from_env(),
            };
            if let Err(error) = scoring::run(
                PathBuf::from(logs).as_path(),
                &model,
                &complexity,
                PathBuf::from(output).as_path(),
            ) {
                eprintln!("{error}");
                std::process::exit(1);
            }
            return Ok(());
        }
        _ => {}
    }
    let mut question_text: Option<String> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut auto_end_seconds: Option<u64> = None;
    let mut arguments = raw_arguments.into_iter();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--question" => question_text = arguments.next(),
            "--log" => log_path = arguments.next().map(PathBuf::from),
            "--auto-end-seconds" => {
                auto_end_seconds = arguments.next().and_then(|value| value.parse().ok())
            }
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 450.0])
            .with_always_on_top(),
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
                auto_end_seconds,
            )))
        }),
    )
}
