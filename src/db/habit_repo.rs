use rusqlite::{params, Connection, Result};
use std::collections::HashMap;

use crate::models::habit::Habit;

// Future List Active if needed so much like shit
// pub fn list_active(conn: &Connection) -> Result<Vec<Habit>> {
//     let mut stmt = conn.prepare(
//         "SELECT id, name, description
//          FROM habits
//          WHERE is_active = 1
//          ORDER BY id",
//     )?;

//     let habits = stmt.query_map([], |row| {
//         Ok(Habit {
//             id: row.get(0)?,
//             name: row.get(1)?,
//             description: row.get(2)?,
//             is_active: true,
//         })
//     })?;

//     habits.collect()
// }

pub fn log_status_for_date(conn: &Connection, date: &str) -> Result<HashMap<i64, bool>> {
    let mut stmt = conn.prepare(
        "SELECT habit_id, completed
         FROM habit_logs
         WHERE date = ?1",
    )?;

    let rows = stmt.query_map([date], |row| {
        Ok((row.get(0)?, row.get::<_, i64>(1)? != 0))
    })?;

    rows.collect()
}

pub fn create(
        conn: &Connection,
        name: &str,
        description: Option<&str>,
) -> Result<i64> {
        conn.execute(
        "INSERT INTO habits (name, description, created_at)
                VALUES (?1, ?2, datetime('now'))",
        params![name.trim(), description],
        )?;

        Ok(conn.last_insert_rowid())
}

pub fn list_all(conn: &Connection) -> Result<Vec<Habit>> {
        let mut stmt = conn.prepare(
        "SELECT id, name, description, is_active
                FROM habits
                ORDER BY id",
        )?;

    let habits = stmt.query_map([], |row| {
        Ok(Habit {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                is_active: row.get::<_, i64>(3)? != 0,
        })
    })?;

    habits.collect()
}

pub fn update_description(
        conn: &Connection,
        id: i64,
        description: Option<&str>,
) -> Result<()> {
        let changed = conn.execute(
        "UPDATE habits SET description = ?1 WHERE id = ?2",
        params![description, id],
        )?;

        if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
        }

        Ok(())
}

pub fn set_active(conn: &Connection, id: i64, active: bool) -> Result<()> {
        let changed = conn.execute(
                "UPDATE habits SET is_active = ?1 WHERE id = ?2",
                params![i64::from(active), id],
        )?;

        if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
        }

        Ok(())
}

// Old Function read
// pub fn completed_ids_for_date(
//         conn: &Connection,
//         date: &str,
// ) -> Result<HashSet<i64>> {
//         let mut stmt = conn.prepare(
//           "SELECT habit_id
//                 FROM habit_logs
//                 WHERE date = ?1 AND completed = 1",
//         )?;

//         let ids = stmt.query_map([date], |row| row.get(0))?;
//         ids.collect()
// }

pub fn set_completed(
        conn: &Connection,
        habit_id: i64,
        date: &str,
        completed: bool,
) -> Result<()> {
    conn.execute(
        "INSERT INTO habit_logs (habit_id, date, completed)
                VALUES (?1, ?2, ?3)
                ON CONFLICT(habit_id, date)
                DO UPDATE SET completed = excluded.completed",
        params![habit_id, date, i64::from(completed)],
        )?;

        Ok(())
}