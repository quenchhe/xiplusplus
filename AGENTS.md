# x++

An interpreter for the x++ language, written in Rust.
Usage: `xpp run script.xpp`

## Source of truth
Read docs/SPEC.md before changing language behavior.
If something isn't specified, ask; don't invent syntax.

## Commands
- Build: `cargo build`
- Run: `cargo run -- run examples/hello.xpp`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt`
- Release build: `cargo build --release` (output in target/release/)

## Architecture
source → lexer → parser → AST → tree-walking evaluator
One module per stage in src/.

## Rules
- Errors report line and column; no panics on user input.
- Each new feature needs tests and a script in examples/.
- Done means build, tests, clippy and fmt all pass.

## Binary and releases
- The binary is named `xpp`.
- Releases: use `dist` with GitHub Actions, publishing to GitHub Releases.
- Targets: Windows x64, macOS (ARM64, x64), Linux (x64, ARM64, musl).
- Statically link the C runtime on Windows (crt-static).
- No paid services and no code signing.
- Never push a tag or publish a release without asking me.