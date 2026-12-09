//! Windows registry read helpers for Statgraphics.

pub const APP_KEY: &str = "Software\\Statgraphics\\Statgraphics";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Statgraphics";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Statgraphics") },
        RegValue { name: "Version",     value: String::from("v2.0.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Statgraphics") },
        RegValue { name: "Publisher",       value: String::from("Statgraphics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Statgraphics\\uninstall.exe\"") },
    ]
}
