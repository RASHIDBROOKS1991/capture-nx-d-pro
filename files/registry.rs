//! Windows registry read helpers for Capture Nx D Pro.

pub const APP_KEY: &str = "Software\\Capture\\Capture Nx D Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Capture Nx D Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Capture Nx D Pro") },
        RegValue { name: "Version",     value: String::from("v1.6.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Capture Nx D Pro") },
        RegValue { name: "Publisher",       value: String::from("Capture") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Capture Nx D Pro\\uninstall.exe\"") },
    ]
}
