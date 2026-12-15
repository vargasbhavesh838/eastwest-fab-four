//! Windows registry read helpers for Eastwest Fab Four.

pub const APP_KEY: &str = "Software\\Eastwest\\Eastwest Fab Four";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eastwest Fab Four";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eastwest Fab Four") },
        RegValue { name: "Version",     value: String::from("v4.4.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eastwest Fab Four") },
        RegValue { name: "Publisher",       value: String::from("Eastwest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eastwest Fab Four\\uninstall.exe\"") },
    ]
}
