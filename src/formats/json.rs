//! JSON format reader for AST documents.
//!
//! Parses JSON files produced by bukvar into Document structures.

use crate::ast::*;
use crate::error::{RenderError, SourcePosition};

/// Parse a Unicode escape sequence (\uXXXX) from 4 hex bytes.
#[inline]
fn parse_unicode_escape(bytes: &[u8]) -> Option<char> {
  std::str::from_utf8(bytes)
    .ok()
    .and_then(|s| u32::from_str_radix(s, 16).ok())
    .and_then(char::from_u32)
}

/// Get the length of a UTF-8 character from its first byte.
#[inline]
fn utf8_char_len(byte: u8) -> usize {
  if byte & 0x80 == 0 {
    1
  } else if byte & 0xE0 == 0xC0 {
    2
  } else if byte & 0xF0 == 0xE0 {
    3
  } else if byte & 0xF8 == 0xF0 {
    4
  } else {
    1
  }
}

/// Reads a Document from JSON format.
pub struct JsonReader {
  pos: usize,
  line: usize,
  col: usize,
}

impl JsonReader {
  pub fn new() -> Self {
    Self {
      pos: 0,
      line: 1,
      col: 1,
    }
  }

  pub fn read(&mut self, input: &str) -> Result<Document, RenderError> {
    let bytes = input.as_bytes();
    self.skip_whitespace(bytes);
    self.read_document(bytes)
  }

