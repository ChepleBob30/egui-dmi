//! 题目统一接口与题号分派。 / Shared question trait and question-id dispatch.

use eframe::egui;

pub mod account;
pub mod appeal;
pub mod basic;
pub mod community;
pub mod dialogue;
pub mod file_edit;
pub mod guess;
pub mod log_search;
pub mod questionnaire;
pub mod restaurant;
pub mod settings;
pub mod vulnerability;

/// 一道测试题：上边栏标题与内容绘制。
/// One test question: header title and content drawing.
pub trait TestQuestion {
    /// 上边栏左侧显示的题号与名称。
    fn title(&self) -> &'static str;
    /// 绘制本题内容；上边栏与日志面板由外壳负责。
    fn show(&mut self, ui: &mut egui::Ui);
    /// 本题是否已经完成；训练题据此自动关闭。
    /// Whether the question is complete; training questions close on true.
    fn finished(&self) -> bool {
        false
    }
}

/// 题目标识。 / Identifiers of every question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionId {
    RestaurantTraining,
    GuessTraining,
    Basic,
    Questionnaire,
    LogSearch,
    Account,
    Settings,
    Dialogue,
    FileEdit,
    Appeal,
    Community,
    Vulnerability,
}

/// 命令行题号错误。 / Command-line question error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestionArgumentError {
    /// 没有提供题号。 / No question was provided.
    Missing,
    /// 题号无法识别。 / The question id is unknown.
    Unknown(String),
}

impl std::fmt::Display for QuestionArgumentError {
    /// 输出可读的错误说明。 / Writes a readable error message.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing => write!(formatter, "缺少 --question 参数。"),
            Self::Unknown(text) => write!(formatter, "未知题号：{text}。"),
        }
    }
}

impl QuestionId {
    /// 解析命令行中的题号，例如 "2.1"。
    /// Parses a question id such as "2.1".
    pub fn parse(text: &str) -> Result<Self, QuestionArgumentError> {
        match text {
            "2.0.1" => Ok(Self::RestaurantTraining),
            "2.0.2" => Ok(Self::GuessTraining),
            "2.1" => Ok(Self::Basic),
            "2.2" => Ok(Self::Questionnaire),
            "2.3" => Ok(Self::LogSearch),
            "2.4" => Ok(Self::Account),
            "2.5" => Ok(Self::Settings),
            "2.6" => Ok(Self::Dialogue),
            "2.7" => Ok(Self::FileEdit),
            "2.8" => Ok(Self::Appeal),
            "2.9" => Ok(Self::Community),
            "2.10" => Ok(Self::Vulnerability),
            other => Err(QuestionArgumentError::Unknown(other.to_owned())),
        }
    }

    /// 是否为训练题。 / Whether this is a training question.
    pub fn is_training(self) -> bool {
        matches!(self, Self::RestaurantTraining | Self::GuessTraining)
    }

    /// 构造题目状态。 / Builds the question state.
    pub fn build(self) -> Box<dyn TestQuestion> {
        match self {
            Self::RestaurantTraining => Box::new(restaurant::RestaurantTraining::new()),
            Self::GuessTraining => Box::new(guess::GuessTraining::new()),
            Self::Basic => Box::new(basic::BasicQuestion::new()),
            Self::Questionnaire => Box::new(questionnaire::QuestionnaireQuestion::new()),
            Self::LogSearch => Box::new(log_search::LogSearchQuestion::new()),
            Self::Account => Box::new(account::AccountQuestion::new()),
            Self::Settings => Box::new(settings::SettingsQuestion::new()),
            Self::Dialogue => Box::new(dialogue::DialogueQuestion::new()),
            Self::FileEdit => Box::new(file_edit::FileEditQuestion::new()),
            Self::Appeal => Box::new(appeal::AppealQuestion::new()),
            Self::Community => Box::new(community::CommunityQuestion::new()),
            Self::Vulnerability => Box::new(vulnerability::VulnerabilityQuestion::new()),
        }
    }
}
