//! Input formats: JSON and DAST (binary) readers

mod dast;
mod json;

pub use dast::DastReader;
pub use json::JsonReader;

use crate::ast::Document;
use crate::error::RenderError;

/// Magic bytes for DAST format identification.
pub const DAST_MAGIC: &[u8; 4] = b"DAST";
/// Current DAST format version.
pub const DAST_VERSION: u8 = 1;

/// Detect input format from file content.
pub fn detect_format(data: &[u8]) -> InputFileFormat {
  if data.len() >= 4 && &data[..4] == DAST_MAGIC {
    InputFileFormat::Dast
  } else if data
    .first()
    .map(|&c| c == b'{' || c.is_ascii_whitespace())
    .unwrap_or(false)
  {
    InputFileFormat::Json
  } else {
    InputFileFormat::Unknown
  }
}

/// Detected input file format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFileFormat {
  Json,
  Dast,
  Unknown,
}

/// Read document from JSON format.
pub fn read_json(data: &str) -> Result<Document, RenderError> {
  JsonReader::new().read(data)
}

/// Read document from DAST binary format.
pub fn read_dast(data: &[u8]) -> Result<Document, RenderError> {
  let mut cursor = std::io::Cursor::new(data);
  DastReader::new()
    .read(&mut cursor)
    .map_err(|e| RenderError::InvalidDast {
      message: e.to_string(),
    })
}

/// Read document from auto-detected format.
pub fn read_auto(data: &[u8]) -> Result<Document, RenderError> {
  match detect_format(data) {
    InputFileFormat::Json => {
      let text = std::str::from_utf8(data).map_err(|_| RenderError::InvalidFormat {
        message: "Invalid UTF-8 in JSON file".to_string(),
        pos: None,
      })?;
      read_json(text)
    }
    InputFileFormat::Dast => read_dast(data),
    InputFileFormat::Unknown => Err(RenderError::UnsupportedFormat {
      format: "unknown (not JSON or DAST)".to_string(),
    }),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_detect_format_dast() {
    let data = b"DAST\x01\x00...";
    assert_eq!(detect_format(data), InputFileFormat::Dast);
  }

  #[test]
  fn test_detect_format_json() {
    let data = b"{\"source_path\": \"test.md\"}";
    assert_eq!(detect_format(data), InputFileFormat::Json);
  }

  #[test]
  fn test_detect_format_json_whitespace() {
    let data = b"  \n{\"source_path\": \"test.md\"}";
    assert_eq!(detect_format(data), InputFileFormat::Json);
  }

  #[test]
  fn test_detect_format_unknown() {
    let data = b"random garbage";
    assert_eq!(detect_format(data), InputFileFormat::Unknown);
  }
}