  fn read_document(&mut self, input: &[u8]) -> Result<Document, RenderError> {
    self.expect_char(input, b'{')?;
    self.skip_whitespace(input);

    let mut source_path = String::new();
    let mut doc_type = DocumentType::Markdown;
    let mut nodes = Vec::new();
    let mut metadata = DocumentMetadata::default();

    while !self.at_close(input, b'}') {
      let key = self.read_string(input)?;
      self.skip_whitespace(input);
      self.expect_char(input, b':')?;
      self.skip_whitespace(input);

      match key.as_str() {
        "source_path" => source_path = self.read_string(input)?,
        "doc_type" => doc_type = self.read_doc_type(input)?,
        "metadata" => metadata = self.read_metadata(input)?,
        "nodes" => nodes = self.read_nodes(input)?,
        _ => self.skip_value(input)?,
      }

      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(Document {
      source_path,
      doc_type,
      nodes,
      metadata,
    })
  }

  fn read_metadata(&mut self, input: &[u8]) -> Result<DocumentMetadata, RenderError> {
    self.expect_char(input, b'{')?;
    self.skip_whitespace(input);

    let mut meta = DocumentMetadata::default();

    while !self.at_close(input, b'}') {
      let key = self.read_string(input)?;
      self.skip_whitespace(input);
      self.expect_char(input, b':')?;
      self.skip_whitespace(input);

      match key.as_str() {
        "title" => meta.title = Some(self.read_string(input)?),
        "description" => meta.description = Some(self.read_string(input)?),
        "total_lines" => meta.total_lines = self.read_usize(input)?,
        "total_nodes" => meta.total_nodes = self.read_usize(input)?,
        _ => self.skip_value(input)?,
      }

      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(meta)
  }

  fn read_nodes(&mut self, input: &[u8]) -> Result<Vec<Node>, RenderError> {
    self.expect_char(input, b'[')?;
    self.skip_whitespace(input);

    let mut nodes = Vec::new();

    while !self.at_close(input, b']') {
      nodes.push(self.read_node(input)?);
      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(nodes)
  }

  fn read_node(&mut self, input: &[u8]) -> Result<Node, RenderError> {
    self.expect_char(input, b'{')?;
    self.skip_whitespace(input);

    let mut kind = NodeKind::Document;
    let mut span = Span::empty();
    let mut children = Vec::new();

    while !self.at_close(input, b'}') {
      let key = self.read_string(input)?;
      self.skip_whitespace(input);
      self.expect_char(input, b':')?;
      self.skip_whitespace(input);

      match key.as_str() {
        "kind" => kind = self.read_kind(input)?,
        "span" => span = self.read_span(input)?,
        "children" => children = self.read_nodes(input)?,
        _ => self.skip_value(input)?,
      }

      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(Node::with_children(kind, span, children))
  }

  fn read_kind(&mut self, input: &[u8]) -> Result<NodeKind, RenderError> {
    self.expect_char(input, b'{')?;
    self.skip_whitespace(input);

    let mut node_type = String::new();
    let mut level: u8 = 1;
    let mut id: Option<String> = None;
    let mut content: Option<String> = None;
    let mut language: Option<String> = None;
    let mut info: Option<String> = None;
    let mut ordered = false;
    let mut tight = true;
    let mut start: Option<u32> = None;
    let mut marker_str: Option<String> = None;
    let mut checked: Option<bool> = None;
    let mut alignment = Alignment::None;
    let mut is_header = false;
    let mut url: Option<String> = None;
    let mut title: Option<String> = None;
    let mut ref_type_str: Option<String> = None;
    let mut alt: Option<String> = None;
    let mut block_type: u8 = 0;
    let mut label: Option<String> = None;
    let mut style_str: Option<String> = None;
    let mut name: Option<String> = None;
    let mut param_type: Option<String> = None;
    let mut description: Option<String> = None;
    let mut return_type: Option<String> = None;
    let mut exception_type: Option<String> = None;
    let mut reference: Option<String> = None;
    let mut message: Option<String> = None;
    let mut version: Option<String> = None;
    let mut type_expr: Option<String> = None;
    let mut prop_type: Option<String> = None;
    let mut format_str: Option<String> = None;
    let mut alert_type_str: Option<String> = None;
    let mut names: Vec<String> = Vec::new();
    let mut highlight: Option<String> = None;
    let mut plusdiff: Option<String> = None;
    let mut minusdiff: Option<String> = None;
    let mut linenumbers = false;
    let mut shortcode: Option<String> = None;
    let mut username: Option<String> = None;
    let mut number: Option<u32> = None;

    while !self.at_close(input, b'}') {
      let key = self.read_string(input)?;
      self.skip_whitespace(input);
      self.expect_char(input, b':')?;
      self.skip_whitespace(input);

      match key.as_str() {
        "type" => node_type = self.read_string(input)?,
        "level" => level = self.read_usize(input)? as u8,
        "id" => id = Some(self.read_string(input)?),
        "content" => content = Some(self.read_string(input)?),
        "language" => language = Some(self.read_string(input)?),
        "info" => info = Some(self.read_string(input)?),
        "ordered" => ordered = self.read_bool(input)?,
        "tight" => tight = self.read_bool(input)?,
        "start" => start = Some(self.read_usize(input)? as u32),
        "marker" => marker_str = Some(self.read_string(input)?),
        "checked" => checked = Some(self.read_bool(input)?),
        "alignment" => alignment = Self::parse_alignment(&self.read_string(input)?),
        "is_header" => is_header = self.read_bool(input)?,
        "url" => url = Some(self.read_string(input)?),
        "title" => title = Some(self.read_string(input)?),
        "ref_type" => ref_type_str = Some(self.read_string(input)?),
        "alt" => alt = Some(self.read_string(input)?),
        "block_type" => block_type = self.read_usize(input)? as u8,
        "label" => label = Some(self.read_string(input)?),
        "style" => style_str = Some(self.read_string(input)?),
        "name" => name = Some(self.read_string(input)?),
        "param_type" => param_type = Some(self.read_string(input)?),
        "description" => description = Some(self.read_string(input)?),
        "return_type" => return_type = Some(self.read_string(input)?),
        "exception_type" => exception_type = Some(self.read_string(input)?),
        "reference" => reference = Some(self.read_string(input)?),
        "message" => message = Some(self.read_string(input)?),
        "version" => version = Some(self.read_string(input)?),
        "type_expr" => type_expr = Some(self.read_string(input)?),
        "prop_type" => prop_type = Some(self.read_string(input)?),
        "format" => format_str = Some(self.read_string(input)?),
        "alert_type" => alert_type_str = Some(self.read_string(input)?),
        "names" => names = self.read_string_array(input)?,
        "highlight" => highlight = Some(self.read_string(input)?),
        "plusdiff" => plusdiff = Some(self.read_string(input)?),
        "minusdiff" => minusdiff = Some(self.read_string(input)?),
        "linenumbers" => linenumbers = self.read_bool(input)?,
        "shortcode" => shortcode = Some(self.read_string(input)?),
        "username" => username = Some(self.read_string(input)?),
        "number" => number = Some(self.read_usize(input)? as u32),
        _ => self.skip_value(input)?,
      }

      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(self.build_node_kind(
      &node_type,
      level,
      id,
      content,
      language,
      info,
      ordered,
      tight,
      start,
      marker_str,
      checked,
      alignment,
      is_header,
      url,
      title,
      ref_type_str,
      alt,
      block_type,
      label,
      style_str,
      name,
      param_type,
      description,
      return_type,
      exception_type,
      reference,
      message,
      version,
      type_expr,
      prop_type,
      format_str,
      alert_type_str,
      names,
      highlight,
      plusdiff,
      minusdiff,
      linenumbers,
      shortcode,
      username,
      number,
    ))
  }

  #[allow(clippy::too_many_arguments)]
  fn build_node_kind(
    &self,
    node_type: &str,
    level: u8,
    id: Option<String>,
    content: Option<String>,
    language: Option<String>,
    info: Option<String>,
    ordered: bool,
    tight: bool,
    start: Option<u32>,
    marker_str: Option<String>,
    checked: Option<bool>,
    alignment: Alignment,
    is_header: bool,
    url: Option<String>,
    title: Option<String>,
    ref_type_str: Option<String>,
    alt: Option<String>,
    block_type: u8,
    label: Option<String>,
    style_str: Option<String>,
    name: Option<String>,
    param_type: Option<String>,
    description: Option<String>,
    return_type: Option<String>,
    exception_type: Option<String>,
    reference: Option<String>,
    message: Option<String>,
    version: Option<String>,
    type_expr: Option<String>,
    prop_type: Option<String>,
    format_str: Option<String>,
    alert_type_str: Option<String>,
    names: Vec<String>,
    highlight: Option<String>,
    plusdiff: Option<String>,
    minusdiff: Option<String>,
    linenumbers: bool,
    shortcode: Option<String>,
    username: Option<String>,
    number: Option<u32>,
  ) -> NodeKind {
    match node_type {
      "Document" => NodeKind::Document,
      "Heading" => NodeKind::Heading { level, id },
      "Paragraph" => NodeKind::Paragraph,
      "BlockQuote" => NodeKind::BlockQuote,
      "CodeBlock" => {
        self.build_code_block(language, info, highlight, plusdiff, minusdiff, linenumbers)
      }
      "FencedCodeBlock" => NodeKind::FencedCodeBlock { language, info },
      "IndentedCodeBlock" => NodeKind::IndentedCodeBlock,
      "HtmlBlock" => NodeKind::HtmlBlock { block_type },
      "ThematicBreak" => NodeKind::ThematicBreak,
      "List" => NodeKind::List {
        ordered,
        start,
        tight,
      },
      "ListItem" => NodeKind::ListItem {
        marker: self.parse_marker(marker_str.as_deref()),
        checked,
      },
      "Table" => NodeKind::Table,
      "TableHead" => NodeKind::TableHead,
      "TableBody" => NodeKind::TableBody,
      "TableRow" => NodeKind::TableRow,
      "TableCell" => NodeKind::TableCell {
        alignment,
        is_header,
      },
      "Text" => NodeKind::Text {
        content: content.unwrap_or_default(),
      },
      "Emphasis" => NodeKind::Emphasis,
      "Strong" => NodeKind::Strong,
      "Strikethrough" => NodeKind::Strikethrough,
      "Code" => NodeKind::Code {
        content: content.unwrap_or_default(),
      },
      "CodeSpan" => NodeKind::CodeSpan {
        content: content.unwrap_or_default(),
      },
      "Link" => NodeKind::Link {
        url: url.unwrap_or_default(),
        title,
        ref_type: self.parse_ref_type(ref_type_str.as_deref()),
      },
      "Image" => NodeKind::Image {
        url: url.unwrap_or_default(),
        alt: alt.unwrap_or_default(),
        title,
      },
      "AutoLink" => NodeKind::AutoLink {
        url: url.unwrap_or_default(),
      },
      "HardBreak" => NodeKind::HardBreak,
      "SoftBreak" => NodeKind::SoftBreak,
      "HtmlInline" => NodeKind::HtmlInline {
        content: content.unwrap_or_default(),
      },
      "LinkReference" => NodeKind::LinkReference {
        label: label.unwrap_or_default(),
        ref_type: self.parse_ref_type(ref_type_str.as_deref()),
      },
      "LinkDefinition" => NodeKind::LinkDefinition {
        label: label.unwrap_or_default(),
        url: url.unwrap_or_default(),
        title,
      },
      "FootnoteReference" => NodeKind::FootnoteReference {
        label: label.unwrap_or_default(),
      },
      "FootnoteDefinition" => NodeKind::FootnoteDefinition {
        label: label.unwrap_or_default(),
      },
      "TaskListMarker" => NodeKind::TaskListMarker {
        checked: checked.unwrap_or(false),
      },
      "Emoji" => NodeKind::Emoji {
        shortcode: shortcode.unwrap_or_default(),
      },
      "Mention" => NodeKind::Mention {
        username: username.unwrap_or_default(),
      },
      "IssueReference" => NodeKind::IssueReference {
        number: number.unwrap_or(0),
      },
      "DocComment" => NodeKind::DocComment {
        style: self.parse_doc_style(style_str.as_deref()),
      },
      "DocTag" => NodeKind::DocTag {
        name: name.unwrap_or_default(),
        content,
      },
      "DocParam" => NodeKind::DocParam {
        name: name.unwrap_or_default(),
        param_type,
        description,
      },
      "DocReturn" => NodeKind::DocReturn {
        return_type,
        description,
      },
      "DocThrows" => NodeKind::DocThrows {
        exception_type: exception_type.unwrap_or_default(),
        description,
      },
      "DocExample" => NodeKind::DocExample {
        content: content.unwrap_or_default(),
      },
      "DocSee" => NodeKind::DocSee {
        reference: reference.unwrap_or_default(),
      },
      "DocDeprecated" => NodeKind::DocDeprecated { message },
      "DocSince" => NodeKind::DocSince {
        version: version.unwrap_or_default(),
      },
      "DocAuthor" => NodeKind::DocAuthor {
        name: name.unwrap_or_default(),
      },
      "DocVersion" => NodeKind::DocVersion {
        version: version.unwrap_or_default(),
      },
      "DocDescription" => NodeKind::DocDescription {
        content: content.unwrap_or_default(),
      },
      "DocType" => NodeKind::DocType {
        type_expr: type_expr.unwrap_or_default(),
      },
      "DocProperty" => NodeKind::DocProperty {
        name: name.unwrap_or_default(),
        prop_type,
        description,
      },
      "DocCallback" => NodeKind::DocCallback {
        name: name.unwrap_or_default(),
      },
      "DocTypedef" => NodeKind::DocTypedef {
        name: name.unwrap_or_default(),
        type_expr,
      },
      "Frontmatter" => NodeKind::Frontmatter {
        format: self.parse_frontmatter_format(format_str.as_deref()),
        content: content.unwrap_or_default(),
      },
      "MathInline" => NodeKind::MathInline {
        content: content.unwrap_or_default(),
      },
      "MathBlock" => NodeKind::MathBlock {
        content: content.unwrap_or_default(),
      },
      "Footnote" => NodeKind::Footnote {
        label: label.unwrap_or_default(),
      },
      "DefinitionList" => NodeKind::DefinitionList,
      "DefinitionTerm" => NodeKind::DefinitionTerm,
      "DefinitionDescription" => NodeKind::DefinitionDescription,
      "AutoUrl" => NodeKind::AutoUrl {
        url: url.unwrap_or_default(),
      },
      "Alert" => NodeKind::Alert {
        alert_type: self.parse_alert_type(alert_type_str.as_deref()),
      },
      "Steps" => NodeKind::Steps,
      "Step" => NodeKind::Step,
      "Toc" => NodeKind::Toc,
      "Tabs" => NodeKind::Tabs { names },
      _ => NodeKind::Paragraph, // fallback
    }
  }

  #[allow(clippy::too_many_arguments)]
  fn build_code_block(
    &self,
    language: Option<String>,
    info: Option<String>,
    highlight: Option<String>,
    plusdiff: Option<String>,
    minusdiff: Option<String>,
    linenumbers: bool,
  ) -> NodeKind {
    let has_ext = highlight.is_some() || plusdiff.is_some() || minusdiff.is_some() || linenumbers;
    if has_ext {
      NodeKind::CodeBlockExt {
        language,
        highlight,
        plusdiff,
        minusdiff,
        linenumbers,
      }
    } else {
      NodeKind::CodeBlock { language, info }
    }
  }

  fn read_span(&mut self, input: &[u8]) -> Result<Span, RenderError> {
    self.expect_char(input, b'{')?;
    self.skip_whitespace(input);

    let mut start = 0;
    let mut end = 0;
    let mut line = 0;
    let mut column = 0;

    while !self.at_close(input, b'}') {
      let key = self.read_string(input)?;
      self.skip_whitespace(input);
      self.expect_char(input, b':')?;
      self.skip_whitespace(input);

      match key.as_str() {
        "start" => start = self.read_usize(input)?,
        "end" => end = self.read_usize(input)?,
        "line" => line = self.read_usize(input)?,
        "column" => column = self.read_usize(input)?,
        _ => self.skip_value(input)?,
      }

      self.skip_whitespace(input);
      self.skip_comma(input);
    }

    Ok(Span::new(start, end, line, column))
  }

  fn read_doc_type(&mut self, input: &[u8]) -> Result<DocumentType, RenderError> {
    let s = self.read_string(input)?;
    Ok(match s.as_str() {
      "Markdown" => DocumentType::Markdown,
      "JavaScript" => DocumentType::JavaScript,
      "TypeScript" => DocumentType::TypeScript,
      "Java" => DocumentType::Java,
      "Python" => DocumentType::Python,
      _ => DocumentType::Markdown,
    })
  }

  fn read_string(&mut self, input: &[u8]) -> Result<String, RenderError> {
    self.expect_char(input, b'"')?;

    let start = self.pos;
    let mut has_escapes = false;

    // Fast scan to find end of string
    while self.pos < input.len() {
      match input[self.pos] {
        b'"' => break,
        b'\\' => self.skip_escape_in_scan(&mut has_escapes, input),
        _ => self.pos += 1,
      }
    }

    let end = self.pos;
    self.advance(input); // consume closing quote

    // Fast path: no escapes, just convert the slice
    if !has_escapes {
      return self.utf8_slice_to_string(input, start, end);
    }

    // Slow path: process escape sequences
    Ok(self.process_escaped_string(input, start, end))
  }

  fn skip_escape_in_scan(&mut self, has_escapes: &mut bool, input: &[u8]) {
    *has_escapes = true;
    self.pos += 1;
    if self.pos < input.len() {
      self.pos += 1;
    }
  }

  fn utf8_slice_to_string(
    &self,
    input: &[u8],
    start: usize,
    end: usize,
  ) -> Result<String, RenderError> {
    std::str::from_utf8(&input[start..end])
      .map(|s| s.to_string())
      .map_err(|_| RenderError::InvalidFormat {
        message: "Invalid UTF-8 in string".to_string(),
        pos: Some(self.current_pos()),
      })
  }

  fn process_escaped_string(&self, input: &[u8], start: usize, end: usize) -> String {
    let mut result = String::new();
    let mut i = start;

    while i < end {
      i = self.process_string_char(input, i, end, &mut result);
    }

    result
  }

  fn process_string_char(&self, input: &[u8], i: usize, end: usize, result: &mut String) -> usize {
    if input[i] == b'\\' && i + 1 < end {
      return self.process_escape_sequence(input, i + 1, end, result);
    }
    self.push_utf8_char(input, i, end, result)
  }

  fn process_escape_sequence(
    &self,
    input: &[u8],
    i: usize,
    end: usize,
    result: &mut String,
  ) -> usize {
    match input[i] {
      b'"' => result.push('"'),
      b'\\' => result.push('\\'),
      b'n' => result.push('\n'),
      b'r' => result.push('\r'),
      b't' => result.push('\t'),
      b'u' if i + 4 < end => return self.process_unicode_escape(input, i, result),
      _ => result.push(input[i] as char),
    }
    i + 1
  }

  fn process_unicode_escape(&self, input: &[u8], i: usize, result: &mut String) -> usize {
    if let Some(c) = parse_unicode_escape(&input[i + 1..i + 5]) {
      result.push(c);
    }
    i + 5
  }

  fn push_utf8_char(&self, input: &[u8], i: usize, end: usize, result: &mut String) -> usize {
    let byte = input[i];
    let char_len = utf8_char_len(byte);

    if i + char_len > end {
      return i + 1;
    }
    self.try_push_utf8_slice(input, i, char_len, result);
    i + char_len
  }

  fn try_push_utf8_slice(&self, input: &[u8], i: usize, len: usize, result: &mut String) {
    if let Ok(s) = std::str::from_utf8(&input[i..i + len]) {
      result.push_str(s);
    }
  }

  #[allow(dead_code)]
  fn read_hex_escape(&mut self, input: &[u8]) -> Result<u32, RenderError> {
    self.read_hex_digits(input, 4)
  }

  #[allow(clippy::excessive_nesting)]
  fn read_hex_digits(&mut self, input: &[u8], count: usize) -> Result<u32, RenderError> {
    let mut value = 0u32;
    for _ in 0..count {
      if let Some(d) = self.try_hex_digit(input) {
        value = value * 16 + d;
      } else {
        break;
      }
    }
    Ok(value)
  }

  fn try_hex_digit(&mut self, input: &[u8]) -> Option<u32> {
    let digit = match self.peek(input) {
      Some(c @ b'0'..=b'9') => (c - b'0') as u32,
      Some(c @ b'a'..=b'f') => (c - b'a' + 10) as u32,
      Some(c @ b'A'..=b'F') => (c - b'A' + 10) as u32,
      _ => return None,
    };
    self.advance(input);
    Some(digit)
  }

  fn read_string_array(&mut self, input: &[u8]) -> Result<Vec<String>, RenderError> {
    self.expect_char(input, b'[')?;
    self.skip_whitespace(input);

    let mut result = Vec::new();

    while self.peek(input) != Some(b']') {
      result.push(self.read_string(input)?);
      self.skip_whitespace(input);
      self.try_consume_comma(input);
    }
    self.advance(input);

    Ok(result)
  }

  fn try_consume_comma(&mut self, input: &[u8]) {
    if self.peek(input) == Some(b',') {
      self.advance(input);
      self.skip_whitespace(input);
    }
  }

  fn read_usize(&mut self, input: &[u8]) -> Result<usize, RenderError> {
    let mut value = 0usize;
    let mut found = false;

    while let Some(c @ b'0'..=b'9') = self.peek(input) {
      value = value * 10 + (c - b'0') as usize;
      found = true;
      self.advance(input);
    }

    if !found {
      return Err(RenderError::InvalidJson {
        message: "Expected number".to_string(),
        pos: Some(self.current_pos()),
      });
    }

    Ok(value)
  }

  fn read_bool(&mut self, input: &[u8]) -> Result<bool, RenderError> {
    if input[self.pos..].starts_with(b"true") {
      self.pos += 4;
      self.col += 4;
      Ok(true)
    } else if input[self.pos..].starts_with(b"false") {
      self.pos += 5;
      self.col += 5;
      Ok(false)
    } else {
      Err(RenderError::InvalidJson {
        message: "Expected boolean".to_string(),
        pos: Some(self.current_pos()),
      })
    }
  }

  fn skip_value(&mut self, input: &[u8]) -> Result<(), RenderError> {
    match self.peek(input) {
      Some(b'"') => {
        self.read_string(input)?;
      }
      Some(b'{') => self.skip_object(input)?,
      Some(b'[') => self.skip_array(input)?,
      Some(c) if c.is_ascii_digit() || c == b'-' => self.skip_number(input),
      Some(b't') | Some(b'f') | Some(b'n') => self.skip_keyword(input),
      _ => {}
    }
    Ok(())
  }

  fn skip_object(&mut self, input: &[u8]) -> Result<(), RenderError> {
    self.advance(input);
    let mut depth = 1;
    while depth > 0 {
      depth = self.update_brace_depth(input, depth, b'{', b'}')?;
    }
    Ok(())
  }

  fn skip_array(&mut self, input: &[u8]) -> Result<(), RenderError> {
    self.advance(input);
    let mut depth = 1;
    while depth > 0 {
      depth = self.update_brace_depth(input, depth, b'[', b']')?;
    }
    Ok(())
  }

  fn update_brace_depth(
    &mut self,
    input: &[u8],
    depth: usize,
    open: u8,
    close: u8,
  ) -> Result<usize, RenderError> {
    match self.peek(input) {
      Some(c) if c == open => {
        self.advance(input);
        Ok(depth + 1)
      }
      Some(c) if c == close => {
        self.advance(input);
        Ok(depth - 1)
      }
      Some(b'"') => {
        self.read_string(input)?;
        Ok(depth)
      }
      Some(_) => {
        self.advance(input);
        Ok(depth)
      }
      None => Err(RenderError::UnexpectedEof {
        pos: Some(self.current_pos()),
      }),
    }
  }

  fn skip_number(&mut self, input: &[u8]) {
    while matches!(self.peek(input), Some(c) if c.is_ascii_digit() || c == b'.' || c == b'-' || c == b'e' || c == b'E' || c == b'+')
    {
      self.advance(input);
    }
  }

  fn skip_keyword(&mut self, input: &[u8]) {
    while matches!(self.peek(input), Some(c) if c.is_ascii_alphabetic()) {
      self.advance(input);
    }
  }

  fn skip_whitespace(&mut self, input: &[u8]) {
    while self.try_advance_whitespace(input) {}
  }

  fn try_advance_whitespace(&mut self, input: &[u8]) -> bool {
    let Some(c) = self.peek(input) else {
      return false;
    };
    if !c.is_ascii_whitespace() {
      return false;
    }
    self.advance_whitespace(c);
    true
  }

  /// Check for closing delimiter and advance past it.
  fn at_close(&mut self, input: &[u8], delim: u8) -> bool {
    if self.peek(input) == Some(delim) {
      self.advance(input);
      return true;
    }
    false
  }

  /// Skip comma and whitespace if present.
  fn skip_comma(&mut self, input: &[u8]) {
    if self.peek(input) == Some(b',') {
      self.advance(input);
      self.skip_whitespace(input);
    }
  }

  fn advance_whitespace(&mut self, c: u8) {
    if c == b'\n' {
      self.line += 1;
      self.col = 1;
    } else {
      self.col += 1;
    }
    self.pos += 1;
  }

  fn peek(&self, input: &[u8]) -> Option<u8> {
    input.get(self.pos).copied()
  }

  fn advance(&mut self, input: &[u8]) {
    if self.pos >= input.len() {
      return;
    }
    if input[self.pos] == b'\n' {
      self.line += 1;
      self.col = 1;
    } else {
      self.col += 1;
    }
    self.pos += 1;
  }

  fn expect_char(&mut self, input: &[u8], expected: u8) -> Result<(), RenderError> {
    match self.peek(input) {
      Some(c) if c == expected => {
        self.advance(input);
        Ok(())
      }
      Some(c) => Err(RenderError::UnexpectedToken {
        expected: format!("'{}'", expected as char),
        found: format!("'{}'", c as char),
        pos: Some(self.current_pos()),
      }),
      None => Err(RenderError::UnexpectedEof {
        pos: Some(self.current_pos()),
      }),
    }
  }

  fn current_pos(&self) -> SourcePosition {
    SourcePosition {
      line: self.line,
      column: self.col,
      offset: self.pos,
    }
  }

  fn parse_alignment(s: &str) -> Alignment {
    match s {
      "Left" => Alignment::Left,
      "Center" => Alignment::Center,
      "Right" => Alignment::Right,
      _ => Alignment::None,
    }
  }

  fn parse_ref_type(&self, s: Option<&str>) -> ReferenceType {
    match s {
      Some("Full") => ReferenceType::Full,
      Some("Collapsed") => ReferenceType::Collapsed,
      Some("Shortcut") => ReferenceType::Shortcut,
      _ => ReferenceType::Full,
    }
  }

  fn parse_marker(&self, s: Option<&str>) -> ListMarker {
    match s {
      Some(s) if s.contains("Bullet") => self.parse_bullet_marker(s),
      Some(s) if s.contains("Ordered") => ListMarker::Ordered(b'.'),
      _ => ListMarker::Bullet('-'),
    }
  }

  fn parse_bullet_marker(&self, s: &str) -> ListMarker {
    if s.contains('-') {
      ListMarker::Bullet('-')
    } else if s.contains('*') {
      ListMarker::Bullet('*')
    } else if s.contains('+') {
      ListMarker::Bullet('+')
    } else {
      ListMarker::Bullet('-')
    }
  }

  fn parse_doc_style(&self, s: Option<&str>) -> DocStyle {
    match s {
      Some("JSDoc") => DocStyle::JSDoc,
      Some("JavaDoc") => DocStyle::JavaDoc,
      Some("PyDoc") => DocStyle::PyDoc,
      Some("PyDocGoogle") | Some("PyDoc (Google)") => DocStyle::PyDocGoogle,
      Some("PyDocNumpy") | Some("PyDoc (NumPy)") => DocStyle::PyDocNumpy,
      _ => DocStyle::JSDoc,
    }
  }

  fn parse_frontmatter_format(&self, s: Option<&str>) -> FrontmatterFormat {
    match s {
      Some("Yaml") => FrontmatterFormat::Yaml,
      Some("Toml") => FrontmatterFormat::Toml,
      Some("Json") => FrontmatterFormat::Json,
      _ => FrontmatterFormat::Yaml,
    }
  }

  fn parse_alert_type(&self, s: Option<&str>) -> AlertType {
    match s {
      Some("NOTE") | Some("note") => AlertType::Note,
      Some("TIP") | Some("tip") => AlertType::Tip,
      Some("IMPORTANT") | Some("important") => AlertType::Important,
      Some("WARNING") | Some("warning") => AlertType::Warning,
      Some("CAUTION") | Some("caution") => AlertType::Caution,
      _ => AlertType::Note,
    }
  }
}

impl Default for JsonReader {
  fn default() -> Self {
    Self::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_read_simple_document() {
    let json = r#"{
      "source_path": "test.md",
      "doc_type": "Markdown",
      "metadata": {"total_lines": 10, "total_nodes": 5},
      "nodes": []
    }"#;

    let mut reader = JsonReader::new();
    let doc = reader.read(json).unwrap();

    assert_eq!(doc.source_path, "test.md");
    assert_eq!(doc.doc_type, DocumentType::Markdown);
    assert_eq!(doc.metadata.total_lines, 10);
    assert_eq!(doc.metadata.total_nodes, 5);
    assert!(doc.nodes.is_empty());
  }

  #[test]
  fn test_read_document_with_nodes() {
    let json = r#"{
      "source_path": "test.md",
      "doc_type": "Markdown",
      "metadata": {},
      "nodes": [
        {
          "kind": {"type": "Paragraph"},
          "span": {"start": 0, "end": 10, "line": 1, "column": 1},
          "children": [
            {
              "kind": {"type": "Text", "content": "Hello"},
              "span": {"start": 0, "end": 5, "line": 1, "column": 1}
            }
          ]
        }
      ]
    }"#;

    let mut reader = JsonReader::new();
    let doc = reader.read(json).unwrap();

    assert_eq!(doc.nodes.len(), 1);
    assert!(matches!(doc.nodes[0].kind, NodeKind::Paragraph));
    assert_eq!(doc.nodes[0].children.len(), 1);
  }

  #[test]
  fn test_read_escaped_strings() {
    let json = r#"{
      "source_path": "test\nwith\nnewlines",
      "doc_type": "Markdown",
      "metadata": {},
      "nodes": []
    }"#;

    let mut reader = JsonReader::new();
    let doc = reader.read(json).unwrap();

    assert!(doc.source_path.contains('\n'));
  }

  #[test]
  fn test_read_utf8_emoji() {
    // Test that UTF-8 multi-byte characters (like emojis) are handled correctly
    let json = r#"{
      "source_path": "test.md",
      "doc_type": "Markdown",
      "metadata": {},
      "nodes": [
        {
          "kind": {"type": "Text", "content": "✅ Check ✓ 日本語 🎉"},
          "span": {"start": 0, "end": 10, "line": 1, "column": 1}
        }
      ]
    }"#;

    let mut reader = JsonReader::new();
    let doc = reader.read(json).unwrap();

    if let NodeKind::Text { content } = &doc.nodes[0].kind {
      assert!(content.contains("✅"));
      assert!(content.contains("✓"));
      assert!(content.contains("日本語"));
      assert!(content.contains("🎉"));
    } else {
      panic!("Expected Text node");
    }
  }
}
