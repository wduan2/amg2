use std::collections::{HashMap};
use std::io::{Error, ErrorKind};
use std::iter::Peekable;
use std::vec::IntoIter;
use regex::Regex;
use crate::invalid_input;

const ARG_PREFIX_REGEX: &str = r"^(--|-)";
pub const WEBSITE_ARG: &str = "--web";
pub const WEBSITE_SHORT_ARG: &str = "-w";
pub const USERNAME_ARG: &str = "--usr";
pub const USERNAME_SHORT_ARG: &str = "-u";
pub const OLD_USERNAME_ARG: &str = "--old-usr";
pub const OLD_USERNAME_SHORT_ARG: &str = "-o";
pub const PASSWORD_ARG: &str = "--pwd";
pub const PASSWORD_SHORT_ARG: &str = "-p";

pub struct CommandArgOption {
    name: String,
    short_name: String,
    required: bool,
    has_value: bool
}

impl CommandArgOption {
    pub fn new(name: &str, short_name: &str, required: bool, has_value: bool) -> CommandArgOption {
        CommandArgOption {
            name: String::from(name),
            short_name: String::from(short_name),
            required,
            has_value
        }
    }
}

pub struct CommandArgs {
    arg_map: HashMap<String, Option<String>>
}

impl CommandArgs {
    pub fn build(
        raw_args: Peekable<IntoIter<String>>,
        arg_option_map: HashMap<String, CommandArgOption>
    ) -> Result<CommandArgs, Error> {

        let arg_map = get_arg_map(raw_args);
        let arg_map = normalize_arg_names(arg_map, &arg_option_map)?;

        validate(&arg_map, &arg_option_map)?;

        Ok(CommandArgs { arg_map })
    }

    /// Returns the value of an argument, or `None` if the argument is absent or has no value.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.arg_map.get(name).and_then(|value| value.as_deref())
    }

    /// Returns whether an argument was given, with or without a value (e.g. a flag like `--yes`).
    pub fn has(&self, name: &str) -> bool {
        self.arg_map.contains_key(name)
    }

    /// Like `get`, but a missing value is an error.
    pub fn require(&self, name: &str) -> Result<&str, Error> {
        self.get(name)
            .ok_or_else(|| invalid_input!(format!("Missing value for argument {name}")))
    }
}

fn get_arg_map(mut raw_args: Peekable<IntoIter<String>>) -> HashMap<String, Option<String>> {
    let arg_regex = Regex::new(ARG_PREFIX_REGEX).unwrap();
    let mut arg_map = HashMap::new();
    while let Some(arg) = raw_args.next() {
        if let Some(next_arg) = raw_args.peek() {
            if arg_regex.is_match(next_arg) {
                arg_map.insert(arg, None);
            } else {
                arg_map.insert(arg, Some(raw_args.next().unwrap()));
            }
        } else {
            arg_map.insert(arg, None);
        }
    }
    arg_map
}

/// Replaces every short arg name (e.g. `-w`) with its long name (e.g. `--web`),
/// so the rest of the code only ever deals with long names.
fn normalize_arg_names(
    arg_map: HashMap<String, Option<String>>,
    arg_option_map: &HashMap<String, CommandArgOption>
) -> Result<HashMap<String, Option<String>>, Error> {
    let mut normalized = HashMap::new();
    for (arg, value) in arg_map {
        let long_name = arg_option_map
            .values()
            .find(|option| option.short_name == arg)
            .map(|option| option.name.clone())
            .unwrap_or(arg);
        if normalized.contains_key(&long_name) {
            return Err(invalid_input!(format!("Argument {long_name} is given more than once")));
        }
        normalized.insert(long_name, value);
    }
    Ok(normalized)
}

fn validate(
    arg_map: &HashMap<String, Option<String>>,
    arg_option_map: &HashMap<String, CommandArgOption>
) -> Result<(), Error> {
    let mut errors = Vec::new();
    for arg_type in arg_option_map.values() {
        if let Some(arg_value) = arg_map.get(&arg_type.name) {
            if arg_value.is_none() && arg_type.has_value {
                errors.push(format!("Missing value for argument {arg_name}", arg_name = arg_type.name));
            }
        } else if arg_type.required {
            errors.push(format!("Missing required argument: {arg_name}", arg_name = arg_type.name));
        }
    }

    for arg in arg_map.keys() {
        if !arg_option_map.contains_key(arg) {
            errors.push(format!("Unknown argument: {arg}"))
        }
    }

    if !errors.is_empty() {
        return Err(invalid_input!(errors.join("\n")));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{arg_option_map, vec_of_strings};

    const FLAG_ARG: &str = "--yes";
    const FLAG_SHORT_ARG: &str = "-y";

    /// Only `--web` is required, so tests can leave the other arguments out.
    fn build_args(raw_args: Vec<String>) -> CommandArgs {
        let arg_option_map = arg_option_map!(
            WEBSITE_ARG, WEBSITE_SHORT_ARG, true, true,
            USERNAME_ARG, USERNAME_SHORT_ARG, false, true,
            FLAG_ARG, FLAG_SHORT_ARG, false, false
        );
        CommandArgs::build(raw_args.into_iter().peekable(), arg_option_map).unwrap()
    }

    #[test]
    fn test_get_returns_value() {
        let args = build_args(vec_of_strings!("--web", "abc"));
        assert_eq!(Some("abc"), args.get(WEBSITE_ARG));
    }

    #[test]
    fn test_get_finds_short_arg_by_long_name() {
        let args = build_args(vec_of_strings!("-w", "abc"));
        assert_eq!(Some("abc"), args.get(WEBSITE_ARG));
    }

    #[test]
    fn test_get_absent_arg() {
        let args = build_args(vec_of_strings!("--web", "abc"));
        assert_eq!(None, args.get(USERNAME_ARG));
    }

    #[test]
    fn test_flag_is_present_but_has_no_value() {
        let args = build_args(vec_of_strings!("--web", "abc", "--yes"));
        assert!(args.has(FLAG_ARG));
        assert_eq!(None, args.get(FLAG_ARG));
    }

    #[test]
    fn test_has_absent_arg() {
        let args = build_args(vec_of_strings!("--web", "abc"));
        assert!(!args.has(FLAG_ARG));
    }

    #[test]
    fn test_require_returns_value() {
        let args = build_args(vec_of_strings!("--web", "abc"));
        assert_eq!("abc", args.require(WEBSITE_ARG).unwrap());
    }

    #[test]
    fn test_require_absent_arg() {
        let args = build_args(vec_of_strings!("--web", "abc"));
        let error = args.require(USERNAME_ARG).unwrap_err();
        assert_eq!(ErrorKind::InvalidInput, error.kind());
        assert!(error.to_string().contains(USERNAME_ARG));
    }
}
