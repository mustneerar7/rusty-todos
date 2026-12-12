use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
  pub id: i64,
  pub title: String,
  pub done: bool,
}

impl fmt::Display for Task {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mark = if self.done { "x" } else { " " };
    write!(f, "[{mark}] {:>3}  {}", self.id, self.title)
  }
}
