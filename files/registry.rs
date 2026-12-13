//! Windows registry read helpers for X Ways Forensics.

pub const APP_KEY: &str = "Software\\X\\X Ways Forensics";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\X Ways Forensics";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\X Ways Forensics") },
        RegValue { name: "Version",     value: String::from("v2.8.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("X Ways Forensics") },
        RegValue { name: "Publisher",       value: String::from("X") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\X Ways Forensics\\uninstall.exe\"") },
    ]
}
