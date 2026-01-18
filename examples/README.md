# Pisac Examples

Example input and output files for testing pisac.

## Structure

```
examples/
├── input/                          # AST files (JSON from bukvar)
│   ├── api-reference.md.json
│   ├── glagolica-features.md.json
│   ├── cart-service.js.json
│   ├── NotificationService.java.json
│   ├── migration_manager.py.json
│   └── ...
├── output/                         # Generated HTML files
│   ├── api-reference.md.html
│   ├── cart-service.js.html
│   └── ...
└── expected/                       # Expected baseline files for e2e tests
    └── *.html                      # HTML expected output
```

## Running Examples

```bash
# Generate HTML from AST files
pisac examples/input examples/output --verbose

# With specific flavor
pisac examples/input examples/output --flavor glagolica --verbose

# Minified output
pisac examples/input examples/output --minify
```

Or use the justfile:

```bash
just example
```

## E2E Testing

The example files support regression testing via comparison against expected baselines.

### Running E2E Tests

```bash
# Run e2e tests (compare output against expected baselines)
just e2e
```

### Updating Expected Baselines

After making intentional changes to the renderer, update the baselines:

```bash
# Regenerate expected baseline files
just e2e-update
```

### Getting Test Input

Copy AST output from bukvar:

```bash
# From bukvar project root
bukvar -i examples/input -o examples/output/json -f json

# Copy to pisac
cp examples/output/json/*.json ../pisac/examples/input/
```

### Running E2E Tests

```bash
# From pisac project root
pisac examples/input examples/output --verbose
```

## Test Files

| Input File                      | Source Type | Features Tested                  |
| ------------------------------- | ----------- | -------------------------------- |
| `glagolica-features.md.json`    | Markdown    | GFM, alerts, tables, code blocks |
| `api-reference.md.json`         | Markdown    | Headers, links, code samples     |
| `cart-service.js.json`          | JavaScript  | JSDoc documentation rendering    |
| `NotificationService.java.json` | Java        | JavaDoc documentation rendering  |
| `migration_manager.py.json`     | Python      | PyDoc documentation rendering    |

## Output Files

The output files are semantic HTML:

```html
<div class="pisac" data-filepath="api-reference.md" data-type="markdown">
  <h1 id="title">Title</h1>
  <p>Content with <strong>bold</strong> and <em>italic</em>.</p>
</div>
```

## Flavors

Test with different flavors to verify feature support:

```bash
# CommonMark (basic)
pisac examples/input examples/output --flavor commonmark

# GFM (tables, task lists, strikethrough, autolinks)
pisac examples/input examples/output --flavor gfm

# Glagolica (GFM + alerts, steps, tabs, toc)
pisac examples/input examples/output --flavor glagolica
```
