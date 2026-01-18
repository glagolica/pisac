//! File processor - handles directory traversal and parallel processing

mod files;
mod stats;

use crate::cli::{Args, InputFormat};
use crate::formats::{read_auto, read_dast, read_json};
use crate::html;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub use self::files::collect_files;
pub use self::stats::ProcessingStats;

/// Main file processor.
pub struct FileProcessor {
  args: Args,
  files: Vec<PathBuf>,
}

impl FileProcessor {
  pub fn new(args: &Args) -> Result<Self, String> {
    validate_input(args)?;
    let files = collect_files(&args.input, &args.extensions, args.recursive)?;
    validate_files(&files, args)?;
    Ok(Self {
      args: args.clone(),
      files,
    })
  }

  pub fn process_all(&self) -> Result<ProcessingStats, String> {
    fs::create_dir_all(&self.args.output)
      .map_err(|e| format!("Failed to create output directory: {}", e))?;

    if self.args.parallel && self.files.len() > 1 {
      self.process_parallel()
    } else {
      self.process_sequential()
    }
  }

  fn process_sequential(&self) -> Result<ProcessingStats, String> {
    let mut stats = ProcessingStats::default();

    for file_path in &self.files {
      self.process_and_record(file_path, &mut stats);
    }

    Ok(stats)
  }

  fn process_and_record(&self, file_path: &Path, stats: &mut ProcessingStats) {
    match self.process_single_file(file_path) {
      Ok(node_count) => {
        stats.add_file(node_count);
        self.log_success(file_path, node_count);
      }
      Err(e) => {
        stats.errors += 1;
        self.log_error(file_path, &e);
      }
    }
  }

  fn process_parallel(&self) -> Result<ProcessingStats, String> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::thread;

    let num_threads = thread::available_parallelism()
      .map(|n| n.get())
      .unwrap_or(4);

    let files_processed = Arc::new(AtomicUsize::new(0));
    let total_nodes = Arc::new(AtomicUsize::new(0));
    let errors = Arc::new(AtomicUsize::new(0));

    let chunk_size = (self.files.len() + num_threads - 1) / num_threads;
    let handles = self.spawn_chunk_workers(chunk_size, &files_processed, &total_nodes, &errors);

    for handle in handles {
      handle.join().map_err(|_| "Thread panicked")?;
    }

    Ok(ProcessingStats {
      files_processed: files_processed.load(Ordering::Relaxed),
      total_nodes: total_nodes.load(Ordering::Relaxed),
      errors: errors.load(Ordering::Relaxed),
    })
  }

  fn spawn_chunk_workers(
    &self,
    chunk_size: usize,
    files_processed: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
    total_nodes: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
    errors: &std::sync::Arc<std::sync::atomic::AtomicUsize>,
  ) -> Vec<std::thread::JoinHandle<()>> {
    self
      .files
      .chunks(chunk_size)
      .map(|chunk| {
        let chunk: Vec<PathBuf> = chunk.to_vec();
        let args = self.args.clone();
        let fp = files_processed.clone();
        let tn = total_nodes.clone();
        let er = errors.clone();
        std::thread::spawn(move || process_chunk(&chunk, &args, &fp, &tn, &er))
      })
      .collect()
  }

  fn process_single_file(&self, file_path: &Path) -> Result<usize, String> {
    process_file(file_path, &self.args)
  }

  fn log_success(&self, path: &Path, node_count: usize) {
    if self.args.verbose {
      println!("  Rendered: {} ({} nodes)", path.display(), node_count);
    }
  }

  fn log_error(&self, path: &Path, error: &str) {
    eprintln!("  \x1b[31mError:\x1b[0m {} - {}", path.display(), error);
  }
}

fn process_chunk(
  chunk: &[PathBuf],
  args: &Args,
  fp: &std::sync::atomic::AtomicUsize,
  tn: &std::sync::atomic::AtomicUsize,
  er: &std::sync::atomic::AtomicUsize,
) {
  use std::sync::atomic::Ordering;
  for file_path in chunk {
    match process_file(file_path, args) {
      Ok(count) => {
        fp.fetch_add(1, Ordering::Relaxed);
        tn.fetch_add(count, Ordering::Relaxed);
      }
      Err(_) => {
        er.fetch_add(1, Ordering::Relaxed);
      }
    }
  }
}

/// Process a single file.
fn process_file(file_path: &Path, args: &Args) -> Result<usize, String> {
  // Read file content
  let mut file = File::open(file_path).map_err(|e| format!("Failed to open file: {}", e))?;
  let mut content = Vec::new();
  file
    .read_to_end(&mut content)
    .map_err(|e| format!("Failed to read file: {}", e))?;

  // Parse AST from file
  let doc = match args.input_format {
    InputFormat::Json => {
      let text = String::from_utf8(content).map_err(|e| format!("Invalid UTF-8: {}", e))?;
      read_json(&text).map_err(|e| format!("Parse error: {}", e))?
    }
    InputFormat::Dast => read_dast(&content).map_err(|e| format!("Parse error: {}", e))?,
    InputFormat::Auto => read_auto(&content).map_err(|e| format!("Parse error: {}", e))?,
  };

  let node_count = doc.nodes.iter().map(|n| n.count_nodes()).sum();

  // Render to HTML
  let html_output = if args.minify {
    html::render_minified(&doc, args)
  } else {
    html::render(&doc, args)
  };

  // Write output file
  let output_path = compute_output_path(file_path, args);
  ensure_parent_dir(&output_path)?;
  write_html(&output_path, &html_output)?;

  Ok(node_count)
}

fn compute_output_path(file_path: &Path, args: &Args) -> PathBuf {
  let file_name = file_path
    .file_name()
    .and_then(|s| s.to_str())
    .unwrap_or("output");

  // Remove .json or .dast extension and add .html
  let base_name = file_name
    .strip_suffix(".json")
    .or_else(|| file_name.strip_suffix(".dast"))
    .unwrap_or(file_name);

  args.output.join(format!("{}.html", base_name))
}

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
  path
    .parent()
    .map(|p| fs::create_dir_all(p).map_err(|e| format!("Failed to create output directory: {}", e)))
    .transpose()
    .map(|_| ())
}

fn write_html(path: &Path, content: &str) -> Result<(), String> {
  let mut file = File::create(path).map_err(|e| format!("Failed to create output file: {}", e))?;
  file
    .write_all(content.as_bytes())
    .map_err(|e| format!("Failed to write output: {}", e))
}

fn validate_input(args: &Args) -> Result<(), String> {
  if !args.input.exists() {
    return Err(format!(
      "Input path does not exist: {}",
      args.input.display()
    ));
  }
  Ok(())
}

fn validate_files(files: &[PathBuf], args: &Args) -> Result<(), String> {
  if files.is_empty() {
    return Err(format!(
      "No matching files found in: {} (extensions: {:?})",
      args.input.display(),
      args.extensions
    ));
  }
  Ok(())
}
