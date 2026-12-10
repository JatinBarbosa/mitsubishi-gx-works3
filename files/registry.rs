//! Windows registry read helpers for Mitsubishi Gx Works3.

pub const APP_KEY: &str = "Software\\Mitsubishi\\Mitsubishi Gx Works3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mitsubishi Gx Works3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mitsubishi Gx Works3") },
        RegValue { name: "Version",     value: String::from("v4.4.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mitsubishi Gx Works3") },
        RegValue { name: "Publisher",       value: String::from("Mitsubishi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mitsubishi Gx Works3\\uninstall.exe\"") },
    ]
}
