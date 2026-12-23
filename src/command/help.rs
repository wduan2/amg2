struct CommandInfo {
    name: &'static str,
    description: &'static str,
    usage: &'static str
}

/// Every command `execute_with_args` accepts. Add an entry here when adding a command there.
const COMMANDS: &[CommandInfo] = &[
    CommandInfo {
        name: "add",
        description: "Save a new username and password for a website",
        usage: "amg2 add --web <website> --usr <username> --pwd <password>"
    },
    CommandInfo {
        name: "help",
        description: "Show this help",
        usage: "amg2 help"
    }
];

pub fn help_text() -> String {
    let mut text = String::from("Usage: amg2 <command> [arguments]\n\nCommands:");
    for command in COMMANDS {
        // `:<8` pads the name to 8 characters, so the descriptions line up
        text.push_str(&format!("\n  {:<8}{}", command.name, command.description));
        text.push_str(&format!("\n  {:<8}{}\n", "", command.usage));
    }
    text.push_str("\nShort forms: -w = --web, -u = --usr, -p = --pwd");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_help_text_lists_every_command() {
        let text = help_text();
        for command in COMMANDS {
            assert!(text.contains(command.name));
            assert!(text.contains(command.description));
            assert!(text.contains(command.usage));
        }
    }
}
