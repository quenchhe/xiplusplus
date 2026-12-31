# Xi Plus Plus

The first CCCP-compliant programming language !

## Website

Visit the [x++ showcase site](https://quenchhe.github.io/xiplusplus/) for an
introduction, script examples, and release downloads.

## Build

```powershell
cargo build
```

## Run

```powershell
cargo run -- run examples/hello.xpp
```

The output binary is named `xpp`.

## Test

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
