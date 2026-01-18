<div align="center">

# Pisac

**Ultra-fast zero-dependency AST to HTML renderer**

[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org/)
[![License: LGPL v3](https://img.shields.io/badge/License-LGPL_v3-blue.svg)](LICENSE.md)
[![Zero Dependencies](https://img.shields.io/badge/dependencies-0-brightgreen.svg)](#)

</div>

---

## Features

- **Blazingly fast** - Optimized rendering, minimal allocations
- **Zero dependencies** - Everything implemented from scratch
- **AST input** - Reads bukvar's JSON and DAST formats
- **Semantic HTML** - Clean, accessible output
- **Pisac containers** - Wrapped output with metadata attributes
- **Multiple modes** - Pretty-printed or minified output
- **Parallel processing** - Multi-threaded for large projects

## Installation

```bash
git clone https://github.com/glagolica/pisac.git
cd pisac
cargo install --path .
```

## Quick Start

```bash
# Render AST files to HTML
pisac ./ast ./html --pretty

# Render with minification
pisac ./ast ./html --minify --verbose

# Specify input format
pisac ./docs ./output -f json
```

## CLI Reference

```
pisac [OPTIONS] <INPUT> [OUTPUT]

OPTIONS:
    -i, --input <PATH>       Input directory (JSON/DAST AST files)
    -o, --output <PATH>      Output directory (default: ./html_output)
    -f, --format <FMT>       Input format: json, dast, auto (default: auto)
    -e, --extensions <EXT>   File extensions (comma-separated)
    --class-prefix <PREFIX>  CSS class prefix (default: pisac)
    --pretty                 Pretty-print HTML output (default)
    --minify                 Minify HTML output
    --verbose                Show detailed progress
    --bench                  Run internal benchmarks
    -h, --help               Show help
    -v, --version            Show version
```

## Input Formats

### JSON

Human-readable AST files produced by bukvar with `--format json`.

### DAST (Binary)

Compact binary AST files produced by bukvar with `--format dast`.

## Output Format

Pisac generates HTML wrapped in a container div with metadata:

```html
<div
  class="pisac"
  data-filepath="docs/readme.md"
  data-type="markdown"
  data-title="Documentation"
  data-lines="150"
  data-nodes="42"
>
  <h1 id="title">Documentation</h1>
  <p>Content here...</p>
</div>
```

### Container Attributes

| Attribute       | Description                                |
| --------------- | ------------------------------------------ |
| `class`         | CSS class prefix (default: "pisac")        |
| `data-filepath` | Original source file path                  |
| `data-type`     | Document type (markdown, javascript, etc.) |
| `data-title`    | Document title (if available)              |
| `data-lines`    | Total lines in source                      |
| `data-nodes`    | Total AST nodes                            |

## Workflow

Pisac is designed to work with [bukvar](https://github.com/glagolica/bukvar):

```bash
# 1. Parse markdown to AST with bukvar
bukvar ./docs ./ast -f json --pretty

# 2. Render AST to HTML with pisac
pisac ./ast ./html --pretty
```

## Development

```bash
just test     # Run tests
just check    # Lint and format
just release  # Build release
just ci       # Full CI pipeline
just bench    # Run benchmarks
```

## License

GNU Lesser General Public License v3.0 - see [LICENSE.md](LICENSE.md)
