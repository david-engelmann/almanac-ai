# Contributing to almanac

Thank you for contributing to `almanac-ai`. Read [README.md](README.md), [docs/DESIGN.md](docs/DESIGN.md), and [docs/FINDINGS.md](docs/FINDINGS.md) before making changes so every pull request preserves the determinism and gate guarantees of the repository.

## Toolchain

Install Rust `1.88` or newer (pinned to `1.100.0` in [rust-toolchain.toml](rust-toolchain.toml)), plus `wasm32-unknown-unknown`, `wasm-pack`, and `mdbook` when working on the WASM playground or operator handbook.

## Local gate

Every pull request must pass the full local gate with zero warnings.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --locked --no-deps
cargo check --locked -p almanac-core --target wasm32-unknown-unknown --lib
cargo test --manifest-path playground/Cargo.toml
python3 scripts/media/render_assets.py --check
```

## Copy and hygiene rules

- Keep output deterministic, sorted, and free of wall-clock timestamps inside `almanac-core`.
- Keep `almanac-core` free of network and filesystem calls.
- Avoid em dashes and en dashes across tracked docs, code, and SVG assets.
- Never include real credentials or private host details in fixtures or tests.

## Security disclosures

Do not open public issues for suspected vulnerabilities. Follow [SECURITY.md](SECURITY.md).
