//! Flavor support for different Markdown dialects
//!
//! Pisac supports multiple Markdown flavors, each with different feature sets:
//!
//! - **CommonMark**: Standard CommonMark specification
//! - **GFM**: GitHub Flavored Markdown (tables, strikethrough, autolinks, task lists)
//! - **Glagolica**: GFM + extended features (alerts, steps, tabs, code highlighting, toc)

use std::fmt;

/// Markdown flavor configuration
///
/// Controls which extended syntax features are rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Flavor {
  /// Standard CommonMark specification
  CommonMark,
  /// GitHub Flavored Markdown
  /// Includes: tables, strikethrough, autolinks, task lists
  Gfm,
  /// Glagolica flavor (default)
  /// Includes all GFM features plus:
  /// - Alert blockquotes (`> [!NOTE]`, `> [!TIP]`, etc.)
  /// - Steps container (`<steps>`, `<step>`)
  /// - Table of contents (`<toc>`)
  /// - Tabbed code blocks (`<tabs>`)
  /// - Code block highlighting (`highlight`, `plusdiff`, `minusdiff`)
  /// - Line numbers in code blocks (`linenumbers`)
  #[default]
  Glagolica,
}

impl Flavor {
  /// Parse flavor from string (case-insensitive)
  pub fn from_str(s: &str) -> Option<Self> {
    match s.to_lowercase().as_str() {
      "commonmark" | "cm" => Some(Self::CommonMark),
      "gfm" | "github" => Some(Self::Gfm),
      "glagolica" | "gl" => Some(Self::Glagolica),
      _ => None,
    }
  }

  /// Check if tables are supported in this flavor
  #[inline]
  pub fn supports_tables(self) -> bool {
    matches!(self, Self::Gfm | Self::Glagolica)
  }

  /// Check if strikethrough is supported in this flavor
  #[inline]
  pub fn supports_strikethrough(self) -> bool {
    matches!(self, Self::Gfm | Self::Glagolica)
  }

  /// Check if autolinks are supported in this flavor
  #[inline]
  pub fn supports_autolinks(self) -> bool {
    matches!(self, Self::Gfm | Self::Glagolica)
  }

  /// Check if task lists are supported in this flavor
  #[inline]
  pub fn supports_task_lists(self) -> bool {
    matches!(self, Self::Gfm | Self::Glagolica)
  }

  /// Check if alert blockquotes are supported in this flavor
  #[inline]
  pub fn supports_alerts(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if steps containers are supported in this flavor
  #[inline]
  pub fn supports_steps(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if table of contents is supported in this flavor
  #[inline]
  pub fn supports_toc(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if tabbed code blocks are supported in this flavor
  #[inline]
  pub fn supports_tabs(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if code block highlighting is supported in this flavor
  #[inline]
  pub fn supports_code_highlighting(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if code diffs are supported in this flavor
  #[inline]
  pub fn supports_code_diffs(self) -> bool {
    matches!(self, Self::Glagolica)
  }

  /// Check if line numbers in code blocks are supported
  #[inline]
  pub fn supports_linenumbers(self) -> bool {
    matches!(self, Self::Glagolica)
  }
}

impl fmt::Display for Flavor {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::CommonMark => write!(f, "CommonMark"),
      Self::Gfm => write!(f, "GFM"),
      Self::Glagolica => write!(f, "Glagolica"),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_flavor_default() {
    assert_eq!(Flavor::default(), Flavor::Glagolica);
  }

  #[test]
  fn test_flavor_from_str() {
    assert_eq!(Flavor::from_str("commonmark"), Some(Flavor::CommonMark));
    assert_eq!(Flavor::from_str("cm"), Some(Flavor::CommonMark));
    assert_eq!(Flavor::from_str("gfm"), Some(Flavor::Gfm));
    assert_eq!(Flavor::from_str("github"), Some(Flavor::Gfm));
    assert_eq!(Flavor::from_str("glagolica"), Some(Flavor::Glagolica));
    assert_eq!(Flavor::from_str("gl"), Some(Flavor::Glagolica));
    assert_eq!(Flavor::from_str("GLAGOLICA"), Some(Flavor::Glagolica));
    assert_eq!(Flavor::from_str("invalid"), None);
  }

  #[test]
  fn test_flavor_display() {
    assert_eq!(format!("{}", Flavor::CommonMark), "CommonMark");
    assert_eq!(format!("{}", Flavor::Gfm), "GFM");
    assert_eq!(format!("{}", Flavor::Glagolica), "Glagolica");
  }

  #[test]
  fn test_commonmark_features() {
    let f = Flavor::CommonMark;
    assert!(!f.supports_tables());
    assert!(!f.supports_strikethrough());
    assert!(!f.supports_autolinks());
    assert!(!f.supports_task_lists());
    assert!(!f.supports_alerts());
    assert!(!f.supports_steps());
    assert!(!f.supports_toc());
    assert!(!f.supports_tabs());
    assert!(!f.supports_code_highlighting());
    assert!(!f.supports_code_diffs());
    assert!(!f.supports_linenumbers());
  }

  #[test]
  fn test_gfm_features() {
    let f = Flavor::Gfm;
    assert!(f.supports_tables());
    assert!(f.supports_strikethrough());
    assert!(f.supports_autolinks());
    assert!(f.supports_task_lists());
    assert!(!f.supports_alerts());
    assert!(!f.supports_steps());
    assert!(!f.supports_toc());
    assert!(!f.supports_tabs());
    assert!(!f.supports_code_highlighting());
    assert!(!f.supports_code_diffs());
    assert!(!f.supports_linenumbers());
  }

  #[test]
  fn test_glagolica_features() {
    let f = Flavor::Glagolica;
    assert!(f.supports_tables());
    assert!(f.supports_strikethrough());
    assert!(f.supports_autolinks());
    assert!(f.supports_task_lists());
    assert!(f.supports_alerts());
    assert!(f.supports_steps());
    assert!(f.supports_toc());
    assert!(f.supports_tabs());
    assert!(f.supports_code_highlighting());
    assert!(f.supports_code_diffs());
    assert!(f.supports_linenumbers());
  }
}
