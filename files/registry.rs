//! Windows registry read helpers for Modartt Pianoteq 8 Pro.

pub const APP_KEY: &str = "Software\\Modartt\\Modartt Pianoteq 8 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Modartt Pianoteq 8 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Modartt Pianoteq 8 Pro") },
        RegValue { name: "Version",     value: String::from("v1.1.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Modartt Pianoteq 8 Pro") },
        RegValue { name: "Publisher",       value: String::from("Modartt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Modartt Pianoteq 8 Pro\\uninstall.exe\"") },
    ]
}
