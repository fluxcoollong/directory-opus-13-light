//! Windows registry read helpers for Directory Opus 13 Light.

pub const APP_KEY: &str = "Software\\Directory\\Directory Opus 13 Light";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Directory Opus 13 Light";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Directory Opus 13 Light") },
        RegValue { name: "Version",     value: String::from("v2.6.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Directory Opus 13 Light") },
        RegValue { name: "Publisher",       value: String::from("Directory") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Directory Opus 13 Light\\uninstall.exe\"") },
    ]
}
