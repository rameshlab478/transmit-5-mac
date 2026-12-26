//! Windows registry read helpers for Transmit 5 Mac.

pub const APP_KEY: &str = "Software\\Transmit\\Transmit 5 Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Transmit 5 Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Transmit 5 Mac") },
        RegValue { name: "Version",     value: String::from("v4.5.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Transmit 5 Mac") },
        RegValue { name: "Publisher",       value: String::from("Transmit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Transmit 5 Mac\\uninstall.exe\"") },
    ]
}
