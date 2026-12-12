#[derive(Debug, Clone, PartialEq)]
pub struct Task {
  pub id: i64,
  pub title: String,
  pub done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
  All,
  Pending,
  Done,
}

impl Filter {
  pub fn matches(self, task: &Task) -> bool {
    match self {
      Filter::All => true,
      Filter::Pending => !task.done,
      Filter::Done => task.done,
    }
  }
}
