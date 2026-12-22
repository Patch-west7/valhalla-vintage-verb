//! Windows registry read helpers for Valhalla Vintage Verb.

pub const APP_KEY: &str = "Software\\Valhalla\\Valhalla Vintage Verb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Valhalla Vintage Verb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Valhalla Vintage Verb") },
        RegValue { name: "Version",     value: String::from("v3.4.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Valhalla Vintage Verb") },
        RegValue { name: "Publisher",       value: String::from("Valhalla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Valhalla Vintage Verb\\uninstall.exe\"") },
    ]
}
