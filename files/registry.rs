//! Windows registry read helpers for Openllmetry.

pub const APP_KEY: &str = "Software\\Openllmetry\\Openllmetry";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openllmetry";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openllmetry") },
        RegValue { name: "Version",     value: String::from("v3.3.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openllmetry") },
        RegValue { name: "Publisher",       value: String::from("Openllmetry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openllmetry\\uninstall.exe\"") },
    ]
}
