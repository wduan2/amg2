#[cfg(test)]
mod main_test {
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
}
