# joai--sdks

Official JoAi API SDKs with enforced cross-language parity.

- `typescript/` — `@joai/sdk`
- `rust/` — `joai-sdk` crate used by native apps (including Rune apps in `joai--apps`)
- `tools/` — surface extraction and the parity gate; generated manifests and reports go to gitignored `contract/`

## Parity

`tools/extract-surface.mjs` and `tools/extract-rust-surface.mjs` generate `contract/parity.json` and `contract/rust-parity.json` (gitignored), compared by `tools/check-parity.mjs`; CI uploads `contract/parity-report.json` and fails unless every TypeScript resource/method is present in Rust (current: 844/844 methods across 87 resources, 100%). Rust resource methods live in `rust/src/resources/api.rs`, with multipart/binary/local helpers in `rust/src/resources/extras.rs`. `rust/tests/conformance.rs` checks every method's HTTP method, path and body against the TypeScript SDK's request shapes.

## Scripts

```sh
npm --prefix typescript install
npm --prefix typescript run build
npm --prefix typescript test -- --runInBand

npm run parity:check

cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```
