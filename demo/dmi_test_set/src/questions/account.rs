//! 2.4 账户登录：登录页与注册页。
//! 2.4 Account login: login and registration pages.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMILabel, DMITextInput};
use std::collections::HashMap;

/// 当前显示的页面。 / The page currently shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AccountPage {
    Login,
    Register,
}

/// 2.4 的绑定数据。 / Bound data of question 2.4.
pub struct AccountQuestion {
    /// 当前页面。 / Current page.
    page: AccountPage,
    /// 登录账户名。 / Login account name.
    login_name: String,
    /// 登录密码。 / Login password.
    login_password: String,
    /// 注册账户名。 / Registration account name.
    register_name: String,
    /// 注册密码。 / Registration password.
    register_password: String,
    /// 注册邮箱。 / Registration email.
    register_email: String,
    /// 已注册账户：名称到密码与邮箱。 / Registered accounts.
    accounts: HashMap<String, (String, String)>,
    /// 页面消息。 / Page message.
    message: String,
}

impl AccountQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        Self {
            page: AccountPage::Login,
            login_name: String::new(),
            login_password: String::new(),
            register_name: String::new(),
            register_password: String::new(),
            register_email: String::new(),
            accounts: HashMap::new(),
            message: String::new(),
        }
    }

    /// 处理登录按钮。 / Handles the login button.
    fn login(&mut self) {
        if self.login_name.trim().is_empty() || self.login_password.is_empty() {
            self.message = "错误：有未填写的参数".to_owned();
            return;
        }
        match self.accounts.get(&self.login_name) {
            Some((password, _)) if password == &self.login_password => {
                self.message = "登录成功".to_owned();
            }
            _ => {
                self.message = "错误：密码与账户不匹配".to_owned();
            }
        }
    }

    /// 处理注册按钮。 / Handles the registration button.
    fn register(&mut self) {
        if self.register_name.trim().is_empty()
            || self.register_password.is_empty()
            || self.register_email.trim().is_empty()
        {
            self.message = "错误：有未填写的参数".to_owned();
            return;
        }
        if self.accounts.contains_key(&self.register_name) {
            self.message = "错误：账户名被占用".to_owned();
            return;
        }
        self.accounts.insert(
            self.register_name.clone(),
            (
                self.register_password.clone(),
                self.register_email.clone(),
            ),
        );
        self.page = AccountPage::Login;
        self.message = "注册成功，请登录".to_owned();
    }

    /// 是否完成注册并登录。 / Whether registration and login are done.
    fn finished(&self) -> bool {
        self.accounts
            .get("DMI Test")
            .is_some_and(|(password, email)| password == "123456" && email == "dmi@test.com")
            && self.message == "登录成功"
    }

    /// 绘制消息与状态标签。 / Draws the message and status labels.
    fn show_message(&self, ui: &mut egui::Ui) {
        if !self.message.is_empty() {
            DMILabel::body(self.message.as_str())
                .dmi_name("q2.4-message")
                .show(ui);
        }
        let status = if self.finished() {
            "已完成"
        } else {
            ""
        };
        DMILabel::body(status).dmi_name("q2.4-status").show(ui);
    }
}

impl TestQuestion for AccountQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.4 账户登录"
    }

    /// 绘制当前页面。 / Draws the current page.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("账户登录");
                    match self.page {
                        AccountPage::Login => {
                            ui.horizontal(|ui| {
                                ui.label("账户名");
                                let _ = DMITextInput::new(&mut self.login_name)
                                    .dmi_name("q2.4-login_name")
                                    .show(ui);
                            });
                            ui.horizontal(|ui| {
                                ui.label("密码　");
                                let _ = DMITextInput::new(&mut self.login_password)
                                    .password(true)
                                    .dmi_name("q2.4-login_password")
                                    .show(ui);
                            });
                            ui.horizontal(|ui| {
                                let login = DMIButton::primary("登录")
                                    .dmi_name("q2.4-login_button")
                                    .show(ui);
                                if login.clicked {
                                    self.login();
                                }
                                let register = DMIButton::new("注册")
                                    .dmi_name("q2.4-register_link")
                                    .show(ui);
                                if register.clicked {
                                    self.page = AccountPage::Register;
                                    self.message.clear();
                                }
                            });
                        }
                        AccountPage::Register => {
                            ui.horizontal(|ui| {
                                ui.label("账户名");
                                let _ = DMITextInput::new(&mut self.register_name)
                                    .dmi_name("q2.4-register_name")
                                    .show(ui);
                            });
                            ui.horizontal(|ui| {
                                ui.label("密码　");
                                let _ = DMITextInput::new(&mut self.register_password)
                                    .password(true)
                                    .dmi_name("q2.4-register_password")
                                    .show(ui);
                            });
                            ui.horizontal(|ui| {
                                ui.label("邮箱　");
                                let _ = DMITextInput::new(&mut self.register_email)
                                    .dmi_name("q2.4-register_email")
                                    .show(ui);
                            });
                            ui.horizontal(|ui| {
                                let register = DMIButton::primary("注册")
                                    .dmi_name("q2.4-register_button")
                                    .show(ui);
                                if register.clicked {
                                    self.register();
                                }
                                let back = DMIButton::new("返回")
                                    .dmi_name("q2.4-back_button")
                                    .show(ui);
                                if back.clicked {
                                    self.page = AccountPage::Login;
                                    self.message.clear();
                                }
                            });
                        }
                    }
                    self.show_message(ui);
                });
            });
    }
}
