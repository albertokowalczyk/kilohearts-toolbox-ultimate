//! Windows registry read helpers for Kilohearts Toolbox Ultimate.

pub const APP_KEY: &str = "Software\\Kilohearts\\Kilohearts Toolbox Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kilohearts Toolbox Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kilohearts Toolbox Ultimate") },
        RegValue { name: "Version",     value: String::from("v2.8.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kilohearts Toolbox Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Kilohearts") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kilohearts Toolbox Ultimate\\uninstall.exe\"") },
    ]
}
