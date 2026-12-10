//! Windows registry read helpers for Kakoune.

pub const APP_KEY: &str = "Software\\Kakoune\\Kakoune";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kakoune";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kakoune") },
        RegValue { name: "Version",     value: String::from("v1.8.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kakoune") },
        RegValue { name: "Publisher",       value: String::from("Kakoune") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kakoune\\uninstall.exe\"") },
    ]
}
