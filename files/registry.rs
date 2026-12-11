//! Windows registry read helpers for Tal Bassline 101.

pub const APP_KEY: &str = "Software\\Tal\\Tal Bassline 101";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tal Bassline 101";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tal Bassline 101") },
        RegValue { name: "Version",     value: String::from("v1.7.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tal Bassline 101") },
        RegValue { name: "Publisher",       value: String::from("Tal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tal Bassline 101\\uninstall.exe\"") },
    ]
}
