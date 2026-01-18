//! HTML writer for AST documents.
//!
//! Renders AST nodes to semantic HTML wrapped in pisac containers.
//! Supports different Markdown flavors (CommonMark, GFM, Glagolica).

use super::escape::{escape_attr_into, escape_into};
use crate::ast::*;
use crate::cli::Args;
use crate::flavor::Flavor;

/// HTML writer with pre-allocated buffer.
pub struct HtmlWriter<'a> {
  out: String,
  pretty: bool,
  depth: usize,
  args: &'a Args,
}

impl<'a> HtmlWriter<'a> {
  /// Create a new HTML writer with pretty printing.
  pub fn new(args: &'a Args) -> Self {
    Self {
      out: String::with_capacity(16384),
      pretty: args.pretty,
      depth: 0,
      args,
    }
  }

  /// Create a new minified HTML writer.
  pub fn new_minified(args: &'a Args) -> Self {
    Self {
      out: String::with_capacity(8192),
      pretty: false,
      depth: 0,
      args,
    }
  }

  /// Get the current flavor.
  #[inline]
  fn flavor(&self) -> Flavor {
    self.args.flavor
  }

  /// Render document to HTML string.
  pub fn render(mut self, doc: &Document) -> String {
    self.write_wrapper_open(doc);
    self.render_nodes(&doc.nodes);
    self.write_wrapper_close();
    self.out
  }

  /// Write opening wrapper div with metadata.
  fn write_wrapper_open(&mut self, doc: &Document) {
    self.out.push_str("<div class=\"");
    self.out.push_str(&self.args.class_prefix);
    self.out.push_str("\" data-filepath=\"");
    escape_attr_into(&mut self.out, &doc.source_path);
    self.out.push('"');

    // Add document type
    self.out.push_str(" data-type=\"");
    self.out.push_str(doc.doc_type.css_class());
    self.out.push('"');

    // Add metadata
    if let Some(title) = &doc.metadata.title {
      self.out.push_str(" data-title=\"");
      escape_attr_into(&mut self.out, title);
      self.out.push('"');
    }

    self.out.push_str(" data-lines=\"");
    self.write_usize(doc.metadata.total_lines);
    self.out.push('"');

    self.out.push_str(" data-nodes=\"");
    self.write_usize(doc.metadata.total_nodes);
    self.out.push('"');

    self.out.push('>');
    self.nl();
    self.depth += 1;
  }

  /// Write closing wrapper div.
  fn write_wrapper_close(&mut self) {
    self.depth -= 1;
    self.nl();
    self.out.push_str("</div>");
  }

  /// Render a list of nodes.
  fn render_nodes(&mut self, nodes: &[Node]) {
    for node in nodes {
      self.render_node(node);
    }
  }

