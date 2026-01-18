//! HTML rendering module
//!
//! Converts AST documents to HTML output wrapped in pisac containers.

mod escape;
mod writer;

pub use writer::HtmlWriter;

use crate::ast::Document;
use crate::cli::Args;

/// Render document to HTML string.
pub fn render(doc: &Document, args: &Args) -> String {
  let writer = HtmlWriter::new(args);
  writer.render(doc)
}

/// Render document to minified HTML string.
pub fn render_minified(doc: &Document, args: &Args) -> String {
  let writer = HtmlWriter::new_minified(args);
  writer.render(doc)
}
