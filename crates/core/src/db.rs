use std::path::{Path, PathBuf};
use std::{env, fs, io};

use rusqlite::{Connection, Row, params};

use crate::{Error, Filter, Result, Task};

/// Set this environment variable to use a different database file.
const DB_ENV_VAR: &str = "TODO_DB";

pub struct Db {
  conn: Connection,
}

impl Db {
  /// Where every app (CLI, desktop) keeps its tasks, so they all share them:
  /// `$TODO_DB` if set, otherwise the OS's per-user data folder
  /// (on macOS: ~/Library/Application Support/todos/todos.db).
  pub fn default_path() -> io::Result<PathBuf> {
    if let Some(custom) = env::var_os(DB_ENV_VAR) {
      return Ok(PathBuf::from(custom));
    }

    let Some(data_dir) = dirs::data_dir() else {
      return Ok(PathBuf::from("todos.db"));
    };

    let dir = data_dir.join("todos");
    fs::create_dir_all(&dir)?; // SQLite creates the file, but not missing folders
    Ok(dir.join("todos.db"))
  }

  pub fn open(path: &Path) -> Result<Self> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
      "CREATE TABLE IF NOT EXISTS tasks (
        id    INTEGER PRIMARY KEY AUTOINCREMENT,
        title TEXT    NOT NULL,
        done  INTEGER NOT NULL DEFAULT 0
      );",
    )?;
    Ok(Db { conn })
  }

  pub fn add(&self, title: &str) -> Result<Task> {
    let title = clean_title(title)?;
    self
      .conn
      .execute("INSERT INTO tasks (title) VALUES (?1)", params![title])?;

    Ok(Task {
      id: self.conn.last_insert_rowid(),
      title: title.to_string(),
      done: false,
    })
  }

  pub fn list(&self, filter: Filter) -> Result<Vec<Task>> {
    let sql = match filter {
      Filter::All => "SELECT id, title, done FROM tasks ORDER BY id",
      Filter::Pending => "SELECT id, title, done FROM tasks WHERE done = 0 ORDER BY id",
      Filter::Done => "SELECT id, title, done FROM tasks WHERE done = 1 ORDER BY id",
    };

    let mut stmt = self.conn.prepare(sql)?;
    let tasks = stmt
      .query_map([], task_from_row)?
      .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(tasks)
  }

  pub fn set_done(&self, id: i64, done: bool) -> Result<()> {
    let changed = self.conn.execute(
      "UPDATE tasks SET done = ?1 WHERE id = ?2",
      params![done, id],
    )?;
    ensure_found(changed, id)
  }

  pub fn rename(&self, id: i64, title: &str) -> Result<()> {
    let title = clean_title(title)?;
    let changed = self.conn.execute(
      "UPDATE tasks SET title = ?1 WHERE id = ?2",
      params![title, id],
    )?;
    ensure_found(changed, id)
  }

  pub fn delete(&self, id: i64) -> Result<()> {
    let changed = self
      .conn
      .execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    ensure_found(changed, id)
  }

  pub fn clear_done(&self) -> Result<usize> {
    Ok(self.conn.execute("DELETE FROM tasks WHERE done = 1", [])?)
  }
}

/// Trimmed, and never empty. Lives here so every interface gets the same rule.
fn clean_title(title: &str) -> Result<&str> {
  let title = title.trim();
  if title.is_empty() {
    Err(Error::EmptyTitle)
  } else {
    Ok(title)
  }
}

fn task_from_row(row: &Row) -> rusqlite::Result<Task> {
  Ok(Task {
    id: row.get(0)?,
    title: row.get(1)?,
    done: row.get(2)?,
  })
}

/// UPDATE/DELETE report how many rows they touched; 0 means the id didn't exist.
fn ensure_found(rows_changed: usize, id: i64) -> Result<()> {
  if rows_changed == 0 {
    Err(Error::NotFound(id))
  } else {
    Ok(())
  }
}
