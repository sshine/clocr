# clocr

`clocr` counts code, comment, and blank lines by language. It is a fork of
[ltoddy's `cloc`](https://github.com/ltoddy/rust-projects/tree/main/apps/cloc),
reworked as a library with a thin command-line front-end.

The CLI keeps ltoddy's options and table output:

```console
$ cargo run --release -p clocr-cli -- ~/Projects/nursery/dashboard
LANGUAGE    FILES     SIZE  BLANK  COMMENT   CODE   SHARE
Rust           31  166.7 KB    640      505  4,093   55.1%
...
Total          70  838.5 KB    898      763  7,425  100.0%
70 files, 0 skipped
```

By default file accounting follows `cloc`:

- hidden files and directories are included, except VCS metadata (`.git`, `.hg`, `.svn`);
- `.gitignore` is not honored unless requested;
- empty files are skipped;
- files with identical contents are counted once;
- shebang lines count as code;
- a block-comment opener with no matching closer is handled as code.

All of these are configurable through `ScanOptions` and `ScanOptions` defaults can be
overridden by library consumers.

## Library

```rust
use clocr::{Report, ReportOptions, ScanOptions, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scan = Scanner::new(ScanOptions::default()).scan(".")?;
    let report = Report::new(".", scan);
    let mut stdout = std::io::stdout().lock();
    report.render_table(&ReportOptions::default(), &mut stdout)?;
    Ok(())
}
```

Lower-level entry points are also available:

- `LanguageRegistry::builtin()` for extension, filename, and shebang detection;
- `count_lines(&str, &Language)` and `classify_lines(&str, &Language)` for counting a
  buffer without touching the filesystem;
- `Scanner` / `ScanOptions` for parallel directory walking and scanning, with an
  optional per-file callback for progress.

## Workspace layout

- `crates/clocr` — library crate with language definitions, scanner, and report rendering.
- `crates/clocr-cli` — `clocr` binary with clap arguments and indicatif progress display.
- `nix/` — dendritic flake-parts modules for systems, pinned Rust overlay, devshell,
  treefmt, and package outputs.

## Development

```console
nix develop
just ci
just compare-cloc ~/Projects/nursery/dashboard
```

Or without Nix:

```console
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --release --workspace
```

The Nix flake exposes `nix build`, `nix run`, and `nix develop`.

## License

MIT. See `LICENSE`; the original ltoddy `cloc` copyright is retained alongside the
fork's copyright.
