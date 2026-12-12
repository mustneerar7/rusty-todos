//! Turning a line of input into a `Command`. Pure: no I/O, no store.

use std::str::FromStr;

use todos_core::Filter;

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

/// Input problems. Separate from `todos_core::Error` because they belong to
/// the text interface: a GUI would never produce them.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
  #[error("unknown command '{0}' (type 'help' to see commands)")]
  UnknownCommand(String),

  #[error("usage: {0}")]
  Usage(&'static str),

  #[error("'{0}' is not a valid id")]
  InvalidId(String),

  #[error("unknown filter '{0}' (use: all, pending, done)")]
  UnknownFilter(String),
}

/// Implementing `FromStr` lets callers write `line.parse::<Command>()`.
impl FromStr for Command {
  type Err = ParseError;

  fn from_str(input: &str) -> Result<Self, Self::Err> {
    let (name, rest) = split_first_word(input);

    match name.to_lowercase().as_str() {
      "add" | "a" => parse_title(rest, "add <title>").map(Command::Add),
      "list" | "ls" => parse_filter(rest).map(Command::List),
      "done" | "d" => parse_id(rest, "done <id>").map(Command::Done),
      "undo" | "u" => parse_id(rest, "undo <id>").map(Command::Undo),
      "edit" | "e" => {
        const USAGE: &str = "edit <id> <title>";
        let (id, title) = split_first_word(rest);
        Ok(Command::Edit(
          parse_id(id, USAGE)?,
          parse_title(title, USAGE)?,
        ))
      }
      "delete" | "del" | "rm" => parse_id(rest, "delete <id>").map(Command::Delete),
      "clear" => Ok(Command::Clear),
      "help" | "h" | "?" => Ok(Command::Help),
      "quit" | "exit" | "q" => Ok(Command::Quit),
      other => Err(ParseError::UnknownCommand(other.to_string())),
    }
  }
}

/// `"edit 3 new title"` -> `("edit", "3 new title")`. Both are slices of
/// `input`: nothing is copied.
fn split_first_word(input: &str) -> (&str, &str) {
  let input = input.trim();
  match input.split_once(char::is_whitespace) {
    Some((first, rest)) => (first, rest.trim()),
    None => (input, ""),
  }
}

fn parse_title(text: &str, usage: &'static str) -> Result<String, ParseError> {
  if text.is_empty() {
    return Err(ParseError::Usage(usage));
  }
  Ok(text.to_string())
}

fn parse_id(text: &str, usage: &'static str) -> Result<i64, ParseError> {
  if text.is_empty() {
    return Err(ParseError::Usage(usage));
  }
  text
    .parse()
    .map_err(|_| ParseError::InvalidId(text.to_string()))
}

fn parse_filter(text: &str) -> Result<Filter, ParseError> {
  match text.to_lowercase().as_str() {
    "" | "all" => Ok(Filter::All),
    "pending" | "todo" => Ok(Filter::Pending),
    "done" => Ok(Filter::Done),
    other => Err(ParseError::UnknownFilter(other.to_string())),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn parse(s: &str) -> Result<Command, ParseError> {
    s.parse()
  }

  #[test]
  fn parses_commands_and_aliases() {
    assert_eq!(
      parse("add  buy milk ").unwrap(),
      Command::Add("buy milk".into())
    );
    assert_eq!(parse("rm 4").unwrap(), Command::Delete(4));
    assert_eq!(
      parse("EDIT 2 new title").unwrap(),
      Command::Edit(2, "new title".into())
    );
    assert_eq!(parse("ls pending").unwrap(), Command::List(Filter::Pending));
  }

  #[test]
  fn rejects_bad_input() {
    assert!(matches!(parse("add"), Err(ParseError::Usage(_))));
    assert!(matches!(parse("done abc"), Err(ParseError::InvalidId(_))));
    assert!(matches!(parse("edit 2"), Err(ParseError::Usage(_))));
    assert!(matches!(
      parse("list someday"),
      Err(ParseError::UnknownFilter(_))
    ));
    assert!(matches!(parse("fly"), Err(ParseError::UnknownCommand(_))));
  }
}
