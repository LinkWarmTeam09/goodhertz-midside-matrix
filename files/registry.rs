//! Windows registry read helpers for Goodhertz Midside Matrix.

pub const APP_KEY: &str = "Software\\Goodhertz\\Goodhertz Midside Matrix";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodhertz Midside Matrix";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodhertz Midside Matrix") },
        RegValue { name: "Version",     value: String::from("v3.8.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodhertz Midside Matrix") },
        RegValue { name: "Publisher",       value: String::from("Goodhertz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodhertz Midside Matrix\\uninstall.exe\"") },
    ]
}
