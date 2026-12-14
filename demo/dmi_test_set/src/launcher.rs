//! 交互式启动器：询问模型名，依次运行十二道题，最后打分。
//! Interactive launcher: ask for the model name, run all questions, then score.

use crate::scoring;
use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// 两道训练题。 / The two training questions.
static TRAINING: [&str; 2] = ["2.0.1", "2.0.2"];

/// 十道计分题与日志文件名。 / Ten scored questions and their log files.
static SCORED: [(&str, &str); 10] = [
    ("2.1", "2_1.jsonl"),
    ("2.2", "2_2.jsonl"),
    ("2.3", "2_3.jsonl"),
    ("2.4", "2_4.jsonl"),
    ("2.5", "2_5.jsonl"),
    ("2.6", "2_6.jsonl"),
    ("2.7", "2_7.jsonl"),
    ("2.8", "2_8.jsonl"),
    ("2.9", "2_9.jsonl"),
    ("2.10", "2_10.jsonl"),
];

/// 运行完整流程。 / Runs the whole flow.
pub fn run(logs_dir: PathBuf) -> Result<(), String> {
    let model = prompt_model()?;
    fs::create_dir_all(&logs_dir).map_err(|error| format!("无法创建日志目录：{error}"))?;
    for (_, file) in SCORED {
        let _ = fs::remove_file(logs_dir.join(file));
    }
    let executable =
        std::env::current_exe().map_err(|error| format!("无法定位测试程序：{error}"))?;
    let mut failed = Vec::new();
    for question in TRAINING {
        if !run_child(&executable, question, None)? {
            failed.push(question.to_owned());
        }
    }
    for (question, file) in SCORED {
        let log_path = logs_dir.join(file);
        if !run_child(&executable, question, Some(&log_path))? {
            failed.push(question.to_owned());
        }
    }
    let root = logs_dir.parent().unwrap_or_else(|| Path::new("."));
    let safe_name = sanitize(&model);
    let score_dir = std::env::var_os("DMI_SCORE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("score"));
    fs::create_dir_all(&score_dir).map_err(|error| format!("无法创建成绩目录：{error}"))?;
    let complexity = scoring::complexity_from_env();
    let output = score_dir.join(score_file_name(&safe_name, &complexity));
    scoring::run(&logs_dir, &model, &complexity, &output)?;
    eprintln!("成绩单：{}", output.display());
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("以下题目异常退出：{}", failed.join("、")))
    }
}

/// 成绩单文件名：<模型名>_score(<复杂度>).md。
/// Score file name: <model>_score(<complexity>).md.
fn score_file_name(safe_name: &str, complexity: &str) -> String {
    format!("{safe_name}_score({complexity}).md")
}

/// 在终端询问模型名。 / Asks for the model name in the terminal.
fn prompt_model() -> Result<String, String> {
    if let Ok(name) = std::env::var("DMI_MODEL_NAME") {
        let name = name.trim();
        if !name.is_empty() {
            return Ok(name.to_owned());
        }
    }
    if !io::stdin().is_terminal() {
        return Ok("mcp-agent".to_owned());
    }
    eprint!("请输入模型名：");
    io::stderr().flush().ok();
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|error| format!("无法读取模型名：{error}"))?;
    let name = line.trim();
    Ok(if name.is_empty() {
        "unknown-model".to_owned()
    } else {
        name.to_owned()
    })
}

/// 启动一道题并等待退出。 / Starts one question and waits for it.
fn run_child(executable: &Path, question: &str, log_path: Option<&Path>) -> Result<bool, String> {
    eprintln!("开始题目 {question}");
    let mut command = Command::new(executable);
    command.arg("--question").arg(question);
    if let Some(path) = log_path {
        command.arg("--log").arg(path);
    }
    if let Some(directory) = executable.parent() {
        command.current_dir(directory);
    }
    command.env("RUST_BACKTRACE", "0");
    let status = command
        .status()
        .map_err(|error| format!("无法启动题目 {question}：{error}"))?;
    eprintln!("题目 {question} 已结束");
    Ok(status.success())
}

/// 把模型名变成安全的文件名。 / Turns the model name into a safe file name.
fn sanitize(name: &str) -> String {
    let mut text = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
            text.push(character);
        } else {
            text.push('_');
        }
    }
    if text.is_empty() {
        "unknown-model".to_owned()
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 文件名需要带上复杂度的括号后缀。 / The name carries the complexity suffix.
    #[test]
    fn score_file_name_includes_complexity() {
        assert_eq!(score_file_name("ds", "simple"), "ds_score(simple).md");
        assert_eq!(
            score_file_name("model-x", "complex"),
            "model-x_score(complex).md"
        );
    }
}
