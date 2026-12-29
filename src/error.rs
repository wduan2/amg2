use std::{fmt, io};

/// Every way a command can fail.
#[derive(Debug)]
pub enum AppError {
    InvalidInput(String),
    NotFound(String),
    AlreadyExists(String),
    Db(rusqlite::Error),
    Io(io::Error)
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::InvalidInput(message) => write!(f, "Invalid input: {message}"),
            AppError::NotFound(message) => write!(f, "Record not found: {message}"),
            AppError::AlreadyExists(message) => write!(f, "Record already exists: {message}"),
            AppError::Db(e) => write!(f, "Unexpected DB error: {e}"),
            AppError::Io(e) => write!(f, "Unexpected IO error: {e}")
        }
    }
}

impl std::error::Error for AppError {}

// `?` calls this to turn an `io::Error` into an `AppError`
impl From<io::Error> for AppError {
    fn from(error: io::Error) -> AppError {
        AppError::Io(error)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> AppError {
        AppError::Db(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display_shows_the_message() {
        for error in [
            AppError::InvalidInput(String::from("oops")),
            AppError::NotFound(String::from("oops")),
            AppError::AlreadyExists(String::from("oops"))
        ] {
            assert!(error.to_string().contains("oops"));
        }
    }

    #[test]
    fn test_display_includes_the_wrapped_error() {
        let error = AppError::Io(io::Error::other("disk full"));
        assert!(error.to_string().contains("disk full"));

        let inner = rusqlite::Error::QueryReturnedNoRows;
        let message = inner.to_string();
        assert!(AppError::Db(inner).to_string().contains(&message));
    }

    #[test]
    fn test_from_db_error() {
        let error = AppError::from(rusqlite::Error::QueryReturnedNoRows);
        assert!(matches!(error, AppError::Db(_)));
    }
}
