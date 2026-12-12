use std::path::Path;

use rusqlite::{Connection, Row, params};

use crate::command::Filter;
use crate::error::AppError;
use crate::task::Task;

/// Schema changes, applied in order. Each one runs exactly once per database.
///
/// Never edit or reorder an entry that has shipped: databases that already ran
/// it won't run it again. To change the schema, append a new entry, e.g.
/// `"ALTER TABLE tasks ADD COLUMN due_date TEXT;"`.
const MIGRATIONS: &[&str] = &["CREATE TABLE IF NOT EXISTS tasks (
        id    INTEGER PRIMARY KEY AUTOINCREMENT,
        title TEXT    NOT NULL,
        done  INTEGER NOT NULL DEFAULT 0
    );"];

pub struct Db {
  conn: Connection,
}

impl Db {
  pub fn open(path: &Path) -> Result<Self, AppError> {
    let mut conn = Connection::open(path)?;
    migrate(&mut conn)?;
    Ok(Db { conn })
  }

  pub fn add(&self, title: &str) -> Result<Task, AppError> {
    self
      .conn
      .execute("INSERT INTO tasks (title) VALUES (?1)", params![title])?;

    Ok(Task {
      id: self.conn.last_insert_rowid(),
      title: title.to_string(),
      done: false,
    })
  }

  pub fn list(&self, filter: Filter) -> Result<Vec<Task>, AppError> {
    let sql = match filter {
      Filter::All => "SELECT id, title, done FROM tasks ORDER BY id",
      Filter::Pending => "SELECT id, title, done FROM tasks WHERE done = 0 ORDER BY id",
      Filter::Done => "SELECT id, title, done FROM tasks WHERE done = 1 ORDER BY id",
    };

    let mut stmt = self.conn.prepare(sql)?;
    let tasks = stmt
      .query_map([], task_from_row)?
      .collect::<Result<Vec<_>, _>>()?;
    Ok(tasks)
  }

  pub fn set_done(&self, id: i64, done: bool) -> Result<(), AppError> {
    let changed = self.conn.execute(
      "UPDATE tasks SET done = ?1 WHERE id = ?2",
      params![done, id],
    )?;
    ensure_found(changed, id)
  }

  pub fn rename(&self, id: i64, title: &str) -> Result<(), AppError> {
    let changed = self.conn.execute(
      "UPDATE tasks SET title = ?1 WHERE id = ?2",
      params![title, id],
    )?;
    ensure_found(changed, id)
  }

  pub fn delete(&self, id: i64) -> Result<(), AppError> {
    let changed = self
      .conn
      .execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    ensure_found(changed, id)
  }

  /// Delete every completed task. Returns how many were removed.
  pub fn clear_done(&self) -> Result<usize, AppError> {
    Ok(self.conn.execute("DELETE FROM tasks WHERE done = 1", [])?)
  }
}

fn task_from_row(row: &Row) -> rusqlite::Result<Task> {
  Ok(Task {
    id: row.get(0)?,
    title: row.get(1)?,
    done: row.get(2)?,
  })
}

fn ensure_found(rows_changed: usize, id: i64) -> Result<(), AppError> {
  if rows_changed == 0 {
    Err(AppError::NotFound(id))
  } else {
    Ok(())
  }
}

fn migrate(conn: &mut Connection) -> Result<(), AppError> {
  let applied: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

  for (index, sql) in MIGRATIONS.iter().enumerate() {
    let version = index as i64 + 1;
    if version <= applied {
      continue; // already ran on this database
    }

    // A transaction makes each step all-or-nothing: if the SQL fails,
    // the version isn't bumped and the database is left as it was.
    let tx = conn.transaction()?;
    tx.execute_batch(sql)?;
    tx.pragma_update(None, "user_version", version)?;
    tx.commit()?;
  }
  Ok(())
}
