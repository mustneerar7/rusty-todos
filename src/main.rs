mod app;
mod command;
mod db;
mod error;
mod task;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use db::Db;
use error::AppError;

/// Set this environment variable to use a different database file.
const DB_ENV_VAR: &str = "TODO_DB";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fatal: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), AppError> {
    let path = db_path()?;
    println!("Database: {}", path.display());

    let db = Db::open(&path)?;
    app::run(&db)
}

/// `$TODO_DB` if set, otherwise the OS's per-user data folder:
/// - macOS: ~/Library/Application Support/todos/todos.db
/// - Linux: ~/.local/share/todos/todos.db
/// - Windows: %APPDATA%\todos\todos.db
fn db_path() -> Result<PathBuf, AppError> {
    if let Some(custom) = env::var_os(DB_ENV_VAR) {
        return Ok(PathBuf::from(custom));
    }

    let Some(data_dir) = dirs::data_dir() else {
        return Ok(PathBuf::from("todos.db"));
    };

    let dir = data_dir.join("todos");
    fs::create_dir_all(&dir)?;
    Ok(dir.join("todos.db"))
}
