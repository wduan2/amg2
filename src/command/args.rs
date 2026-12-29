use std::collections::{HashMap};
use std::iter::Peekable;
use std::vec::IntoIter;
use crate::error::AppError;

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
    ) -> Result<CommandArgs, AppError> {

        let arg_map = parse_args(raw_args, &arg_option_map)?;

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
    pub fn require(&self, name: &str) -> Result<&str, AppError> {
        self.get(name)
            .ok_or_else(|| AppError::InvalidInput(format!("Missing value for argument {name}")))
    }
}

/// Pairs every arg with its value. Short names (e.g. `-w`) are stored under their long name
/// (e.g. `--web`), so the rest of the code only ever deals with long names.
fn parse_args(
    mut raw_args: Peekable<IntoIter<String>>,
    arg_option_map: &HashMap<String, CommandArgOption>
) -> Result<HashMap<String, Option<String>>, AppError> {
    let mut arg_map = HashMap::new();
    while let Some(arg) = raw_args.next() {
        let option = find_option(&arg, arg_option_map);
        let value = raw_args.next_if(|next_arg| match option {
            // only a known arg name ends the value, so a password can start with `-`
            Some(option) => option.has_value && find_option(next_arg, arg_option_map).is_none(),
            None => !next_arg.starts_with('-')
        });

        let name = option.map(|option| option.name.clone()).unwrap_or(arg);
        if arg_map.contains_key(&name) {
            return Err(AppError::InvalidInput(format!("Argument {name} is given more than once")));
        }
        arg_map.insert(name, value);
    }
    Ok(arg_map)
}

/// Finds an option by its long or short name.
fn find_option<'a>(
    arg: &str,
    arg_option_map: &'a HashMap<String, CommandArgOption>
) -> Option<&'a CommandArgOption> {
    arg_option_map
        .values()
        .find(|option| option.name == arg || option.short_name == arg)
}

fn validate(
    arg_map: &HashMap<String, Option<String>>,
    arg_option_map: &HashMap<String, CommandArgOption>
) -> Result<(), AppError> {
    let mut errors = Vec::new();
    for arg_type in arg_option_map.values() {
        if let Some(arg_value) = arg_map.get(&arg_type.name) {
            if arg_value.is_none() && arg_type.has_value {
                errors.push(format!("Missing value for argument {arg_name}", arg_name = arg_type.name));
            } else if arg_value.as_deref() == Some("") {
                errors.push(format!("Empty value for argument {arg_name}", arg_name = arg_type.name));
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
        return Err(AppError::InvalidInput(errors.join("\n")));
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
        try_build_args(raw_args).unwrap()
    }

    fn try_build_args(raw_args: Vec<String>) -> Result<CommandArgs, AppError> {
        let arg_option_map = arg_option_map!(
            WEBSITE_ARG, WEBSITE_SHORT_ARG, true, true,
            USERNAME_ARG, USERNAME_SHORT_ARG, false, true,
            FLAG_ARG, FLAG_SHORT_ARG, false, false
        );
        CommandArgs::build(raw_args.into_iter().peekable(), arg_option_map)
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
        assert!(matches!(error, AppError::InvalidInput(_)));
        assert!(error.to_string().contains(USERNAME_ARG));
    }

    #[test]
    fn test_same_arg_twice_is_an_error() {
        for second in ["--web", "-w"] {
            let error = try_build_args(vec_of_strings!("-w", "abc", second, "def")).err().unwrap();
            assert!(error.to_string().contains("--web is given more than once"));
        }
    }

    #[test]
    fn test_empty_value_is_an_error() {
        let error = try_build_args(vec_of_strings!("--web", "")).err().unwrap();
        assert!(error.to_string().contains("Empty value for argument --web"));
    }

    #[test]
    fn test_value_can_start_with_dash() {
        for value in ["-secret", "--secret", "-"] {
            let args = build_args(vec_of_strings!("--web", value, "--usr", "me"));
            assert_eq!(Some(value), args.get(WEBSITE_ARG));
            assert_eq!(Some("me"), args.get(USERNAME_ARG));
        }
    }

    #[test]
    fn test_known_arg_name_is_not_taken_as_value() {
        let error = try_build_args(vec_of_strings!("--web", "-u", "me")).err().unwrap();
        assert!(error.to_string().contains("Missing value for argument --web"));
    }

    #[test]
    fn test_flag_does_not_take_a_value() {
        let error = try_build_args(vec_of_strings!("--web", "abc", "--yes", "def")).err().unwrap();
        assert!(error.to_string().contains("Unknown argument: def"));
    }
}
