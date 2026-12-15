//! Windows registry read helpers for Steinberg Wavelab Elements 12.

pub const APP_KEY: &str = "Software\\Steinberg\\Steinberg Wavelab Elements 12";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steinberg Wavelab Elements 12";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steinberg Wavelab Elements 12") },
        RegValue { name: "Version",     value: String::from("v3.1.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steinberg Wavelab Elements 12") },
        RegValue { name: "Publisher",       value: String::from("Steinberg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steinberg Wavelab Elements 12\\uninstall.exe\"") },
    ]
}
