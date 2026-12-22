//! Windows registry read helpers for Guidance Ai.

pub const APP_KEY: &str = "Software\\Guidance\\Guidance Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Guidance Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Guidance Ai") },
        RegValue { name: "Version",     value: String::from("v1.3.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Guidance Ai") },
        RegValue { name: "Publisher",       value: String::from("Guidance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Guidance Ai\\uninstall.exe\"") },
    ]
}
