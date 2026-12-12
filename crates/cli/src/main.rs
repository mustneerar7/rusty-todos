//! `todos`: an interactive todo list in the terminal.

mod command;
mod repl;

use anyhow::Context;
use todos_core::Db;

fn main() -> anyhow::Result<()> {
  let path = Db::default_path().context("could not prepare the data folder")?;
  println!("Database: {}", path.display());

  let db = Db::open(&path).with_context(|| format!("could not open {}", path.display()))?;
  repl::run(&db)?;
  Ok(())
}
