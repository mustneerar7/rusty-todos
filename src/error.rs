use std::fmt;
use std::io;

#[derive(Debug)]
pub enum AppError {
  Db(rusqlite::Error),
  Io(io::Error),
  InvalidInput(String),
  NotFound(i64),
}

impl fmt::Display for AppError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      AppError::Db(e) => write!(f, "database error: {e}"),
      AppError::Io(e) => write!(f, "io error: {e}"),
      AppError::InvalidInput(msg) => write!(f, "{msg}"),
      AppError::NotFound(id) => write!(f, "no task with id {id}"),
    }
  }
}

impl std::error::Error for AppError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      AppError::Db(e) => Some(e),
      AppError::Io(e) => Some(e),
      AppError::InvalidInput(_) | AppError::NotFound(_) => None,
    }
  }
}

// These `From` impls are what let `?` turn a library error into an AppError.
impl From<rusqlite::Error> for AppError {
  fn from(e: rusqlite::Error) -> Self {
    AppError::Db(e)
  }
}

impl From<io::Error> for AppError {
  fn from(e: io::Error) -> Self {
    AppError::Io(e)
  }
}