  /// Render a single node to HTML.
  fn render_node(&mut self, node: &Node) {
    match &node.kind {
      NodeKind::Document => {
        self.render_nodes(&node.children);
      }

      NodeKind::Heading { level, id } => {
        self.render_heading(*level, id.as_deref(), &node.children);
      }

      NodeKind::Paragraph => {
        self.indent();
        self.out.push_str("<p>");
        self.render_inline_children(&node.children);
        self.out.push_str("</p>");
        self.nl();
      }

      NodeKind::BlockQuote => {
        self.render_blockquote(&node.children);
      }

      NodeKind::Alert { alert_type } => {
        self.render_alert(alert_type, &node.children);
      }

      NodeKind::CodeBlock { language, .. } | NodeKind::FencedCodeBlock { language, .. } => {
        self.indent();
        self.out.push_str("<pre>");
        self.out.push_str("<code");
        self.write_optional_lang_class(language);
        self.out.push('>');
        self.render_code_content(&node.children);
        self.out.push_str("</code></pre>");
        self.nl();
      }

      NodeKind::CodeBlockExt {
        language,
        highlight,
        plusdiff,
        minusdiff,
        linenumbers,
      } => {
        self.render_code_block_ext(
          language,
          highlight,
          plusdiff,
          minusdiff,
          *linenumbers,
          &node.children,
        );
      }

      NodeKind::IndentedCodeBlock => {
        self.indent();
        self.out.push_str("<pre><code>");
        self.render_code_content(&node.children);
        self.out.push_str("</code></pre>");
        self.nl();
      }

      NodeKind::HtmlBlock { .. } => {
        self.render_html_block(&node.children);
      }

      NodeKind::ThematicBreak => {
        self.indent();
        self.out.push_str("<hr>");
        self.nl();
      }

      NodeKind::List { ordered, start, .. } => {
        self.render_list(*ordered, start, &node.children);
      }

      NodeKind::ListItem { checked, .. } => {
        self.indent();
        self.out.push_str("<li>");
        self.render_task_checkbox(*checked);
        self.render_list_item_content(&node.children);
        self.out.push_str("</li>");
        self.nl();
      }

      NodeKind::Table => {
        self.render_table_wrapper("table", &node.children);
      }

      NodeKind::TableHead => {
        self.render_table_wrapper("thead", &node.children);
      }

      NodeKind::TableBody => {
        self.render_table_wrapper("tbody", &node.children);
      }

      NodeKind::TableRow => {
        self.render_table_wrapper("tr", &node.children);
      }

      NodeKind::TableCell {
        alignment,
        is_header,
      } => {
        self.render_table_cell(*alignment, *is_header, &node.children);
      }

      NodeKind::Text { content } => {
        escape_into(&mut self.out, content);
      }

      NodeKind::Emphasis => {
        self.out.push_str("<em>");
        self.render_inline_children(&node.children);
        self.out.push_str("</em>");
      }

      NodeKind::Strong => {
        self.out.push_str("<strong>");
        self.render_inline_children(&node.children);
        self.out.push_str("</strong>");
      }

      NodeKind::Strikethrough => {
        self.render_strikethrough(&node.children);
      }

      NodeKind::Code { content } | NodeKind::CodeSpan { content } => {
        self.out.push_str("<code>");
        escape_into(&mut self.out, content);
        self.out.push_str("</code>");
      }

      NodeKind::Link { url, title, .. } => {
        self.out.push_str("<a href=\"");
        escape_attr_into(&mut self.out, url);
        self.out.push('"');
        self.write_optional_title_attr(title);
        self.out.push('>');
        self.render_inline_children(&node.children);
        self.out.push_str("</a>");
      }

      NodeKind::Image { url, alt, title } => {
        self.out.push_str("<img src=\"");
        escape_attr_into(&mut self.out, url);
        self.out.push_str("\" alt=\"");
        escape_attr_into(&mut self.out, alt);
        self.out.push('"');
        self.write_optional_title_attr(title);
        self.out.push('>');
      }

      NodeKind::AutoLink { url } | NodeKind::AutoUrl { url } => {
        self.render_autolink(url);
      }

      NodeKind::HardBreak => {
        self.render_hard_break();
      }

      NodeKind::SoftBreak => {
        self.render_soft_break();
      }

      NodeKind::HtmlInline { content } => {
        // Pass through raw HTML
        self.out.push_str(content);
      }

      NodeKind::MathInline { content } => {
        self.out.push_str("<span class=\"math math-inline\">\\(");
        escape_into(&mut self.out, content);
        self.out.push_str("\\)</span>");
      }

      NodeKind::MathBlock { content } => {
        self.indent();
        self.out.push_str("<div class=\"math math-block\">\\[");
        escape_into(&mut self.out, content);
        self.out.push_str("\\]</div>");
        self.nl();
      }

      NodeKind::Frontmatter { format, content } => {
        self.indent();
        self.out.push_str("<script type=\"application/");
        self.out.push_str(match format {
          FrontmatterFormat::Yaml => "yaml",
          FrontmatterFormat::Toml => "toml",
          FrontmatterFormat::Json => "json",
        });
        self.out.push_str("\" class=\"frontmatter\">");
        escape_into(&mut self.out, content);
        self.out.push_str("</script>");
        self.nl();
      }

      NodeKind::FootnoteReference { label } => {
        self
          .out
          .push_str("<sup class=\"footnote-ref\"><a href=\"#fn-");
        escape_attr_into(&mut self.out, label);
        self.out.push_str("\" id=\"fnref-");
        escape_attr_into(&mut self.out, label);
        self.out.push_str("\">[");
        escape_into(&mut self.out, label);
        self.out.push_str("]</a></sup>");
      }

      NodeKind::FootnoteDefinition { label } | NodeKind::Footnote { label } => {
        self.indent();
        self.out.push_str("<div class=\"footnote\" id=\"fn-");
        escape_attr_into(&mut self.out, label);
        self.out.push_str("\">");
        self.nl();
        self.depth += 1;
        self.render_nodes(&node.children);
        self.out.push_str("<a href=\"#fnref-");
        escape_attr_into(&mut self.out, label);
        self.out.push_str("\" class=\"footnote-backref\">↩</a>");
        self.depth -= 1;
        self.nl();
        self.indent();
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DefinitionList => {
        self.indent();
        self.out.push_str("<dl>");
        self.nl();
        self.depth += 1;
        self.render_nodes(&node.children);
        self.depth -= 1;
        self.indent();
        self.out.push_str("</dl>");
        self.nl();
      }

      NodeKind::DefinitionTerm => {
        self.indent();
        self.out.push_str("<dt>");
        self.render_inline_children(&node.children);
        self.out.push_str("</dt>");
        self.nl();
      }

      NodeKind::DefinitionDescription => {
        self.indent();
        self.out.push_str("<dd>");
        self.render_inline_children(&node.children);
        self.out.push_str("</dd>");
        self.nl();
      }

      NodeKind::Emoji { shortcode } => {
        self.out.push_str("<span class=\"emoji\" data-emoji=\":");
        escape_attr_into(&mut self.out, shortcode);
        self.out.push_str(":\">:");
        escape_into(&mut self.out, shortcode);
        self.out.push_str(":</span>");
      }

      NodeKind::Mention { username } => {
        self
          .out
          .push_str("<a class=\"mention\" href=\"https://github.com/");
        escape_attr_into(&mut self.out, username);
        self.out.push_str("\">@");
        escape_into(&mut self.out, username);
        self.out.push_str("</a>");
      }

      NodeKind::IssueReference { number } => {
        self.out.push_str("<a class=\"issue-ref\" href=\"#");
        self.write_usize(*number as usize);
        self.out.push_str("\">#");
        self.write_usize(*number as usize);
        self.out.push_str("</a>");
      }

      NodeKind::TaskListMarker { checked } => {
        self.render_task_list_marker(*checked);
      }

      NodeKind::Steps => {
        self.render_steps(&node.children);
      }

      NodeKind::Step => {
        self.render_step(&node.children);
      }

      NodeKind::Toc => {
        self.render_toc();
      }

      NodeKind::Tabs { names } => {
        self.render_tabs(names, &node.children);
      }

      // Documentation comment nodes
      NodeKind::DocComment { style } => {
        self.indent();
        self.out.push_str("<div class=\"doc-comment doc-");
        self.out.push_str(match style {
          DocStyle::JSDoc => "jsdoc",
          DocStyle::JavaDoc => "javadoc",
          DocStyle::PyDoc => "pydoc",
          DocStyle::PyDocGoogle => "pydoc-google",
          DocStyle::PyDocNumpy => "pydoc-numpy",
        });
        self.out.push_str("\">");
        self.nl();
        self.depth += 1;
        self.render_nodes(&node.children);
        self.depth -= 1;
        self.indent();
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocDescription { content } => {
        self.indent();
        self.out.push_str("<p class=\"doc-description\">");
        escape_into(&mut self.out, content);
        self.out.push_str("</p>");
        self.nl();
      }

      NodeKind::DocParam {
        name,
        param_type,
        description,
      } => {
        self.indent();
        self.out.push_str("<div class=\"doc-param\">");
        self.out.push_str("<span class=\"param-name\">");
        escape_into(&mut self.out, name);
        self.out.push_str("</span>");
        self.write_opt_type_span("param-type", param_type.as_ref());
        self.write_opt_desc(description.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocReturn {
        return_type,
        description,
      } => {
        self.indent();
        self.out.push_str("<div class=\"doc-return\">");
        self
          .out
          .push_str("<span class=\"return-label\">Returns</span>");
        self.write_opt_type_span("return-type", return_type.as_ref());
        self.write_opt_desc(description.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocThrows {
        exception_type,
        description,
      } => {
        self.indent();
        self.out.push_str("<div class=\"doc-throws\">");
        self
          .out
          .push_str("<span class=\"throws-label\">Throws</span> ");
        self.out.push_str("<span class=\"exception-type\">");
        escape_into(&mut self.out, exception_type);
        self.out.push_str("</span>");
        self.write_opt_desc(description.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocExample { content } => {
        self.indent();
        self.out.push_str("<div class=\"doc-example\">");
        self.out.push_str("<pre><code>");
        escape_into(&mut self.out, content);
        self.out.push_str("</code></pre></div>");
        self.nl();
      }

      NodeKind::DocSee { reference } => {
        self.indent();
        self.out.push_str("<div class=\"doc-see\">See: ");
        escape_into(&mut self.out, reference);
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocDeprecated { message } => {
        self.indent();
        self
          .out
          .push_str("<div class=\"doc-deprecated\">Deprecated");
        self.write_opt_content_prefixed(": ", message.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocSince { version } => {
        self.indent();
        self.out.push_str("<div class=\"doc-since\">Since: ");
        escape_into(&mut self.out, version);
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocAuthor { name } => {
        self.indent();
        self.out.push_str("<div class=\"doc-author\">Author: ");
        escape_into(&mut self.out, name);
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocVersion { version } => {
        self.indent();
        self.out.push_str("<div class=\"doc-version\">Version: ");
        escape_into(&mut self.out, version);
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocTag { name, content } => {
        self.indent();
        self.out.push_str("<div class=\"doc-tag doc-tag-");
        escape_attr_into(&mut self.out, name);
        self.out.push_str("\">");
        self.out.push('@');
        escape_into(&mut self.out, name);
        self.write_opt_content_prefixed(" ", content.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocType { type_expr } => {
        self.indent();
        self.out.push_str("<div class=\"doc-type\">Type: <code>");
        escape_into(&mut self.out, type_expr);
        self.out.push_str("</code></div>");
        self.nl();
      }

      NodeKind::DocProperty {
        name,
        prop_type,
        description,
      } => {
        self.indent();
        self.out.push_str("<div class=\"doc-property\">");
        self.out.push_str("<span class=\"prop-name\">");
        escape_into(&mut self.out, name);
        self.out.push_str("</span>");
        self.write_opt_type_span("prop-type", prop_type.as_ref());
        self.write_opt_desc(description.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      NodeKind::DocCallback { name } => {
        self.indent();
        self
          .out
          .push_str("<div class=\"doc-callback\">Callback: <code>");
        escape_into(&mut self.out, name);
        self.out.push_str("</code></div>");
        self.nl();
      }

      NodeKind::DocTypedef { name, type_expr } => {
        self.indent();
        self
          .out
          .push_str("<div class=\"doc-typedef\">Typedef: <code>");
        escape_into(&mut self.out, name);
        self.out.push_str("</code>");
        self.write_opt_typedef_type(type_expr.as_ref());
        self.out.push_str("</div>");
        self.nl();
      }

      // Reference nodes (usually handled during link resolution)
      NodeKind::LinkReference { label, .. } => {
        self.out.push('[');
        escape_into(&mut self.out, label);
        self.out.push(']');
      }

      NodeKind::LinkDefinition { .. } => {
        // Link definitions are not rendered (metadata only)
      }
    }
  }

  /// Render inline children without block-level wrapping.
  fn render_inline_children(&mut self, children: &[Node]) {
    for child in children {
      self.render_node(child);
    }
  }

  /// Render code block content (text nodes only).
  fn render_code_content(&mut self, children: &[Node]) {
    for child in children {
      self.try_escape_text_node(child);
    }
  }

  fn try_escape_text_node(&mut self, node: &Node) {
    if let NodeKind::Text { content } = &node.kind {
      escape_into(&mut self.out, content);
    }
  }

  // === Render helpers (extracted from render_node) ===

  fn render_heading(&mut self, level: u8, id: Option<&str>, children: &[Node]) {
    self.indent();
    self.out.push_str("<h");
    self.out.push((b'0' + level) as char);
    self.write_optional_id_attr(id);
    self.out.push('>');
    self.render_inline_children(children);
    self.out.push_str("</h");
    self.out.push((b'0' + level) as char);
    self.out.push('>');
    self.nl();
  }

  fn write_optional_id_attr(&mut self, id: Option<&str>) {
    if let Some(id) = id {
      self.out.push_str(" id=\"");
      escape_attr_into(&mut self.out, id);
      self.out.push('"');
    }
  }

  fn write_optional_title_attr(&mut self, title: &Option<String>) {
    if let Some(t) = title {
      self.out.push_str(" title=\"");
      escape_attr_into(&mut self.out, t);
      self.out.push('"');
    }
  }

  fn render_alert(&mut self, alert_type: &AlertType, children: &[Node]) {
    if self.flavor().supports_alerts() {
      self.render_alert_div(alert_type, children);
    } else {
      self.render_blockquote(children);
    }
  }

  fn render_alert_div(&mut self, alert_type: &AlertType, children: &[Node]) {
    self.indent();
    self.out.push_str("<div class=\"alert alert-");
    self.out.push_str(&alert_type.to_string());
    self.out.push_str("\" role=\"alert\">");
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str("</div>");
    self.nl();
  }

  fn render_blockquote(&mut self, children: &[Node]) {
    self.indent();
    self.out.push_str("<blockquote>");
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str("</blockquote>");
    self.nl();
  }

  fn write_optional_lang_class(&mut self, language: &Option<String>) {
    if let Some(lang) = language {
      self.out.push_str(" class=\"language-");
      escape_attr_into(&mut self.out, lang);
      self.out.push('"');
    }
  }

  fn render_list(&mut self, ordered: bool, start: &Option<u32>, children: &[Node]) {
    self.indent();
    if ordered {
      self.render_ol_open(start);
    } else {
      self.out.push_str("<ul>");
    }
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str(if ordered { "</ol>" } else { "</ul>" });
    self.nl();
  }

  fn render_ol_open(&mut self, start: &Option<u32>) {
    self.out.push_str("<ol");
    self.write_start_attr(start);
    self.out.push('>');
  }

  fn write_start_attr(&mut self, start: &Option<u32>) {
    let Some(s) = start else { return };
    if *s == 1 {
      return;
    }
    self.out.push_str(" start=\"");
    self.write_usize(*s as usize);
    self.out.push('"');
  }

  fn render_task_checkbox(&mut self, checked: Option<bool>) {
    let Some(c) = checked else { return };
    if self.flavor().supports_task_lists() {
      self.write_checkbox_input(c);
    } else {
      self.write_checkbox_text(c);
    }
  }

  fn write_checkbox_input(&mut self, checked: bool) {
    self.out.push_str("<input type=\"checkbox\" disabled");
    if checked {
      self.out.push_str(" checked");
    }
    self.out.push_str("> ");
  }

  fn write_checkbox_text(&mut self, checked: bool) {
    if checked {
      self.out.push_str("[x] ");
    } else {
      self.out.push_str("[ ] ");
    }
  }

  fn render_list_item_content(&mut self, children: &[Node]) {
    if self.try_render_single_para_inline(children) {
      return;
    }
    if children.len() == 1 {
      self.render_nodes(children);
    } else {
      self.nl();
      self.depth += 1;
      self.render_nodes(children);
      self.depth -= 1;
      self.indent();
    }
  }

  fn try_render_single_para_inline(&mut self, children: &[Node]) -> bool {
    if children.len() != 1 {
      return false;
    }
    if let NodeKind::Paragraph = &children[0].kind {
      self.render_inline_children(&children[0].children);
      return true;
    }
    false
  }

  #[allow(clippy::too_many_arguments)]
  fn render_code_block_ext(
    &mut self,
    language: &Option<String>,
    highlight: &Option<String>,
    plusdiff: &Option<String>,
    minusdiff: &Option<String>,
    linenumbers: bool,
    children: &[Node],
  ) {
    self.indent();
    self.out.push_str("<pre");
    self.write_linenumbers_class(linenumbers);
    self.write_highlight_attr(highlight);
    self.write_diff_attrs(plusdiff, minusdiff);
    self.out.push_str("><code");
    self.write_optional_lang_class(language);
    self.out.push('>');
    self.render_code_content(children);
    self.out.push_str("</code></pre>");
    self.nl();
  }

  fn write_linenumbers_class(&mut self, linenumbers: bool) {
    if linenumbers && self.flavor().supports_linenumbers() {
      self.out.push_str(" class=\"line-numbers\"");
    }
  }

  fn write_highlight_attr(&mut self, highlight: &Option<String>) {
    if !self.flavor().supports_code_highlighting() {
      return;
    }
    if let Some(h) = highlight {
      self.out.push_str(" data-line=\"");
      escape_attr_into(&mut self.out, h);
      self.out.push('"');
    }
  }

  fn write_diff_attrs(&mut self, plusdiff: &Option<String>, minusdiff: &Option<String>) {
    if !self.flavor().supports_code_diffs() {
      return;
    }
    if let Some(plus) = plusdiff {
      self.out.push_str(" data-line-add=\"");
      escape_attr_into(&mut self.out, plus);
      self.out.push('"');
    }
    if let Some(minus) = minusdiff {
      self.out.push_str(" data-line-remove=\"");
      escape_attr_into(&mut self.out, minus);
      self.out.push('"');
    }
  }

  fn render_html_block(&mut self, children: &[Node]) {
    for child in children {
      self.try_render_text_node(child);
    }
  }

  fn try_render_text_node(&mut self, node: &Node) {
    if let NodeKind::Text { content } = &node.kind {
      self.indent();
      self.out.push_str(content);
      self.nl();
    }
  }

  fn render_table_wrapper(&mut self, tag: &str, children: &[Node]) {
    if self.flavor().supports_tables() {
      self.indent();
      self.out.push('<');
      self.out.push_str(tag);
      self.out.push('>');
      self.nl();
      self.depth += 1;
      self.render_nodes(children);
      self.depth -= 1;
      self.indent();
      self.out.push_str("</");
      self.out.push_str(tag);
      self.out.push('>');
      self.nl();
    } else {
      self.render_nodes(children);
    }
  }

  fn render_table_cell(&mut self, alignment: Alignment, is_header: bool, children: &[Node]) {
    if !self.flavor().supports_tables() {
      self.render_inline_children(children);
      return;
    }
    self.indent();
    let tag = if is_header { "th" } else { "td" };
    self.out.push('<');
    self.out.push_str(tag);
    self.write_alignment_style(alignment);
    self.out.push('>');
    self.render_inline_children(children);
    self.out.push_str("</");
    self.out.push_str(tag);
    self.out.push('>');
    self.nl();
  }

  fn write_alignment_style(&mut self, alignment: Alignment) {
    match alignment {
      Alignment::Left => self.out.push_str(" style=\"text-align:left\""),
      Alignment::Center => self.out.push_str(" style=\"text-align:center\""),
      Alignment::Right => self.out.push_str(" style=\"text-align:right\""),
      Alignment::None => {}
    }
  }

  fn render_autolink(&mut self, url: &str) {
    if self.flavor().supports_autolinks() {
      self.out.push_str("<a href=\"");
      escape_attr_into(&mut self.out, url);
      self.out.push_str("\">");
      escape_into(&mut self.out, url);
      self.out.push_str("</a>");
    } else {
      escape_into(&mut self.out, url);
    }
  }

  fn render_strikethrough(&mut self, children: &[Node]) {
    if self.flavor().supports_strikethrough() {
      self.out.push_str("<del>");
      self.render_inline_children(children);
      self.out.push_str("</del>");
    } else {
      self.out.push_str("~~");
      self.render_inline_children(children);
      self.out.push_str("~~");
    }
  }

  fn render_hard_break(&mut self) {
    self.out.push_str("<br>");
    if self.pretty {
      self.out.push('\n');
    }
  }

  fn render_soft_break(&mut self) {
    if self.pretty {
      self.out.push('\n');
    } else {
      self.out.push(' ');
    }
  }

  /// Write optional type span with given class.
  fn write_opt_type_span(&mut self, class: &str, val: Option<&String>) {
    if let Some(v) = val {
      self.out.push_str(" <span class=\"");
      self.out.push_str(class);
      self.out.push_str("\">");
      escape_into(&mut self.out, v);
      self.out.push_str("</span>");
    }
  }

  /// Write optional description with dash prefix.
  fn write_opt_desc(&mut self, val: Option<&String>) {
    if let Some(d) = val {
      self.out.push_str(" - ");
      escape_into(&mut self.out, d);
    }
  }

  /// Write optional content with a prefix.
  fn write_opt_content_prefixed(&mut self, prefix: &str, val: Option<&String>) {
    if let Some(c) = val {
      self.out.push_str(prefix);
      escape_into(&mut self.out, c);
    }
  }

  /// Write optional typedef type expression.
  fn write_opt_typedef_type(&mut self, val: Option<&String>) {
    if let Some(t) = val {
      self.out.push_str(" = <code>");
      escape_into(&mut self.out, t);
      self.out.push_str("</code>");
    }
  }

  fn render_steps(&mut self, children: &[Node]) {
    if self.flavor().supports_steps() {
      self.render_steps_div(children);
    } else {
      self.render_nodes(children);
    }
  }

  fn render_steps_div(&mut self, children: &[Node]) {
    self.indent();
    self.out.push_str("<div class=\"steps\">");
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str("</div>");
    self.nl();
  }

  fn render_step(&mut self, children: &[Node]) {
    self.indent();
    if self.flavor().supports_steps() {
      self.out.push_str("<div class=\"step\">");
    } else {
      self.out.push_str("<div>");
    }
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str("</div>");
    self.nl();
  }

  fn render_task_list_marker(&mut self, checked: bool) {
    if self.flavor().supports_task_lists() {
      self.write_checkbox_input(checked);
    } else {
      self.write_checkbox_text(checked);
    }
  }

  fn render_toc(&mut self) {
    if self.flavor().supports_toc() {
      self.indent();
      self.out.push_str("<nav class=\"toc\" data-toc></nav>");
      self.nl();
    }
  }

  fn render_tabs(&mut self, names: &[String], children: &[Node]) {
    if self.flavor().supports_tabs() {
      self.render_tabs_div(names, children);
    } else {
      self.render_nodes(children);
    }
  }

  fn render_tabs_div(&mut self, names: &[String], children: &[Node]) {
    self.indent();
    self.out.push_str("<div class=\"tabs\" data-tabs=\"");
    self.write_comma_separated_attrs(names);
    self.out.push_str("\">");
    self.nl();
    self.depth += 1;
    self.render_nodes(children);
    self.depth -= 1;
    self.indent();
    self.out.push_str("</div>");
    self.nl();
  }

  fn write_comma_separated_attrs(&mut self, names: &[String]) {
    let mut iter = names.iter();
    let Some(first) = iter.next() else { return };
    escape_attr_into(&mut self.out, first);
    self.write_remaining_names(iter);
  }

  fn write_remaining_names<'b>(&mut self, iter: impl Iterator<Item = &'b String>) {
    for name in iter {
      self.out.push(',');
      escape_attr_into(&mut self.out, name);
    }
  }

  /// Write usize as decimal string directly into buffer.
  #[inline]
  fn write_usize(&mut self, n: usize) {
    if n == 0 {
      self.out.push('0');
      return;
    }

    let mut buf = [0u8; 20];
    let mut i = 20;
    let mut num = n;

    while num > 0 {
      i -= 1;
      buf[i] = b'0' + (num % 10) as u8;
      num /= 10;
    }

    // SAFETY: digits are all ASCII
    self
      .out
      .push_str(unsafe { std::str::from_utf8_unchecked(&buf[i..]) });
  }

  /// Write indentation (if pretty mode).
  #[inline]
  fn indent(&mut self) {
    if !self.pretty {
      return;
    }
    self.write_indent_spaces();
  }

  fn write_indent_spaces(&mut self) {
    let indent = self.depth * 2;
    if indent <= 16 {
      self.out.push_str(&"                "[..indent]);
      return;
    }
    self.write_indent_loop();
  }

  fn write_indent_loop(&mut self) {
    for _ in 0..self.depth {
      self.out.push_str("  ");
    }
  }

  /// Write newline (if pretty mode).
  #[inline]
  fn nl(&mut self) {
    if self.pretty {
      self.out.push('\n');
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn test_args() -> Args {
    Args::default()
  }

  fn simple_doc() -> Document {
    Document {
      source_path: "test.md".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "Hello, world!".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata {
        title: Some("Test".to_string()),
        description: None,
        total_lines: 1,
        total_nodes: 2,
      },
    }
  }

  #[test]
  fn test_render_simple_paragraph() {
    let args = test_args();
    let doc = simple_doc();
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<div class=\"pisac\""));
    assert!(html.contains("data-filepath=\"test.md\""));
    assert!(html.contains("<p>Hello, world!</p>"));
    assert!(html.contains("</div>"));
  }

  #[test]
  fn test_render_heading() {
    let args = test_args();
    let doc = Document {
      source_path: "test.md".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Heading {
          level: 1,
          id: Some("intro".to_string()),
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "Introduction".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<h1 id=\"intro\">Introduction</h1>"));
  }

  #[test]
  fn test_render_emphasis() {
    let args = test_args();
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Emphasis,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "emphasized".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<em>emphasized</em>"));
  }

  #[test]
  fn test_render_link() {
    let args = test_args();
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Link {
            url: "https://example.com".to_string(),
            title: Some("Example".to_string()),
            ref_type: ReferenceType::Full,
          },
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "click here".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<a href=\"https://example.com\" title=\"Example\">click here</a>"));
  }

  #[test]
  fn test_render_code_block() {
    let args = test_args();
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::FencedCodeBlock {
          language: Some("rust".to_string()),
          info: None,
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "fn main() {}".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<pre><code class=\"language-rust\">fn main() {}</code></pre>"));
  }

  #[test]
  fn test_render_minified() {
    let mut args = test_args();
    args.minify = true;
    args.pretty = false;
    let doc = simple_doc();
    let html = HtmlWriter::new_minified(&args).render(&doc);

    // Minified output should not contain unnecessary newlines
    assert!(!html.contains("\n\n"));
  }

  #[test]
  fn test_escape_in_text() {
    let args = test_args();
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "<script>alert('xss')</script>".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("<script>alert"));
  }

  // === Flavor-specific tests ===

  fn args_with_flavor(flavor: Flavor) -> Args {
    Args {
      flavor,
      ..Args::default()
    }
  }

  #[test]
  fn test_alert_glagolica_flavor() {
    let args = args_with_flavor(Flavor::Glagolica);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Alert {
          alert_type: crate::ast::AlertType::Note,
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Paragraph,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "This is a note".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<div class=\"alert alert-note\""));
    assert!(html.contains("role=\"alert\""));
  }

  #[test]
  fn test_alert_gfm_flavor_fallback() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Alert {
          alert_type: crate::ast::AlertType::Note,
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Paragraph,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "This is a note".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // GFM flavor should fall back to blockquote
    assert!(html.contains("<blockquote>"));
    assert!(!html.contains("alert-note"));
  }

  #[test]
  fn test_strikethrough_gfm_flavor() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Strikethrough,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "deleted".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<del>deleted</del>"));
  }

  #[test]
  fn test_strikethrough_commonmark_fallback() {
    let args = args_with_flavor(Flavor::CommonMark);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Strikethrough,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "deleted".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // CommonMark should render as plain text with ~~
    assert!(html.contains("~~deleted~~"));
    assert!(!html.contains("<del>"));
  }

  #[test]
  fn test_table_gfm_flavor() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Table,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::TableHead,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::TableRow,
            Span::empty(),
            vec![Node::with_children(
              NodeKind::TableCell {
                alignment: crate::ast::Alignment::None,
                is_header: true,
              },
              Span::empty(),
              vec![Node::new(
                NodeKind::Text {
                  content: "Header".to_string(),
                },
                Span::empty(),
              )],
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<table>"));
    assert!(html.contains("<thead>"));
    assert!(html.contains("<th>Header</th>"));
  }

  #[test]
  fn test_table_commonmark_flavor() {
    let args = args_with_flavor(Flavor::CommonMark);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Table,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::TableHead,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::TableRow,
            Span::empty(),
            vec![Node::with_children(
              NodeKind::TableCell {
                alignment: crate::ast::Alignment::None,
                is_header: true,
              },
              Span::empty(),
              vec![Node::new(
                NodeKind::Text {
                  content: "Header".to_string(),
                },
                Span::empty(),
              )],
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // CommonMark should not render table elements
    assert!(!html.contains("<table>"));
    assert!(!html.contains("<thead>"));
    // But should still render the content
    assert!(html.contains("Header"));
  }

  #[test]
  fn test_steps_glagolica_flavor() {
    let args = args_with_flavor(Flavor::Glagolica);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Steps,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Step,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Step 1".to_string(),
              },
              Span::empty(),
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<div class=\"steps\">"));
    assert!(html.contains("<div class=\"step\">"));
  }

  #[test]
  fn test_steps_gfm_fallback() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Steps,
        Span::empty(),
        vec![Node::with_children(
          NodeKind::Step,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Step 1".to_string(),
              },
              Span::empty(),
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // GFM should not render steps-specific classes
    assert!(!html.contains("class=\"steps\""));
    // But content should still be rendered
    assert!(html.contains("Step 1"));
  }

  #[test]
  fn test_toc_glagolica_flavor() {
    let args = args_with_flavor(Flavor::Glagolica);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::new(NodeKind::Toc, Span::empty())],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<nav class=\"toc\""));
    assert!(html.contains("data-toc"));
  }

  #[test]
  fn test_toc_commonmark_flavor() {
    let args = args_with_flavor(Flavor::CommonMark);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::new(NodeKind::Toc, Span::empty())],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // CommonMark should not render TOC
    assert!(!html.contains("<nav"));
    assert!(!html.contains("data-toc"));
  }

  #[test]
  fn test_tabs_glagolica_flavor() {
    let args = args_with_flavor(Flavor::Glagolica);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Tabs {
          names: vec!["JavaScript".to_string(), "Python".to_string()],
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::FencedCodeBlock {
            language: Some("js".to_string()),
            info: None,
          },
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "console.log('Hello');".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<div class=\"tabs\""));
    assert!(html.contains("data-tabs=\"JavaScript,Python\""));
  }

  #[test]
  fn test_tabs_gfm_fallback() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Tabs {
          names: vec!["JavaScript".to_string(), "Python".to_string()],
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::FencedCodeBlock {
            language: Some("js".to_string()),
            info: None,
          },
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "console.log('Hello');".to_string(),
            },
            Span::empty(),
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // GFM should not render tabs wrapper
    assert!(!html.contains("class=\"tabs\""));
    // But code block content should still be rendered
    assert!(html.contains("console.log"));
  }

  #[test]
  fn test_code_block_ext_glagolica() {
    let args = args_with_flavor(Flavor::Glagolica);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::CodeBlockExt {
          language: Some("rust".to_string()),
          highlight: Some("3,5-7".to_string()),
          plusdiff: Some("5".to_string()),
          minusdiff: Some("4".to_string()),
          linenumbers: true,
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "fn main() {}".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("class=\"line-numbers\""));
    assert!(html.contains("data-line=\"3,5-7\""));
    assert!(html.contains("data-line-add=\"5\""));
    assert!(html.contains("data-line-remove=\"4\""));
  }

  #[test]
  fn test_code_block_ext_gfm_no_extras() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::CodeBlockExt {
          language: Some("rust".to_string()),
          highlight: Some("3,5-7".to_string()),
          plusdiff: Some("5".to_string()),
          minusdiff: Some("4".to_string()),
          linenumbers: true,
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "fn main() {}".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // GFM should not render extended code block attributes
    assert!(!html.contains("line-numbers"));
    assert!(!html.contains("data-line=\"")); // highlighting
    assert!(!html.contains("data-line-add")); // plusdiff
    assert!(!html.contains("data-line-remove")); // minusdiff
                                                 // But code content should still be rendered
    assert!(html.contains("fn main() {}"));
  }

  #[test]
  fn test_task_list_gfm_flavor() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::List {
          ordered: false,
          start: None,
          tight: true,
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::ListItem {
            marker: crate::ast::ListMarker::Bullet('-'),
            checked: Some(true),
          },
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Done task".to_string(),
              },
              Span::empty(),
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<input type=\"checkbox\" disabled checked>"));
  }

  #[test]
  fn test_task_list_commonmark_fallback() {
    let args = args_with_flavor(Flavor::CommonMark);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::List {
          ordered: false,
          start: None,
          tight: true,
        },
        Span::empty(),
        vec![Node::with_children(
          NodeKind::ListItem {
            marker: crate::ast::ListMarker::Bullet('-'),
            checked: Some(true),
          },
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Done task".to_string(),
              },
              Span::empty(),
            )],
          )],
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // CommonMark should render as plain text
    assert!(!html.contains("<input"));
    assert!(html.contains("[x]"));
  }

  #[test]
  fn test_autolink_gfm_flavor() {
    let args = args_with_flavor(Flavor::Gfm);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::AutoUrl {
            url: "https://example.com".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    assert!(html.contains("<a href=\"https://example.com\">"));
  }

  #[test]
  fn test_autolink_commonmark_fallback() {
    let args = args_with_flavor(Flavor::CommonMark);
    let doc = Document {
      source_path: "".to_string(),
      doc_type: DocumentType::Markdown,
      nodes: vec![Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::AutoUrl {
            url: "https://example.com".to_string(),
          },
          Span::empty(),
        )],
      )],
      metadata: DocumentMetadata::default(),
    };
    let html = HtmlWriter::new(&args).render(&doc);

    // CommonMark should render as plain text
    assert!(!html.contains("<a href"));
    assert!(html.contains("https://example.com"));
  }
}
