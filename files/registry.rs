//! Windows registry read helpers for Prometheus Prompts.

pub const APP_KEY: &str = "Software\\Prometheus\\Prometheus Prompts";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prometheus Prompts";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prometheus Prompts") },
        RegValue { name: "Version",     value: String::from("v2.5.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prometheus Prompts") },
        RegValue { name: "Publisher",       value: String::from("Prometheus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prometheus Prompts\\uninstall.exe\"") },
    ]
}
