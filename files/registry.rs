//! Windows registry read helpers for Aida64 Engineer 7.

pub const APP_KEY: &str = "Software\\Aida64\\Aida64 Engineer 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aida64 Engineer 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aida64 Engineer 7") },
        RegValue { name: "Version",     value: String::from("v1.2.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aida64 Engineer 7") },
        RegValue { name: "Publisher",       value: String::from("Aida64") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aida64 Engineer 7\\uninstall.exe\"") },
    ]
}
