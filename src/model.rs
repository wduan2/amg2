use std::fmt;
use std::fmt::Formatter;

#[derive(Debug, Clone, PartialEq)]
pub struct Credential {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub password: String,
    pub created_at: String,
    pub updated_at: String
}

impl fmt::Display for Credential {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "id: {}\nwebsite: {}\nusername: {}\npassword: {}\ncreated_at: {}\nupdated_at: {}",
               self.id, self.website, self.username, self.password, self.created_at, self.updated_at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_credential_fmt() {
        let cred = Credential {
            id: 1,
            website: String::from("github.com"),
            username: String::from("test"),
            password: String::from("123"),
            created_at: String::from("2026-12-23T20:33:00Z"),
            updated_at: String::from("2026-12-23T20:33:00Z")
        };

        assert_eq!(
            "id: 1\nwebsite: github.com\nusername: test\npassword: 123\ncreated_at: 2026-12-23T20:33:00Z\nupdated_at: 2026-12-23T20:33:00Z",
            cred.to_string()
        );
    }
}
