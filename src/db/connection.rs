use rusqlite::Connection;
use std::{env, error::Error, fs, io, path::PathBuf};

pub fn open() -> Result<Connection, Box<dyn Error>> {
    let app_data = env::var_os("APPDATA").ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "APPDATA is not set")
    })?;

    let db_dir = PathBuf::from(app_data).join("Daylog");
    fs::create_dir_all(&db_dir)?;

    let conn = Connection::open(db_dir.join("daylog.sqlite3"))?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS habits (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT,
            created_at TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS habit_logs (
            id INTEGER PRIMARY KEY,
            habit_id INTEGER NOT NULL REFERENCES habits(id),
            date TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            UNIQUE(habit_id, date)
        );

        CREATE TABLE IF NOT EXISTS daily_notes (
            id INTEGER PRIMARY KEY,
            date TEXT NOT NULL UNIQUE,
            content TEXT NOT NULL DEFAULT ''
        );
        ",
    )?;

    Ok(conn)
}