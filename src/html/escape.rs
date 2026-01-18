//! HTML escaping utilities.
//!
//! Provides fast HTML entity escaping without allocations where possible.

/// Escape HTML special characters and append directly to output buffer.
/// Avoids creating intermediate String allocation.
#[inline]
pub fn escape_into(out: &mut String, s: &str) {
  for c in s.chars() {
    match c {
      '&' => out.push_str("&amp;"),
      '<' => out.push_str("&lt;"),
      '>' => out.push_str("&gt;"),
      '"' => out.push_str("&quot;"),
      '\'' => out.push_str("&#39;"),
      c => out.push(c),
    }
  }
}

/// Escape HTML and return new string.
/// Use escape_into for better performance when you have a buffer.
#[allow(dead_code)]
#[inline]
pub fn escape(s: &str) -> String {
  let mut out = String::with_capacity(s.len() + 16);
  escape_into(&mut out, s);
  out
}

/// Escape attribute value (double-quote context).
#[inline]
pub fn escape_attr_into(out: &mut String, s: &str) {
  for c in s.chars() {
    match c {
      '&' => out.push_str("&amp;"),
      '"' => out.push_str("&quot;"),
      '<' => out.push_str("&lt;"),
      '>' => out.push_str("&gt;"),
      c => out.push(c),
    }
  }
}

/// Check if string needs escaping.
#[allow(dead_code)]
#[inline]
pub fn needs_escape(s: &str) -> bool {
  s.bytes()
    .any(|b| matches!(b, b'&' | b'<' | b'>' | b'"' | b'\''))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_escape_ampersand() {
    assert_eq!(escape("a & b"), "a &amp; b");
  }

  #[test]
  fn test_escape_less_than() {
    assert_eq!(escape("<tag>"), "&lt;tag&gt;");
  }

  #[test]
  fn test_escape_quotes() {
    assert_eq!(escape(r#""test""#), "&quot;test&quot;");
  }

  #[test]
  fn test_escape_single_quotes() {
    assert_eq!(escape("it's"), "it&#39;s");
  }

  #[test]
  fn test_escape_no_change() {
    let s = "normal text 123";
    assert_eq!(escape(s), s);
  }

  #[test]
  fn test_needs_escape() {
    assert!(needs_escape("<script>"));
    assert!(needs_escape("a & b"));
    assert!(!needs_escape("normal text"));
  }

  #[test]
  fn test_escape_into() {
    let mut out = String::new();
    escape_into(&mut out, "<div>");
    assert_eq!(out, "&lt;div&gt;");
  }

  #[test]
  fn test_escape_attr_into() {
    let mut out = String::new();
    escape_attr_into(&mut out, r#"value with "quotes""#);
    assert_eq!(out, "value with &quot;quotes&quot;");
  }
}
