use std::str::FromStr;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
  All,
  Pending,
  Done,
}

#[derive(Debug, PartialEq)]
pub enum Command {
  Add(String),
  List(Filter),
  Done(i64),
  Undo(i64),
  Edit(i64, String),
  Delete(i64),
  Clear,
  Help,
  Quit,
}

/// Implementing `FromStr` lets us write `line.parse::<Command>()`.
impl FromStr for Command {
  type Err = AppError;

  fn from_str(input: &str) -> Result<Self, Self::Err> {
    let (name, rest) = split_first_word(input);

    match name.to_lowercase().as_str() {
      "add" | "a" => parse_text(rest, "usage: add <title>").map(Command::Add),
      "list" | "ls" => parse_filter(rest).map(Command::List),
      "done" | "d" => parse_id(rest, "usage: done <id>").map(Command::Done),
      "undo" | "u" => parse_id(rest, "usage: undo <id>").map(Command::Undo),
      "edit" | "e" => {
        let (id, title) = split_first_word(rest);
        let id = parse_id(id, "usage: edit <id> <new title>")?;
        let title = parse_text(title, "usage: edit <id> <new title>")?;
        Ok(Command::Edit(id, title))
      }
      "delete" | "del" | "rm" => parse_id(rest, "usage: delete <id>").map(Command::Delete),
      "clear" => Ok(Command::Clear),
      "help" | "h" | "?" => Ok(Command::Help),
      "quit" | "exit" | "q" => Ok(Command::Quit),
      other => Err(AppError::InvalidInput(format!(
        "unknown command '{other}' (type 'help' to see commands)"
      ))),
    }
  }
}

fn split_first_word(input: &str) -> (&str, &str) {
  let input = input.trim();
  match input.split_once(char::is_whitespace) {
    Some((first, rest)) => (first, rest.trim()),
    None => (input, ""),
  }
}

fn parse_text(text: &str, usage: &str) -> Result<String, AppError> {
  if text.is_empty() {
    Err(AppError::InvalidInput(usage.to_string()))
  } else {
    Ok(text.to_string())
  }
}

fn parse_id(text: &str, usage: &str) -> Result<i64, AppError> {
  if text.is_empty() {
    return Err(AppError::InvalidInput(usage.to_string()));
  }
  text
    .parse()
    .map_err(|_| AppError::InvalidInput(format!("'{text}' is not a valid id")))
}

fn parse_filter(text: &str) -> Result<Filter, AppError> {
  match text.to_lowercase().as_str() {
    "" | "all" => Ok(Filter::All),
    "pending" | "todo" => Ok(Filter::Pending),
    "done" => Ok(Filter::Done),
    other => Err(AppError::InvalidInput(format!(
      "unknown filter '{other}' (use: all, pending, done)"
    ))),
  }
}
