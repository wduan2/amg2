use crate::error::AppError;
use crate::model::Credential;
use rusqlite::{params, Connection};
use std::{env, fs};
use std::path::{Path, PathBuf};

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn init(conn: Connection) -> Result<Store, AppError> {
        // Create tables if not exist
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS credentials (
                id         INTEGER PRIMARY KEY,
                website    TEXT NOT NULL,
                username   TEXT NOT NULL,
                password   TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                UNIQUE(website, username)
            )",
        )?;

        Ok(Store { conn })
    }

    /// SQLite fills in the id and both timestamps, so those fields of `credential` are ignored.
    pub fn add(&self, credential: Credential) -> Result<i64, AppError> {
        self.conn.execute(
            "INSERT INTO credentials (website, username, password) VALUES (?1, ?2, ?3)",
            params![credential.website, credential.username, credential.password],
        )?;
        Ok(self.conn.last_insert_rowid())
    }
}

pub fn open(path: &Path) -> Result<Store, AppError> {
    Store::init(Connection::open(path)?)
}

/// Returns `~/.acct/am2.db`, and creates the `.acct` folder if needed.
/// The legacy Ruby amg keeps its own database, `am.db`, in the same folder.
pub fn db_path() -> Result<PathBuf, AppError> {
    let home = env::home_dir()
        .ok_or_else(|| AppError::NotFound(String::from("Cannot find the home directory")))?;
    let dir = home.join(".acct");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("am2.db"))
}

// For testing only
#[cfg(test)]
fn open_in_memory() -> Result<Store, AppError> {
    Store::init(Connection::open_in_memory()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_cred() -> Credential {
        Credential {
            id: 0,
            website: String::from("test.com"),
            username: String::from("user"),
            password: String::from("123"),
            created_at: String::from("2026-12-28T00:00:00Z"),
            updated_at: String::from("2026-12-28T00:00:00Z"),
        }
    }

    fn count_rows(store: &Store) -> i64 {
        store
            .conn
            .query_row("SELECT COUNT(*) FROM credentials", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn test_add_happy_case() {
        let store = open_in_memory().unwrap();
        store.add(build_cred()).unwrap();
        assert_eq!(1, count_rows(&store));
    }

    #[test]
    fn test_add_duplicate() {
        let store = open_in_memory().unwrap();
        store.add(build_cred()).unwrap();

        let error = store.add(build_cred()).unwrap_err();
        assert!(error.to_string().contains("UNIQUE constraint failed"));
        assert_eq!(1, count_rows(&store));
    }

    #[test]
    fn test_init_twice_keeps_data() {
        let store = open_in_memory().unwrap();
        store.add(build_cred()).unwrap();

        let store = Store::init(store.conn).unwrap();
        assert_eq!(1, count_rows(&store));
    }
}
