//! Windows registry read helpers for Soundtoys Phasemistress.

pub const APP_KEY: &str = "Software\\Soundtoys\\Soundtoys Phasemistress";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Soundtoys Phasemistress";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Soundtoys Phasemistress") },
        RegValue { name: "Version",     value: String::from("v2.6.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Soundtoys Phasemistress") },
        RegValue { name: "Publisher",       value: String::from("Soundtoys") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Soundtoys Phasemistress\\uninstall.exe\"") },
    ]
}
