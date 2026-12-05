# DBSutra

[![CI](https://github.com/DBSutra/DBSutra/actions/workflows/ci.yml/badge.svg)](https://github.com/DBSutra/DBSutra/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/DBSutra/DBSutra?include_prereleases&label=beta)](https://github.com/DBSutra/DBSutra/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

**Native GPU-accelerated multi-database IDE** built in **Rust** and **GPUI**, matching **DataGrip** and **DBeaver** ergonomics with multi-cell/multi-row editing, staged transactional SQL diffs, schema-aware autocomplete, sandboxed **pure-Rust Rhai** customization, and native installers for **macOS**, **Windows**, and **Linux**.

- **Website & Downloads**: [https://dbsutra.cc.cd](https://dbsutra.cc.cd)
- **Beta Release**: [`v0.1.0-beta.1`](https://github.com/DBSutra/DBSutra/releases/tag/v0.1.0-beta.1)
- **Contributing**: See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md)

---

## Architecture & Folder Map

```mermaid
flowchart LR
    subgraph App["Desktop IDE Layer"]
        UI["crates/ui (dbsutra-ui + dbsutra-ui-assets) — Customized GPUI Kit + SQL/JSON"]
        IDE["crates/dbsutra-app (dbsutra binary) — Workspace, DataGrid, Modals, ThemeBridge"]
        UI --> IDE
    end

    subgraph Engine["Core & Data Layer"]
        CORE["crates/dbsutra-core — Value, GridData, GridSelection, StagedChanges, DDL"]
        EXT["crates/dbsutra-extensions — Pure-Rust Rhai VM, Themes, Snippets, Prefs"]
        DRV["crates/dbsutra-drivers — Async Session & ConnectionManager (rustls)"]
        SDK["crates/dbsutra-driver-sdk — JSON-RPC 2.0 Stdio ExternalDriver SDK"]
    end

    subgraph Targets["Database Targets"]
        BUILTINS["PostgreSQL, MySQL, MariaDB, SQLite, libSQL, DuckDB, MongoDB, Redis, Valkey, ClickHouse, MSSQL"]
        PLUGINS["Community External Driver Binaries"]
    end

    IDE --> CORE
    IDE --> EXT
    IDE --> DRV
    DRV --> CORE
    DRV --> BUILTINS
    DRV --> SDK
    SDK --> PLUGINS
    EXT --> CORE
```

### Repository Structure

```mermaid
flowchart TD
    ROOT["DBSutra/ (Workspace Root · Cargo.toml · Makefile · flake.nix · Packager.toml)"]
    ROOT --> CRATES["crates/"]
    ROOT --> PKG["packaging/"]
    ROOT --> DIST["dist/ (Generated macOS/Windows/Linux bundles)"]
    ROOT --> CI[".github/workflows/release.yml (Cross-platform CI)"]

    CRATES --> C1["ui/assets & ui/core (Vendored gpui-kit UI, SVG icons, SQL/JSON highlighters)"]
    CRATES --> C2["dbsutra-core (Grid memory model, multi-cell diff, DDL synthesis, autocomplete)"]
    CRATES --> C3["dbsutra-drivers (11 built-in async engines + external JSON-RPC bridge)"]
    CRATES --> C4["dbsutra-driver-sdk (Out-of-process driver trait + stdio RPC + example)"]
    CRATES --> C5["dbsutra-extensions (Sandboxed pure-Rust Rhai script host, themes, preferences)"]
    CRATES --> C6["dbsutra-app (Main GUI binary `dbsutra`, DataGrid, Editor, Designer, Console)"]

    PKG --> P1["macos/ (Info.plist, entitlements, DMG/PKG script, Homebrew cask)"]
    PKG --> P2["windows/ (WiX MSI, NSIS .exe, MSIX manifest, .rc icon, Winget YAML)"]
    PKG --> P3["linux/ (.desktop, AppStream XML, Arch PKGBUILD, RPM spec, Flatpak, AppImage, Snap)"]
    PKG --> P4["assets/ (Vector app icon dbsutra.svg)"]
```

| Path | Role |
| --- | --- |
| [`crates/ui/core`](crates/ui/core) & [`crates/ui/assets`](crates/ui/assets) | Customized GPUI components cloned from `longbridge/gpui-kit` (stripped of `webview`/`chart`/25+ unused grammars; tuned splitters, titlebar, SQL/JSON highlighting). |
| [`crates/dbsutra-core`](crates/dbsutra-core) | Compact `Value`/`GridData` storage, multi-cell & multi-row `GridSelection`, `StagedChanges` SQL generator, DDL & routine templates, `sqlparser` autocomplete. |
| [`crates/dbsutra-drivers`](crates/dbsutra-drivers) | Async drivers for PostgreSQL, MySQL, MariaDB, SQLite, libSQL, DuckDB, MongoDB, Redis, Valkey, ClickHouse, MSSQL (`rustls`, zero OpenSSL dependency). |
| [`crates/dbsutra-driver-sdk`](crates/dbsutra-driver-sdk) | JSON-RPC 2.0 stdio SDK (`ExternalDriver` trait + `serve_stdio`) and demo driver in `examples/community_driver.rs`. |
| [`crates/dbsutra-extensions`](crates/dbsutra-extensions) | Sandboxed pure-Rust **Rhai** runtime (`100k` ops cap), `extension.toml` loader, themes, custom SQL snippets, and saved UI preferences. |
| [`crates/dbsutra-app`](crates/dbsutra-app) | Native `dbsutra` desktop binary wiring workspace tabs, virtualized grid, Visual Table Designer, DDL inspector, and live Rhai console. |
| [`packaging/`](packaging) | Native platform manifests & installer scripts for macOS, Windows, and Linux; [`flake.nix`](flake.nix) for Nix; [`Packager.toml`](Packager.toml) for `cargo-packager`. |

---

## Dev Mode: Prerequisites, Build & Run

- **Toolchain**: Rust (`stable`, tested on `1.94.1`) + Cargo (`rustup` from [rustup.rs](https://rustup.rs)).
- **OS build deps**:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`). *Uses GPUI `runtime_shaders` so optional Metal Toolchain download is not required.*
  - **Windows**: Visual Studio Build Tools (MSVC C++ + Windows SDK) + CMake.
  - **Linux (Debian/Ubuntu)**:
    ```bash
    sudo apt-get update && sudo apt-get install -y \
      libfontconfig1-dev libfreetype6-dev libx11-dev libxcb1-dev \
      libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev cmake clang
    ```

```bash
# 1. Type-check all crates, tests, and driver SDK examples
make check                      # cargo check --workspace --tests --examples

# 2. Run unit & integration tests (core, SDK, SQLite/DuckDB drivers, Rhai extensions, UI)
make test                       # cargo test --workspace

# 3. Launch in Dev Mode (fast debug build + hot local iteration)
make run                        # cargo run -p dbsutra-app

# 4. Build optimized Release binary (outputs target/release/dbsutra)
make build-release              # cargo build --release -p dbsutra-app

# 5. Install locally into ~/.cargo/bin/dbsutra
cargo install --path crates/dbsutra-app --locked

# Optional: check pure-Rust network drivers only (excludes C/C++ SQLite/DuckDB)
cargo check -p dbsutra-drivers --no-default-features --features pure-rust
```

---

## Platform Builds, Installers & How to Open

### macOS (Apple Silicon `arm64` & Intel `x86_64`, macOS 11.0+)

| Task | Command / Action |
| --- | --- |
| **Build Universal `.app` / `.dmg` / `.pkg`** | `make bundle-macos-universal` *(runs `./packaging/macos/build_universal_dmg.sh universal`)* |
| **Build Host-Arch Only** | `make bundle-macos-native` *(outputs in `dist/macos/`)* |
| **Open `.app` directly** | `open dist/macos/DBSutra.app` *(if Gatekeeper warns on ad-hoc builds: `xattr -dr com.apple.quarantine dist/macos/DBSutra.app`)* |
| **Install from `.dmg`** | `open dist/macos/DBSutra-0.1.0-universal.dmg` -> drag **DBSutra.app** into **Applications** |
| **Install from `.pkg`** | `sudo installer -pkg dist/macos/DBSutra-0.1.0-universal.pkg -target /` |
| **Homebrew Cask** | Defined in [`packaging/macos/dbsutra.rb`](packaging/macos/dbsutra.rb) (`brew install --cask dbsutra` once published) |

### Windows (`x64` & `ARM64`, Windows 10/11)

```powershell
# Dev / Release executable -> open directly
cargo build --release -p dbsutra-app
.\target\release\dbsutra.exe

# Cross-compile ARM64 Windows release
rustup target add aarch64-pc-windows-msvc
cargo build --release --target aarch64-pc-windows-msvc -p dbsutra-app

# Build WiX v4 MSI installer (requires `dotnet tool install --global wix`)
wix build packaging\windows\wix\main.wxs -d TargetDir="target\release" -arch x64 -o dist\windows\DBSutra-0.1.0-x64.msi

# Build NSIS user installer (requires NSIS / makensis) -> outputs dist\windows\DBSutra-Setup.exe
makensis packaging\windows\nsis\installer.nsi
```

- **Open / Install**: Double-click `DBSutra-0.1.0-x64.msi` (or `msiexec /i dist\windows\DBSutra-0.1.0-x64.msi`) or run `dist\windows\DBSutra-Setup.exe` (installs to `%LOCALAPPDATA%\Programs\DBSutra` with Start Menu & Desktop shortcuts). MSIX (`packaging/windows/msix/AppxManifest.xml`) and Winget (`packaging/windows/winget/dev.dbsutra.DBSutra.yaml`) manifests are also included.

### Linux (`x86_64` & `aarch64`)

| Distro / Format | Build Command | Install & Open Command |
| --- | --- | --- |
| **Debian / Ubuntu (`.deb`)** | `cargo install cargo-deb && cargo deb -p dbsutra-app` | `sudo apt install ./target/debian/dbsutra_*.deb && dbsutra` |
| **Fedora / RHEL / openSUSE (`.rpm`)** | `cargo install cargo-generate-rpm && cargo build --release -p dbsutra-app && cargo generate-rpm -p crates/dbsutra-app` | `sudo dnf install ./target/generate-rpm/dbsutra-*.rpm && dbsutra` |
| **Arch / Manjaro (`makepkg`)** | `cd packaging/linux/arch && makepkg -si` | Installed cleanly via `pacman`; run `dbsutra` |
| **Nix / NixOS (`flake.nix`)** | `nix build` | Run directly with `nix run` or `./result/bin/dbsutra` (`nix develop` for dev shell) |
| **AppImage** | `make bundle-appimage` *(uses `./packaging/linux/appimage/build_appimage.sh`)* | `chmod +x dist/linux/DBSutra-*.AppImage && ./dist/linux/DBSutra-*.AppImage` *(or `./dist/linux/DBSutra.AppDir/AppRun`)* |
| **Flatpak** | `flatpak-builder --user --install --force-clean build-dir packaging/linux/flatpak/dev.dbsutra.DBSutra.yml` | `flatpak run dev.dbsutra.DBSutra` |
| **Snap** | `snapcraft` *(from repo root using `packaging/linux/snap/snapcraft.yaml`)* | `sudo snap install dbsutra_*.snap --dangerous && dbsutra` |

*(CI automation for macOS Universal, Windows MSI, and Linux `.deb`/`.rpm`/AppImage runs automatically on `v*` tags via [`.github/workflows/release.yml`](.github/workflows/release.yml).)*

---

## Using & Extending DBSutra

```mermaid
flowchart LR
    A["Launch dbsutra (Seeds SQLite Playground + DuckDB Analytics)"] --> B["Connect Engine or Double-click Table/Routine"]
    B --> C["Write SQL or Inspect JSON (Tree-Sitter Highlight + Autocomplete)"]
    C --> D["Bottom Tabs: Grid, Plan, SqlDiff, History (Multi-cell edit -> Preview -> Commit)"]
    B --> E["Right Panel: Inspector, Ddl, Customize, Extensions (Sliders + Rhai Console)"]
```

- **First Run Config & Starter Pack**: Automatically creates your OS config directory (`dev.dbsutra.DBSutra`) containing `preferences.json` and `extensions/community-starter/{extension.toml, init.rhai}`.
- **Safe Multi-Cell Edits**: Click/drag or Shift-select ranges in the DataGrid, edit inline or batch-stage changes, inspect generated transactional `UPDATE`/`INSERT`/`DELETE` statements in the **SqlDiff** tab, then commit.
- **Extend with Pure-Rust Rhai (`init.rhai`)**: Edit live inside **Extensions -> PURE-RUST RHAI CONSOLE** or drop a folder under `<config_dir>/extensions/<my-ext>/`:
  ```rhai
  // extension.toml: kind = "rust_script", entry_script = "init.rhai"
  dbsutra::log("Loaded custom extension!");
  dbsutra::register_snippet("sql", #{
      trigger: "pg_locks",
      label: "pg_locks (Active PostgreSQL Locks)",
      body: "SELECT pid, state, query FROM pg_stat_activity WHERE state <> 'idle';"
  });
  dbsutra::ui_set_defaults(#{ theme: "dbsutra-darcula", font_size: 13.5, row_height: 28.0 });
  ```
- **Add Community Database Drivers (`dbsutra-driver-sdk`)**: Implement `dbsutra_driver_sdk::ExternalDriver` (`serve_stdio`) in Rust (see [`community_driver.rs`](crates/dbsutra-driver-sdk/examples/community_driver.rs), test building with `cargo build -p dbsutra-driver-sdk --examples`) and register the binary under `[driver]` in `extension.toml`.
