# Xi Plus Plus

The first CCCP-compliant programming language !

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
