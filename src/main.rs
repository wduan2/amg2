use std::{env, process};
use crate::command::handlers::add;
use crate::command::help::help_text;
use crate::error::AppError;

mod macros;
mod command;
mod error;
mod model;
mod storage;

fn main() {
    let r = execute_with_args(env::args().collect());
    match r {
        Ok(_) => process::exit(0),
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1)
        }
    }
}

fn execute_with_args(input: Vec<String>) -> Result<String, AppError> {
    let mut raw_args = input.into_iter().peekable();
    // drop the first argument as it will always be the name of the program
    raw_args.next();
    match raw_args.next() {
        Some(command) => {
            match command.as_str() {
                "add" => add(raw_args)?,
                "help" | "--help" | "-h" => println!("{}", help_text()),
                _ => return Err(AppError::InvalidInput(format!("Unknown command: {command}\n\n{}", help_text())))
            }
            Ok(format!("Command: '{command}' executed"))
        },
        _ => Err(AppError::InvalidInput(format!("No command specified\n\n{}", help_text())))
    }
}

#[cfg(test)]
mod tests {
    use crate::command::help::help_text;
    use crate::{execute_with_args, vec_of_strings};

    #[test]
    fn test_execute_with_no_command() {
        let r = execute_with_args(vec_of_strings!("target/amg2"));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("No command specified"));
    }

    #[test]
    fn test_execute_with_unknown_command() {
        let r = execute_with_args(vec_of_strings!("target/amg2", "unknown"));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("Unknown command"));
    }

    #[test]
    fn test_add_happy_case() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "--web",
            "abc",
            "--usr",
            "test@gmail.com",
            "--pwd",
            "123"
        ));
        assert_eq!(false, r.is_err());
    }

    #[test]
    fn test_add_missing_required_arg() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "--pwd",
            "123"
        ));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("Missing required argument"));
    }

    #[test]
    fn test_add_missing_arg_value() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "--web",
            "--usr",
            "--pwd",
            "123"
        ));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("Missing value for argument"));
    }

    #[test]
    fn test_add_with_unknown_arg() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "--wrong-arg",
            "abc",
            "--usr",
            "test@gmail.com",
            "--pwd",
            "123"
        ));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("Unknown argument"));
    }

    #[test]
    fn test_add_with_short_args() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "-w",
            "abc",
            "-u",
            "test@gmail.com",
            "-p",
            "123"
        ));
        assert_eq!(false, r.is_err());
    }

    #[test]
    fn test_add_with_mixed_short_and_long_args() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "-w",
            "abc",
            "--usr",
            "test@gmail.com",
            "-p",
            "123"
        ));
        assert_eq!(false, r.is_err());
    }

    #[test]
    fn test_add_with_short_and_long_of_same_arg() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2",
            "add",
            "-w",
            "abc",
            "--web",
            "def",
            "-u",
            "test@gmail.com",
            "-p",
            "123"
        ));
        assert_eq!(true, r.is_err());
        assert!(r.err().unwrap().to_string().contains("given more than once"));
    }

    #[test]
    fn test_help() {
        for command in ["help", "--help", "-h"] {
            assert!(execute_with_args(vec_of_strings!("target/amg2", command)).is_ok());
        }
    }

    #[test]
    fn test_unknown_command_shows_help() {
        let r = execute_with_args(vec_of_strings!("target/amg2", "unknown"));
        assert!(r.err().unwrap().to_string().contains(&help_text()));
    }

    #[test]
    fn test_add_rejects_equals_syntax() {
        let r = execute_with_args(vec_of_strings!(
            "target/amg2", "add", "--web=abc", "--usr", "test@gmail.com", "--pwd", "123"
        ));
        assert!(r.err().unwrap().to_string().contains("Unknown argument: --web=abc"));
    }
}
