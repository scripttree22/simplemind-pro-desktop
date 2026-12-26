//! Windows registry read helpers for Simplemind Pro Desktop.

pub const APP_KEY: &str = "Software\\Simplemind\\Simplemind Pro Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Simplemind Pro Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Simplemind Pro Desktop") },
        RegValue { name: "Version",     value: String::from("v4.6.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Simplemind Pro Desktop") },
        RegValue { name: "Publisher",       value: String::from("Simplemind") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Simplemind Pro Desktop\\uninstall.exe\"") },
    ]
}
