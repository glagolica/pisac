# Contributing to Pisac

Thank you for your interest in contributing to Pisac! This document provides guidelines and information for contributors.

## 🚀 Getting Started

1. **Fork the repository** on GitHub
2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/pisac.git
   cd pisac
   ```
3. **Install dependencies**:

   - [Rust](https://rustup.rs/) (stable channel)
   - [just](https://github.com/casey/just) (optional, but recommended)

4. **Run the tests** to make sure everything works:
   ```bash
   just test
   # or
   cargo test
   ```

## 📝 Development Workflow

### Making Changes

1. Create a new branch for your feature/fix:

   ```bash
   git checkout -b feature/your-feature-name
   ```

2. Make your changes, following our coding standards

3. Run the full check suite:

   ```bash
   just check
   # or manually:
   cargo fmt -- --check
   cargo clippy --all-targets
   cargo test
   ```

4. Commit your changes with a clear message:

   ```bash
   git commit -m "feat: add support for X"
   ```

5. Push and create a Pull Request

### Commit Message Format

We follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` - New features
- `fix:` - Bug fixes
- `docs:` - Documentation changes
- `style:` - Code style changes (formatting, etc.)
- `refactor:` - Code refactoring
- `test:` - Adding or updating tests
- `perf:` - Performance improvements
- `chore:` - Maintenance tasks

Examples:

```
feat: add table alignment support
fix: handle empty code blocks correctly
docs: update CLI reference in README
test: add tests for HTML escaping
```

## 🎨 Code Style

### Rust Guidelines

- Use `rustfmt` for formatting (config in `rustfmt.toml`)
- Follow `clippy` recommendations
- Keep functions small and focused
- Prefer iterators over manual loops
- Use `#[inline]` sparingly and only where benchmarked

### File Organization

- Keep files under 200 lines when possible
- Split large modules into submodules
- Minimize nesting depth (max 2-3 levels)
- Group related functionality together

### Documentation

- Document all public APIs
- Include examples in doc comments
- Keep comments concise and useful

````rust
/// Render a document to HTML.
///
/// # Arguments
/// * `doc` - The AST document to render
///
/// # Returns
/// HTML string wrapped in pisac container
///
/// # Example
/// ```
/// let html = render(&doc, &args);
/// ```
pub fn render(doc: &Document, args: &Args) -> String {
    // ...
}
````

## 🧪 Testing

### Running Tests

```bash
just test              # Run all tests
just test-verbose      # Run with output
just test-one <name>   # Run specific test
```

### Writing Tests

- Place unit tests in the same file as the code
- Use descriptive test names
- Test edge cases and error conditions
- Keep tests focused and independent

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_html_entities() {
        assert_eq!(escape("<div>"), "&lt;div&gt;");
    }
}
```

## 📊 Performance

Pisac prioritizes performance. When making changes:

- Run benchmarks: `just bench`
- Avoid allocations in hot paths
- Use `#[inline]` only when proven beneficial
- Prefer `push_str` over `format!` for string building

## 🔍 Code Review

All submissions require review. We use GitHub pull requests for this purpose.

### Review Checklist

- [ ] Code follows style guidelines
- [ ] Tests pass (`just ci`)
- [ ] New features have tests
- [ ] Documentation updated if needed
- [ ] Commit messages follow format

## 📜 License

By contributing, you agree that your contributions will be licensed under the LGPL-3.0 license.
