mod ast;
mod bench;
mod cli;
mod error;
mod flavor;
mod formats;
mod html;
mod processor;

use cli::parse_args;
use processor::FileProcessor;
use std::time::Instant;

fn main() {
  let args = match parse_args() {
    Ok(args) => args,
    Err(msg) => {
      // Help or error message
      if msg.starts_with("pisac") || msg.starts_with("Pisac") {
        println!("{}", msg);
        std::process::exit(0);
      } else {
        eprintln!("{}", msg);
        std::process::exit(1);
      }
    }
  };

  // Run benchmarks if requested
  if args.bench {
    run_benchmarks();
    return;
  }

  println!();
  println!("\x1b[1;36mPisac v1.0.0\x1b[0m  \x1b[90m(Glagolica Project)\x1b[0m");
  println!("\x1b[90mUltra-fast zero-dependency AST to HTML renderer\x1b[0m");
  println!();
  println!(
    "  Input:  {}",
    args.input.to_string_lossy().replace('\\', "/")
  );
  println!(
    "  Output: {}",
    args.output.to_string_lossy().replace('\\', "/")
  );
  println!("  Format: {:?}", args.input_format);
  println!("  Flavor: {}", args.flavor);
  println!(
    "  Mode:   {}",
    if args.minify { "minified" } else { "pretty" }
  );
  println!();

  let start = Instant::now();

  let processor = match FileProcessor::new(&args) {
    Ok(p) => p,
    Err(e) => {
      eprintln!("\x1b[1;31mError:\x1b[0m {}", e);
      std::process::exit(1);
    }
  };

  let stats = match processor.process_all() {
    Ok(s) => s,
    Err(e) => {
      eprintln!("\x1b[1;31mError:\x1b[0m {}", e);
      std::process::exit(1);
    }
  };

  let elapsed = start.elapsed();
  let total = stats.files_processed;

  // Success output
  println!();
  println!("\x1b[32m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
  println!("\x1b[1;32m  ✓ SUCCESS\x1b[0m");
  println!("\x1b[32m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
  println!();
  println!("\x1b[1m  Files Rendered\x1b[0m");
  println!(
    "    AST files    \x1b[36m{:>5}\x1b[0m",
    stats.files_processed
  );
  println!();
  println!("\x1b[1m  HTML Generated\x1b[0m");
  println!("    Total nodes  \x1b[33m{:>5}\x1b[0m", stats.total_nodes);

  if stats.errors > 0 {
    println!("    Errors       \x1b[31m{:>5}\x1b[0m", stats.errors);
  }

  println!();
  println!("\x1b[1m  Performance\x1b[0m");
  println!("    Time         \x1b[32m{:.2?}\x1b[0m", elapsed);

  if elapsed.as_secs_f64() > 0.0 {
    let throughput = total as f64 / elapsed.as_secs_f64();
    println!(
      "    Throughput   \x1b[32m{:.0} files/sec\x1b[0m",
      throughput
    );
  }

  println!("\x1b[32m━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\x1b[0m");
  println!();
}

/// Run internal benchmarks.
fn run_benchmarks() {
  use ast::*;
  use bench::BenchSuite;
  use html::HtmlWriter;

  println!("\n\x1b[1;36mPisac Benchmarks\x1b[0m  \x1b[90m(Glagolica Project)\x1b[0m\n");

  let mut suite = BenchSuite::new();
  let args = cli::Args::default();

  // Simple paragraph
  let simple_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::Paragraph,
      Span::empty(),
      vec![Node::new(
        NodeKind::Text {
          content: "Hello, this is a simple paragraph.".to_string(),
        },
        Span::empty(),
      )],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("simple_paragraph", 10000, || {
    let _ = HtmlWriter::new(&args).render(&simple_doc);
  });

  // Headings
  let heading_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![
      Node::with_children(
        NodeKind::Heading {
          level: 1,
          id: Some("h1".to_string()),
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "Heading 1".to_string(),
          },
          Span::empty(),
        )],
      ),
      Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "Some text.".to_string(),
          },
          Span::empty(),
        )],
      ),
      Node::with_children(
        NodeKind::Heading {
          level: 2,
          id: Some("h2".to_string()),
        },
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "Heading 2".to_string(),
          },
          Span::empty(),
        )],
      ),
      Node::with_children(
        NodeKind::Paragraph,
        Span::empty(),
        vec![Node::new(
          NodeKind::Text {
            content: "More text.".to_string(),
          },
          Span::empty(),
        )],
      ),
    ],
    metadata: DocumentMetadata::default(),
  };

  suite.add("headings", 10000, || {
    let _ = HtmlWriter::new(&args).render(&heading_doc);
  });

  // Emphasis and strong
  let emphasis_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::Paragraph,
      Span::empty(),
      vec![
        Node::new(
          NodeKind::Text {
            content: "This is ".to_string(),
          },
          Span::empty(),
        ),
        Node::with_children(
          NodeKind::Emphasis,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "emphasized".to_string(),
            },
            Span::empty(),
          )],
        ),
        Node::new(
          NodeKind::Text {
            content: " and ".to_string(),
          },
          Span::empty(),
        ),
        Node::with_children(
          NodeKind::Strong,
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "strong".to_string(),
            },
            Span::empty(),
          )],
        ),
        Node::new(
          NodeKind::Text {
            content: " text with ".to_string(),
          },
          Span::empty(),
        ),
        Node::new(
          NodeKind::Code {
            content: "code".to_string(),
          },
          Span::empty(),
        ),
        Node::new(
          NodeKind::Text {
            content: ".".to_string(),
          },
          Span::empty(),
        ),
      ],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("inline_emphasis", 10000, || {
    let _ = HtmlWriter::new(&args).render(&emphasis_doc);
  });

  // Links
  let link_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::Paragraph,
      Span::empty(),
      vec![
        Node::new(
          NodeKind::Text {
            content: "Check ".to_string(),
          },
          Span::empty(),
        ),
        Node::with_children(
          NodeKind::Link {
            url: "https://example.com".to_string(),
            title: None,
            ref_type: ReferenceType::Full,
          },
          Span::empty(),
          vec![Node::new(
            NodeKind::Text {
              content: "this link".to_string(),
            },
            Span::empty(),
          )],
        ),
        Node::new(
          NodeKind::Text {
            content: " and ".to_string(),
          },
          Span::empty(),
        ),
        Node::new(
          NodeKind::Image {
            url: "img.png".to_string(),
            alt: "image".to_string(),
            title: None,
          },
          Span::empty(),
        ),
        Node::new(
          NodeKind::Text {
            content: ".".to_string(),
          },
          Span::empty(),
        ),
      ],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("links", 10000, || {
    let _ = HtmlWriter::new(&args).render(&link_doc);
  });

  // Code block
  let code_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::FencedCodeBlock {
        language: Some("rust".to_string()),
        info: None,
      },
      Span::empty(),
      vec![Node::new(
        NodeKind::Text {
          content: "fn main() {\n    println!(\"Hello\");\n}".to_string(),
        },
        Span::empty(),
      )],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("code_block", 10000, || {
    let _ = HtmlWriter::new(&args).render(&code_doc);
  });

  // Table
  let table_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::Table,
      Span::empty(),
      vec![
        Node::with_children(
          NodeKind::TableHead,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::TableRow,
            Span::empty(),
            vec![
              Node::with_children(
                NodeKind::TableCell {
                  alignment: Alignment::Left,
                  is_header: true,
                },
                Span::empty(),
                vec![Node::new(
                  NodeKind::Text {
                    content: "Name".to_string(),
                  },
                  Span::empty(),
                )],
              ),
              Node::with_children(
                NodeKind::TableCell {
                  alignment: Alignment::Right,
                  is_header: true,
                },
                Span::empty(),
                vec![Node::new(
                  NodeKind::Text {
                    content: "Value".to_string(),
                  },
                  Span::empty(),
                )],
              ),
            ],
          )],
        ),
        Node::with_children(
          NodeKind::TableBody,
          Span::empty(),
          vec![Node::with_children(
            NodeKind::TableRow,
            Span::empty(),
            vec![
              Node::with_children(
                NodeKind::TableCell {
                  alignment: Alignment::Left,
                  is_header: false,
                },
                Span::empty(),
                vec![Node::new(
                  NodeKind::Text {
                    content: "foo".to_string(),
                  },
                  Span::empty(),
                )],
              ),
              Node::with_children(
                NodeKind::TableCell {
                  alignment: Alignment::Right,
                  is_header: false,
                },
                Span::empty(),
                vec![Node::new(
                  NodeKind::Text {
                    content: "123".to_string(),
                  },
                  Span::empty(),
                )],
              ),
            ],
          )],
        ),
      ],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("table", 10000, || {
    let _ = HtmlWriter::new(&args).render(&table_doc);
  });

  // List
  let list_doc = Document {
    source_path: "test.md".to_string(),
    doc_type: DocumentType::Markdown,
    nodes: vec![Node::with_children(
      NodeKind::List {
        ordered: false,
        start: None,
        tight: true,
      },
      Span::empty(),
      vec![
        Node::with_children(
          NodeKind::ListItem {
            marker: ListMarker::Bullet('-'),
            checked: None,
          },
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Item 1".to_string(),
              },
              Span::empty(),
            )],
          )],
        ),
        Node::with_children(
          NodeKind::ListItem {
            marker: ListMarker::Bullet('-'),
            checked: None,
          },
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Item 2".to_string(),
              },
              Span::empty(),
            )],
          )],
        ),
        Node::with_children(
          NodeKind::ListItem {
            marker: ListMarker::Bullet('-'),
            checked: None,
          },
          Span::empty(),
          vec![Node::with_children(
            NodeKind::Paragraph,
            Span::empty(),
            vec![Node::new(
              NodeKind::Text {
                content: "Item 3".to_string(),
              },
              Span::empty(),
            )],
          )],
        ),
      ],
    )],
    metadata: DocumentMetadata::default(),
  };

  suite.add("list", 10000, || {
    let _ = HtmlWriter::new(&args).render(&list_doc);
  });

  // Minified output
  let mut minify_args = args.clone();
  minify_args.minify = true;
  minify_args.pretty = false;

  suite.add("minified_output", 10000, || {
    let _ = HtmlWriter::new_minified(&minify_args).render(&heading_doc);
  });

  suite.report();
}
