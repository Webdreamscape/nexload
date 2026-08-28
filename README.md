<div align="center">

# Nexload

**A modern, high-performance, cross-platform download manager**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![Tauri](https://img.shields.io/badge/Tauri-2.0-24C8D8.svg)](https://tauri.app/)
[![Svelte](https://img.shields.io/badge/Svelte-4.0-FF3E00.svg)](https://svelte.dev/)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)

[Features](#features) • [Installation](#installation) • [Architecture](#architecture) • [Development](#development) • [Roadmap](#roadmap) • [Contributing](#contributing)

</div>

---

## Overview

Nexload is an open-source download manager that combines a high-performance Rust download engine with a modern desktop interface. Built with [Tauri](https://tauri.app/) and [Svelte](https://svelte.dev/), it delivers native performance with a minimal footprint across macOS, Windows, and Linux.

> **Note:** Nexload is currently in active development. See the [Roadmap](#roadmap) for current progress.

## Features

### Core Downloads

- **HTTP/HTTPS Support** — Full support for standard web downloads
- **Large File Handling** — Efficient streaming for files of any size
- **Pause & Resume** — Interrupt and continue downloads seamlessly
- **Progress Tracking** — Real-time speed monitoring and ETA calculation
- **Download Queue** — Manage multiple downloads with priority control
- **Bandwidth Limiting** — Control download speeds to preserve network resources
- **Automatic Retry** — Intelligent recovery from network failures

### Multi-Connection Downloads

Nexload splits large files into multiple chunks and downloads them concurrently for improved speeds:

```
                        File
                         │
          ┌──────────────┼──────────────┐
          │              │              │
       Chunk 1        Chunk 2        Chunk 3
          │              │              │
       Worker 1       Worker 2       Worker 3
          │              │              │
          └──────────────┼──────────────┘
                         │
                    Final File
```

### Planned Features

| Feature | Status |
|---------|--------|
| Torrent Support (.torrent & magnet links) | 🔜 Planned |
| Browser Extension | 🔜 Planned |
| Smart File Organization | 🔜 Planned |
| Download Scheduling | 🔜 Planned |
| Remote Download Control | 🔜 Planned |
| Adaptive Connection Optimization | 🔜 Planned |

## Installation

### Download

Pre-built binaries will be available for:

| Platform | Download |
|----------|----------|
| macOS (Apple Silicon) | Coming Soon |
| macOS (Intel) | Coming Soon |
| Windows (x64) | Coming Soon |
| Linux (AppImage) | Coming Soon |
| Linux (deb) | Coming Soon |

### Build from Source

#### Prerequisites

- [Rust](https://rustup.rs/) 1.70 or later
- [Node.js](https://nodejs.org/) 18 or later
- [pnpm](https://pnpm.io/) (recommended) or npm

#### Steps

```bash
# Clone the repository
git clone https://github.com/Webdreamscape/nexload.git
cd nexload

# Install frontend dependencies
cd nexload
pnpm install

# Build and run in development mode
pnpm tauri dev

# Build for production
pnpm tauri build
```

## Architecture

Nexload uses a layered architecture separating concerns across the UI, application logic, and download engines:

```
┌─────────────────────────────────────────┐
│              Svelte UI                  │
│            (Frontend)                   │
└────────────────────┬────────────────────┘
                     │ Tauri IPC
                     ▼
┌─────────────────────────────────────────┐
│          Tauri Controllers              │
│           (Command Layer)               │
└────────────────────┬────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────┐
│              Services                   │
│                                         │
│  • Download Service    • Queue Service  │
│  • Scheduler Service   • Retry Service  │
│  • Storage Service                      │
└────────────────────┬────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────┐
│          Download Engines               │
│                                         │
│  • HTTP/HTTPS Engine                    │
│  • Torrent Engine (planned)             │
└────────────────────┬────────────────────┘
                     │
                     ▼
┌─────────────────────────────────────────┐
│         Storage / Database              │
│                                         │
│  • SQLite (metadata & state)            │
│  • Temporary chunk storage              │
└─────────────────────────────────────────┘
```

Download protocols are isolated behind a common engine abstraction, allowing new protocols to be added without modifying the core download manager.

## Technology Stack

### Desktop Application

| Technology | Purpose |
|------------|---------|
| [Rust](https://www.rust-lang.org/) | Core application and download engine |
| [Tauri](https://tauri.app/) | Desktop application framework |
| [Svelte](https://svelte.dev/) | User interface |
| [TypeScript](https://www.typescriptlang.org/) | Frontend language |

### Rust Ecosystem

| Crate | Purpose |
|-------|---------|
| [Tokio](https://tokio.rs/) | Asynchronous runtime |
| [Reqwest](https://docs.rs/reqwest/) | HTTP client |
| [SQLx](https://github.com/launchbadge/sqlx) | Database access |
| [Serde](https://serde.rs/) | Serialization |
| [Tracing](https://tracing.rs/) | Logging and diagnostics |

## Project Structure

```
nexload/
├── src/                    # Svelte frontend
│   ├── components/         # Reusable UI components
│   ├── pages/              # Application pages
│   ├── stores/             # Svelte stores (state management)
│   ├── services/           # Frontend services
│   ├── types/              # TypeScript type definitions
│   ├── App.svelte          # Root component
│   └── main.ts             # Entry point
│
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── controllers/    # Tauri command handlers
│   │   ├── services/       # Business logic
│   │   ├── engines/        # Download protocol implementations
│   │   │   ├── http/       # HTTP/HTTPS engine
│   │   │   └── torrent/    # Torrent engine (planned)
│   │   ├── models/         # Data structures
│   │   ├── database/       # Database operations
│   │   ├── state/          # Application state
│   │   └── lib.rs          # Library entry point
│   ├── Cargo.toml
│   └── tauri.conf.json
│
├── tests/                  # Integration tests
├── docs/                   # Documentation
└── .github/workflows/      # CI/CD pipelines
```

## Development

### Running Locally

```bash
# Start development server with hot reload
pnpm tauri dev
```

### Running Tests

```bash
# Run Rust tests
cd src-tauri
cargo test

# Run frontend tests
pnpm test
```

### Code Style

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

## Roadmap

### Phase 1 — Foundation ✅

- [x] Project initialization
- [x] Application architecture design
- [x] MVC structure implementation (controllers, services, models)
- [x] Initial Svelte UI with glass morphism design
- [x] Tauri communication layer (IPC commands)
- [x] State management (Rust backend + Svelte stores)
- [x] Download data models (Download, DownloadStatus, DownloadType)

### Phase 2 — Basic HTTP Downloader 🚧

- [x] URL validation and type detection (HTTP, HTTPS, Magnet)
- [ ] HTTP/HTTPS download engine
- [x] Progress tracking UI
- [x] Speed & ETA calculation (UI ready)
- [x] Pause, resume, cancel commands (backend + frontend connected)

### Phase 3 — Download Engine

- [ ] HTTP Range support
- [ ] Chunk manager
- [ ] Multiple connections
- [ ] Automatic retry
- [ ] Integrity verification

### Phase 4 — Persistence

- [ ] SQLite database
- [ ] Download state persistence
- [ ] Crash recovery
- [ ] Download history

### Phase 5 — Queue & Scheduling

- [ ] Download queue
- [ ] Priority management
- [ ] Bandwidth limits
- [ ] Scheduling

### Phase 6 — Torrent Engine

- [ ] .torrent file support
- [ ] Magnet links
- [ ] Piece & peer management

### Phase 7 — Advanced Features

- [ ] Browser extension
- [ ] Remote API
- [ ] Download analytics

## Design Principles

| Principle | Description |
|-----------|-------------|
| **Performance** | Efficiently utilize network bandwidth while minimizing CPU and memory usage |
| **Reliability** | Recover interrupted downloads without restarting completed work |
| **Extensibility** | Implement protocols and features as independent, pluggable components |
| **Privacy** | Prioritize local processing; avoid unnecessary data collection |
| **Security** | Safe file handling, URL validation, checksum verification |

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a pull request.

### Quick Start

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Commit Convention

This project follows [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` — New features
- `fix:` — Bug fixes
- `docs:` — Documentation changes
- `refactor:` — Code refactoring
- `test:` — Adding or updating tests
- `chore:` — Maintenance tasks

## Security

Please report security vulnerabilities responsibly. See [SECURITY.md](SECURITY.md) for details.

## License

This project is licensed under the [MIT License](LICENSE).

## Acknowledgments

- [Tauri](https://tauri.app/) — For the excellent desktop framework
- [Svelte](https://svelte.dev/) — For the reactive UI framework
- [Tokio](https://tokio.rs/) — For the async runtime

---

<div align="center">

**[⬆ Back to Top](#nexload)**

Made with ❤️ by the Nexload community

</div>
