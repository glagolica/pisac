//! Error types.

use std::fmt;
use std::io;

/// Position in source for error reporting.
#[derive(Debug, Clone, Default)]
pub struct SourcePosition {
  pub line: usize,
  pub column: usize,
  #[allow(dead_code)]
  pub offset: usize,
}

impl SourcePosition {
  #[allow(dead_code)]
  pub fn new(line: usize, column: usize, offset: usize) -> Self {
    Self {
      line,
      column,
      offset,
    }
  }
}

#[derive(Debug)]
#[allow(dead_code)]
pub enum RenderError {
  Io(io::Error),
  InvalidUtf8(std::string::FromUtf8Error),
  InvalidFormat {
    message: String,
    pos: Option<SourcePosition>,
  },
  InvalidJson {
    message: String,
    pos: Option<SourcePosition>,
  },
  InvalidDast {
    message: String,
  },
  UnexpectedEof {
    pos: Option<SourcePosition>,
  },
  UnexpectedToken {
    expected: String,
    found: String,
    pos: Option<SourcePosition>,
  },
  UnsupportedFormat {
    format: String,
  },
}

fn fmt_pos(pos: &Option<SourcePosition>) -> String {
  match pos {
    Some(p) => format!(" at line {}, column {}", p.line, p.column),
    None => String::new(),
  }
}

impl fmt::Display for RenderError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      RenderError::Io(e) => write!(f, "IO error: {}", e),
      RenderError::InvalidUtf8(e) => write!(f, "Invalid UTF-8: {}", e),
      RenderError::InvalidFormat { message, pos } => {
        write!(f, "Invalid format: {}{}", message, fmt_pos(pos))
      }
      RenderError::InvalidJson { message, pos } => {
        write!(f, "Invalid JSON: {}{}", message, fmt_pos(pos))
      }
      RenderError::InvalidDast { message } => {
        write!(f, "Invalid DAST: {}", message)
      }
      RenderError::UnexpectedEof { pos } => {
        write!(f, "Unexpected end of file{}", fmt_pos(pos))
      }
      RenderError::UnexpectedToken {
        expected,
        found,
        pos,
      } => {
        write!(f, "Expected {}, found {}{}", expected, found, fmt_pos(pos))
      }
      RenderError::UnsupportedFormat { format } => {
        write!(f, "Unsupported format: {}", format)
      }
    }
  }
}

impl std::error::Error for RenderError {}

impl From<io::Error> for RenderError {
  fn from(e: io::Error) -> Self {
    RenderError::Io(e)
  }
}

impl From<std::string::FromUtf8Error> for RenderError {
  fn from(e: std::string::FromUtf8Error) -> Self {
    RenderError::InvalidUtf8(e)
  }
}

/// Result type using RenderError.
#[allow(dead_code)]
pub type Result<T> = std::result::Result<T, RenderError>;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_source_position_new() {
    let pos = SourcePosition::new(10, 5, 100);
    assert_eq!(pos.line, 10);
    assert_eq!(pos.column, 5);
    assert_eq!(pos.offset, 100);
  }

  #[test]
  fn test_source_position_default() {
    let pos = SourcePosition::default();
    assert_eq!(pos.line, 0);
    assert_eq!(pos.column, 0);
    assert_eq!(pos.offset, 0);
  }

  #[test]
  fn test_render_error_invalid_format() {
    let err = RenderError::InvalidFormat {
      message: "bad syntax".to_string(),
      pos: Some(SourcePosition::new(5, 10, 50)),
    };
    let msg = format!("{}", err);
    assert!(msg.contains("Invalid format"));
    assert!(msg.contains("bad syntax"));
    assert!(msg.contains("line 5"));
    assert!(msg.contains("column 10"));
  }

  #[test]
  fn test_render_error_invalid_json() {
    let err = RenderError::InvalidJson {
      message: "missing comma".to_string(),
      pos: None,
    };
    let msg = format!("{}", err);
    assert!(msg.contains("Invalid JSON"));
    assert!(msg.contains("missing comma"));
  }

  #[test]
  fn test_render_error_unexpected_eof() {
    let err = RenderError::UnexpectedEof {
      pos: Some(SourcePosition::new(100, 1, 500)),
    };
    let msg = format!("{}", err);
    assert!(msg.contains("Unexpected end of file"));
    assert!(msg.contains("line 100"));
  }
}
