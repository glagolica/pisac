//! CLI argument parsing

use crate::flavor::Flavor;
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Args {
  pub input: PathBuf,
  pub output: PathBuf,
  pub input_format: InputFormat,
  pub flavor: Flavor,
  pub recursive: bool,
  pub verbose: bool,
  pub parallel: bool,
  pub minify: bool,
  pub bench: bool,
  pub pretty: bool,
  pub extensions: Vec<String>,
  pub class_prefix: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
  Json,
  Dast,
  Auto,
}

impl Default for Args {
  fn default() -> Self {
    Self {
      input: PathBuf::from("."),
      output: PathBuf::from("./html_output"),
      input_format: InputFormat::Auto,
      flavor: Flavor::default(),
      recursive: true,
      verbose: false,
      parallel: true,
      minify: false,
      bench: false,
      pretty: true,
      extensions: vec!["json".to_string(), "dast".to_string()],
      class_prefix: "pisac".to_string(),
    }
  }
}

/// Get next argument or error.
fn next_arg<'a>(args: &'a [String], i: &mut usize, name: &str) -> Result<&'a str, String> {
  *i += 1;
  args
    .get(*i)
    .map(|s| s.as_str())
    .ok_or_else(|| format!("Missing argument for {}", name))
}

/// Parse input format from string.
fn parse_format(s: &str) -> Result<InputFormat, String> {
  match s.to_lowercase().as_str() {
    "json" => Ok(InputFormat::Json),
    "dast" | "binary" => Ok(InputFormat::Dast),
    "auto" => Ok(InputFormat::Auto),
    _ => Err(format!(
      "Unknown format: {}. Use 'json', 'dast', or 'auto'",
      s
    )),
  }
}

/// Parse flavor from string.
fn parse_flavor(s: &str) -> Result<Flavor, String> {
  Flavor::from_str(s).ok_or_else(|| {
    format!(
      "Unknown flavor: {}. Use 'commonmark', 'gfm', or 'glagolica'",
      s
    )
  })
}

pub fn parse_args() -> Result<Args, String> {
  let args: Vec<String> = env::args().collect();

  if args.len() < 2 {
    return Err(get_help());
  }

  let mut result = Args::default();
  let mut i = 1;

  while i < args.len() {
    match args[i].as_str() {
      "-h" | "--help" => return Err(get_help()),
      "-v" | "--version" => return Err("pisac v1.0.0 (Glagolica Project)".to_string()),
      "-i" | "--input" => result.input = PathBuf::from(next_arg(&args, &mut i, "--input")?),
      "-o" | "--output" => result.output = PathBuf::from(next_arg(&args, &mut i, "--output")?),
      "-f" | "--format" => {
        result.input_format = parse_format(next_arg(&args, &mut i, "--format")?)?
      }
      "-e" | "--ext" | "--extensions" => {
        let val = next_arg(&args, &mut i, "--extensions")?;
        result.extensions = val.split(',').map(|s| s.trim().to_string()).collect();
      }
      "--flavor" => result.flavor = parse_flavor(next_arg(&args, &mut i, "--flavor")?)?,
      "--class-prefix" => {
        result.class_prefix = next_arg(&args, &mut i, "--class-prefix")?.to_string()
      }
      "--no-recursive" => result.recursive = false,
      "-r" | "--recursive" => result.recursive = true,
      "--verbose" => result.verbose = true,
      "--no-parallel" => result.parallel = false,
      "--minify" => {
        result.minify = true;
        result.pretty = false;
      }
      "--pretty" => {
        result.pretty = true;
        result.minify = false;
      }
      "--bench" => result.bench = true,
      arg if !arg.starts_with('-') => set_positional(&mut result, arg),
      _ => return Err(format!("Unknown argument: {}", args[i])),
    }
    i += 1;
  }

  Ok(result)
}

/// Set positional argument (first = input, second = output).
fn set_positional(result: &mut Args, arg: &str) {
  if result.input.as_os_str() == "." {
    result.input = PathBuf::from(arg);
  } else {
    result.output = PathBuf::from(arg);
  }
}

fn get_help() -> String {
  r#"pisac - Ultra-fast zero-dependency AST to HTML renderer (Glagolica Project)

USAGE:
    pisac [OPTIONS] <INPUT> [OUTPUT]

OPTIONS:
    -i, --input <PATH>       Input directory (JSON/DAST AST files)
    -o, --output <PATH>      Output directory (default: ./html_output)
    -f, --format <FMT>       Input format: json, dast, auto (default: auto)
    -e, --extensions <EXT>   Comma-separated extensions
    --flavor <FLAVOR>        Markdown flavor: commonmark, gfm, glagolica (default: glagolica)
    --class-prefix <PREFIX>  CSS class prefix (default: pisac)
    -r, --recursive          Recurse into subdirs (default: on)
    --no-recursive           Don't recurse
    --no-parallel            Single-threaded
    --minify                 Minify HTML output
    --pretty                 Pretty-print HTML output (default)
    --bench                  Run internal benchmarks
    --verbose                Show progress
    -h, --help
    -v, --version

FLAVORS:
    commonmark  Standard CommonMark specification
    gfm         GitHub Flavored Markdown (tables, strikethrough, autolinks, task lists)
    glagolica   GFM + extended features (alerts, steps, tabs, code highlighting, toc)

EXAMPLES:
    pisac ./ast ./html --pretty
    pisac -i ./docs -o ./output --minify --verbose
    pisac ./ast ./html -f json --class-prefix my-docs
    pisac ./ast ./html --flavor gfm
"#
  .to_string()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_default_args() {
    let args = Args::default();
    assert_eq!(args.input, PathBuf::from("."));
    assert_eq!(args.output, PathBuf::from("./html_output"));
    assert_eq!(args.input_format, InputFormat::Auto);
    assert_eq!(args.flavor, Flavor::Glagolica);
    assert!(args.recursive);
    assert!(!args.verbose);
    assert!(args.parallel);
    assert!(!args.minify);
    assert!(args.pretty);
    assert!(!args.bench);
    assert_eq!(args.class_prefix, "pisac");
  }

  #[test]
  fn test_input_format_eq() {
    assert_eq!(InputFormat::Dast, InputFormat::Dast);
    assert_eq!(InputFormat::Json, InputFormat::Json);
    assert_eq!(InputFormat::Auto, InputFormat::Auto);
    assert_ne!(InputFormat::Dast, InputFormat::Json);
  }

  #[test]
  fn test_input_format_debug() {
    assert_eq!(format!("{:?}", InputFormat::Dast), "Dast");
    assert_eq!(format!("{:?}", InputFormat::Json), "Json");
    assert_eq!(format!("{:?}", InputFormat::Auto), "Auto");
  }

  #[test]
  fn test_args_clone() {
    let args = Args::default();
    let cloned = args.clone();
    assert_eq!(args.input, cloned.input);
    assert_eq!(args.input_format, cloned.input_format);
    assert_eq!(args.flavor, cloned.flavor);
  }

  #[test]
  fn test_default_extensions() {
    let args = Args::default();
    assert!(args.extensions.contains(&"json".to_string()));
    assert!(args.extensions.contains(&"dast".to_string()));
  }

  #[test]
  fn test_help_contains_usage() {
    let help = get_help();
    assert!(help.contains("USAGE:"));
    assert!(help.contains("OPTIONS:"));
    assert!(help.contains("EXAMPLES:"));
    assert!(help.contains("FLAVORS:"));
    assert!(help.contains("pisac"));
  }

  #[test]
  fn test_default_flavor() {
    let args = Args::default();
    assert_eq!(args.flavor, Flavor::Glagolica);
  }
}
