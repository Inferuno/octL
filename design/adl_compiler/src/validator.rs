//! Validates the types of settings and boxes

use crate::parser::{Setting, Value};

/// The options of settings and the exact type they want\
#[derive(Debug, PartialEq)]
pub enum SettingOption {
    /// A background color wants a hex, in u32
    BackgroundColor(u32),
}

/// The possible errors that there can be while validating
#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    /// An incorrect type, like a number in a text field
    TypeError(&'static str, Value),
    /// When a color is wrong, like `#ff` or `#GGGGGG`
    BadColor(String),
    /// When the setting that was provided is unknown
    UnknownSetting(String),
}

/// A problem that can happen while validating
#[derive(Debug, PartialEq)]
pub struct Problem {
    /// The problem's error
    pub error: ErrorKind,
    /// The start character of the problem
    pub start: usize,
}

/// Validates the types of the settings
pub fn validate_settings(settings: Vec<Setting>) -> Result<Vec<SettingOption>, Vec<Problem>> {
    let mut problems = Vec::new();
    let mut good_settings = Vec::new();

    for setting in settings {
        match validate_setting(setting) {
            Ok(option) => good_settings.push(option),
            Err(problem) => problems.push(problem),
        };
    }

    if problems.is_empty() {
        Ok(good_settings)
    } else {
        Err(problems)
    }
}

/// The list of options that a setting can be
pub const SETTING_OPTIONS: &[&str] = &["background_color"];

fn validate_setting(setting: Setting) -> Result<SettingOption, Problem> {
    // update SETTING_OPTIONS when adding to this match
    match setting.name.as_str() {
        "background_color" => {
            if let Value::Color(hex) = setting.value {
                if hex.len() != 6 {
                    return Err(Problem {
                        error: ErrorKind::BadColor(hex),
                        start: setting.value_start,
                    });
                }
                let Ok(color) = u32::from_str_radix(&hex, 16) else {
                    return Err(Problem {
                        error: ErrorKind::BadColor(hex),
                        start: setting.value_start,
                    });
                };

                Ok(SettingOption::BackgroundColor(color))
            } else {
                Err(Problem {
                    error: ErrorKind::TypeError("a color", setting.value),
                    start: setting.value_start,
                })
            }
        }

        _ => {
            return Err(Problem {
                error: ErrorKind::UnknownSetting(setting.name),
                start: setting.name_start,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_correctly() {
        let settings = vec![
            Setting {
                name: "background_color".to_string(),
                name_start: 0,
                value: Value::Color("FF0000".to_string()),
                value_start: 2,
            },
            Setting {
                name: "background_color".to_string(),
                name_start: 10,
                value: Value::Number(5.0),
                value_start: 20,
            },
            Setting {
                name: "background_color".to_string(),
                name_start: 30,
                value: Value::Color("FF".to_string()),
                value_start: 40,
            },
            Setting {
                name: "unknown".to_string(),
                name_start: 10,
                value: Value::Number(5.0),
                value_start: 20,
            },
        ];

        assert_eq!(validate_settings(settings).unwrap_err().len(), 3);
    }
}
