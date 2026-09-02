# Contributing to Nexload

Thank you for your interest in contributing to Nexload! This document provides guidelines and instructions for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [How to Contribute](#how-to-contribute)
- [Pull Request Process](#pull-request-process)
- [Coding Standards](#coding-standards)
- [Commit Guidelines](#commit-guidelines)
- [Issue Guidelines](#issue-guidelines)

## Code of Conduct

By participating in this project, you agree to maintain a respectful and inclusive environment. We expect all contributors to:

- Be respectful and considerate in all interactions
- Welcome newcomers and help them get started
- Accept constructive criticism gracefully
- Focus on what is best for the community and project
- Show empathy towards other community members

## Getting Started

1. **Fork the repository** on GitHub
2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/your-username/nexload.git
   cd nexload
   ```
3. **Add the upstream remote**:
   ```bash
   git remote add upstream https://github.com/Webdreamscape/nexload.git
   ```
4. **Create a branch** for your changes:
   ```bash
   git checkout -b feature/your-feature-name
   ```

## Development Setup

### Prerequisites

- [Rust](https://rustup.rs/) 1.70 or later
- [Node.js](https://nodejs.org/) 18 or later
- [pnpm](https://pnpm.io/) (recommended) or npm

### Installation

```bash
# Install frontend dependencies
pnpm install

# Run in development mode
pnpm tauri dev
```

### Running Tests

```bash
# Rust tests
cd src-tauri
cargo test

# Frontend tests
pnpm test
```

### Code Formatting

```bash
# Format Rust code
cargo fmt

# Lint Rust code
cargo clippy

# Format frontend code
pnpm format

# Lint frontend code
pnpm lint
```

## How to Contribute

### Reporting Bugs

Before reporting a bug, please:

1. Search existing issues to avoid duplicates
2. Use the latest version of Nexload
3. Collect relevant information (OS, version, steps to reproduce)

When reporting, include:

- Clear, descriptive title
- Steps to reproduce the issue
- Expected behavior vs actual behavior
- Screenshots or logs if applicable
- Your environment (OS, Rust version, Node.js version)

### Suggesting Features

We welcome feature suggestions! Please:

1. Check if the feature has already been requested
2. Provide a clear use case for the feature
3. Explain how it fits with Nexload's goals
4. Consider if you'd be willing to implement it

### Contributing Code

1. Look for issues labeled `good first issue` or `help wanted`
2. Comment on the issue to express your interest
3. Wait for assignment or approval before starting work
4. Follow the coding standards and commit guidelines

### Improving Documentation

Documentation improvements are always welcome:

- Fix typos or clarify existing docs
- Add examples or tutorials
- Improve code comments
- Update the README

## Pull Request Process

### Before Submitting

1. **Sync with upstream**:
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Run all tests** and ensure they pass

3. **Run linters** and fix any issues:
   ```bash
   cargo fmt
   cargo clippy
   pnpm lint
   ```

4. **Update documentation** if your changes affect it

### Submitting

1. Push your branch to your fork:
   ```bash
   git push origin feature/your-feature-name
   ```

2. Open a Pull Request against the `main` branch

3. Fill out the PR template completely:
   - Clear description of changes
   - Link to related issues
   - Screenshots for UI changes
   - Testing instructions

### After Submitting

- Respond to review feedback promptly
- Make requested changes in new commits
- Keep the PR focused and avoid scope creep
- Be patient — reviews may take time

### PR Requirements

- All tests must pass
- Code must be properly formatted
- No new linter warnings
- Documentation updated if needed
- Commit messages follow conventions

## Coding Standards

### Rust

- Follow the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `rustfmt` for formatting
- Address all `clippy` warnings
- Write doc comments for public APIs
- Prefer explicit error handling over `unwrap()`

```rust
// Good
fn process_download(url: &str) -> Result<Download, DownloadError> {
    let validated_url = validate_url(url)?;
    // ...
}

// Avoid
fn process_download(url: &str) -> Download {
    let validated_url = validate_url(url).unwrap();
    // ...
}
```

### TypeScript/Svelte

- Use TypeScript for type safety
- Follow existing code patterns
- Use descriptive variable and function names
- Keep components focused and reusable

### General

- Write self-documenting code
- Add comments for complex logic
- Keep functions small and focused
- Avoid premature optimization
- Write tests for new functionality

## Commit Guidelines

We follow [Conventional Commits](https://www.conventionalcommits.org/):

### Format

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

| Type | Description |
|------|-------------|
| `feat` | New feature |
| `fix` | Bug fix |
| `docs` | Documentation changes |
| `style` | Code style changes (formatting, no logic change) |
| `refactor` | Code refactoring |
| `perf` | Performance improvements |
| `test` | Adding or updating tests |
| `build` | Build system or dependencies |
| `ci` | CI/CD configuration |
| `chore` | Maintenance tasks |

### Examples

```bash
feat(http): add support for HTTP range requests

fix(queue): resolve race condition in concurrent downloads

docs(readme): update installation instructions

refactor(engine): extract common download logic into traits

test(http): add integration tests for pause/resume
```

### Rules

- Use imperative mood ("add" not "added")
- Don't capitalize the first letter
- No period at the end of the subject
- Keep subject line under 72 characters
- Separate subject from body with blank line
- Use body to explain "what" and "why", not "how"

## Issue Guidelines

### Bug Reports

Use this template:

```markdown
**Describe the bug**
A clear description of what the bug is.

**To Reproduce**
1. Go to '...'
2. Click on '...'
3. See error

**Expected behavior**
What you expected to happen.

**Screenshots**
If applicable, add screenshots.

**Environment**
- OS: [e.g., macOS 14.0]
- Nexload Version: [e.g., 0.1.0]
- Rust Version: [e.g., 1.75.0]
- Node.js Version: [e.g., 20.0.0]
```

### Feature Requests

Use this template:

```markdown
**Is your feature request related to a problem?**
A clear description of the problem.

**Describe the solution you'd like**
A clear description of what you want to happen.

**Describe alternatives you've considered**
Any alternative solutions you've considered.

**Additional context**
Any other context or screenshots.
```

## Recognition

Contributors will be recognized in:

- The project's README
- Release notes for significant contributions
- The contributors page on GitHub

## Questions?

If you have questions about contributing:

1. Check existing documentation
2. Search closed issues
3. Open a new discussion or issue

Thank you for contributing to Nexload!
