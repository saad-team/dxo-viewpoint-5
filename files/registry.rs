//! Windows registry read helpers for Dxo Viewpoint 5.

pub const APP_KEY: &str = "Software\\Dxo\\Dxo Viewpoint 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dxo Viewpoint 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dxo Viewpoint 5") },
        RegValue { name: "Version",     value: String::from("v3.1.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dxo Viewpoint 5") },
        RegValue { name: "Publisher",       value: String::from("Dxo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dxo Viewpoint 5\\uninstall.exe\"") },
    ]
}
