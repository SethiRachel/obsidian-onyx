//! Windows registry read helpers for Obsidian Onyx.

pub const APP_KEY: &str = "Software\\Obsidian\\Obsidian Onyx";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Obsidian Onyx";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Obsidian Onyx") },
        RegValue { name: "Version",     value: String::from("v1.3.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Obsidian Onyx") },
        RegValue { name: "Publisher",       value: String::from("Obsidian") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Obsidian Onyx\\uninstall.exe\"") },
    ]
}
