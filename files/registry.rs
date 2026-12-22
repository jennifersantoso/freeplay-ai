//! Windows registry read helpers for Freeplay Ai.

pub const APP_KEY: &str = "Software\\Freeplay\\Freeplay Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Freeplay Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Freeplay Ai") },
        RegValue { name: "Version",     value: String::from("v2.3.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Freeplay Ai") },
        RegValue { name: "Publisher",       value: String::from("Freeplay") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Freeplay Ai\\uninstall.exe\"") },
    ]
}
