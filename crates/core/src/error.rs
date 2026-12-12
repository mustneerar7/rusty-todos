#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("a task needs a title")]
  EmptyTitle,

  #[error("no task with id {0}")]
  NotFound(i64),

  #[error("database error: {0}")]
  Db(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
