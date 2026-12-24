# Supra HRM

A native, local-first Rust desktop Human Resource Management application powered by **GPUI** and **SQLite**.

## Architecture

Strict workspace dependency direction (`supra_ui` → `supra_io` → `supra_db` → `supra_core`):

```text
supra-hrm/
├── .github/workflows/build-windows.yml   # Windows x86_64 CI build & release workflow
├── Cargo.toml
├── migrations/0001_init.sql              # Normalized SQLite schema
└── crates/
    ├── supra_core/                       # Pure domain models, RBAC, leave/payroll math, CSV validation
    ├── supra_db/                         # SQLite WAL pool, migrations, repos, backups, demo seed, worker thread
    ├── supra_io/                         # Content-addressed blobs, streaming CSV, XLSX, pure-Rust PDF payslips
    └── supra_ui/                         # GPUI desktop shell, design system, 12 HR modules, command palette
```

## Non-Negotiable Guarantees

- **Non-blocking UI**: All SQLite I/O, backups, and imports/exports run on a dedicated background worker thread communicating via typed `DbCommand` / `DbEvent` channels.
- **Exact Money Math**: All salaries, taxes, deductions, and bonuses use integer minor units (`Money { minor: i64, currency: Currency }`) with explicit half-up rounding—never `f32`/`f64`.
- **RBAC & Audit Trail**: Sensitive mutations and exports check `can(role, action)` and append structured entries to `audit_logs`.
- **Privacy Mode**: Global compensation redaction toggle masks salaries, pay rates, and payroll totals across views and exports.

## Build & Run

### Prerequisites
- Rust stable (`1.82+`)
- Windows 10/11 (MSVC build tools), macOS, or Linux (Wayland/X11 + fontconfig for GPUI)
- SQLite is **bundled** via `rusqlite`, so no system SQLite installation is required.

### Common Commands

```bash
# Run with deterministic demo data across all 12 modules
cargo run --release -p supra_ui -- --seed-demo

# Specify a custom SQLite database path
cargo run --release -p supra_ui -- --db ./my_company.db --seed-demo

# Run all workspace unit & integration tests
cargo test --workspace

# Lint
cargo clippy --workspace --all-targets
```

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+K` / `Cmd+K` | Open Command Palette |
| `Ctrl+B` / `Cmd+B` | Toggle Sidebar |
| `Ctrl+R` / `Cmd+R` | Toggle Compensation Redaction |
| `Ctrl+Shift+T` | Toggle Light / Dark Theme |
| `?` | Show Keyboard Shortcuts |
| `Escape` | Close Palette / Modal / Inspector |

## GitHub Actions (Windows 64-bit)

Push to `main`/`master` or trigger **Build Windows x86_64** manually from the Actions tab to compile `x86_64-pc-windows-msvc`, run tests and Clippy, and download the packaged `supra-hrm-windows-x86_64.zip` artifact. Tagging a release (`v*`) automatically attaches the zip to a GitHub Release.
