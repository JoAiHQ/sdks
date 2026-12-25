# joai--sdks — agent rules

This repository contains the official public JoAi API SDKs:

- `typescript/` — `@joai/sdk` (TypeScript/JavaScript, published to npm)
- `rust/` — `joai-sdk` (Rust crate, published to crates.io)
- `tools/` — surface extraction and the cross-language parity gate

## HARD RULE: Keep the documentation up to date

Documentation is part of the SDK contract. **Every change to the public surface must update the docs in the same change** — do not defer docs to a follow-up PR.

The documentation lives in all of these places and must stay consistent:

1. **`README.md`** — root repo overview, package matrix, quick starts, configuration, common patterns, parity/dev/release instructions
2. **`typescript/README.md`** — published on npm as the `@joai/sdk` package README
3. **`rust/README.md`** — published on crates.io as the `joai-sdk` crate README
4. **`../joai--docs/sdks/index.md`** — JoAi docs SDK overview
5. **`../joai--docs/sdks/typescript.md`** — full TypeScript guide in the JoAi documentation site
6. **`../joai--docs/sdks/rust.md`** — full Rust guide in the JoAi documentation site
7. **`../joai--docs/.vitepress/config.mts`** — keep the SDK pages in the docs sidebar when adding pages

Also update related docs cross-links when relevant:

- `../joai--docs/api.md` and `../joai--docs/developers.md` link to `/sdks/`
- `../joai--docs/warps/sdks.md` is for Warps SDKs; keep the JoAi API SDKs distinct from it

## What requires a docs update

Update the affected docs whenever you change any of the following:

- A resource, method, parameter, request body, response type or error shape
- Authentication or token flows (API tokens, PKCE, portal sessions, native session exchange)
- Client configuration (`apiToken`, `team`, `env`, `locale`, `agentAuthKey`, `cartToken`, `cache`, `customFetch`, `credentials`, headers, base URLs)
- BFF/subpath exports (`@joai/sdk/bff`, `@joai/sdk/server`) or guest cart behavior
- Client helpers (`withTeam`, `skipCache`, `clearCache`, subscriptions, asset downloads)
- Runtime requirements, package entry points, install commands or dependency requirements
- Parity tooling, test/development commands, release tags, publishing secrets/workflows
- Any breaking change — call it out clearly and update the TypeScript + Rust docs and changelog

Document **both** languages when a feature applies to both. If a feature is TypeScript-only (cache, BFF, guest carts, browser auth helpers) or Rust-only (`base_url_override`, `download_asset`), say so explicitly.

## Documentation quality rules

- Examples must match the real exported names and signatures. Check the source before writing an example; never invent methods, options or response fields.
- Use environment variables for tokens in examples (`process.env.JOAI_API_TOKEN`, `std::env::var("JOAI_API_TOKEN")`); never include real tokens, secrets or private endpoints.
- Keep the TypeScript and Rust docs aligned on concepts, terminology and configuration names.
- Keep the published package READMEs (`typescript/README.md`, `rust/README.md`) focused on installing and using that package; keep the root README and docs site pages as the complete overview.
- Keep links valid and relative paths accurate (`@joai/sdk/bff`, `@joai/sdk/server`, `/sdks/typescript`, `/sdks/rust`, etc.).
- Keep the changelog current for public changes where appropriate (`typescript/CHANGELOG.md`, Rust release/tag notes).

## Required workflow for API surface changes

1. Update TypeScript resource source and tests.
2. Mirror the method in `rust/src/resources/api.rs` (or `rust/src/resources/extras.rs` for multipart/binary/local helpers) and update `rust/tests/conformance.rs`/`sdk.rs` as needed.
3. Update all affected docs listed above in the same change.
4. Verify:
   ```sh
   npm --prefix typescript install
   npm --prefix typescript run build
   npm --prefix typescript test -- --runInBand
   cargo test --manifest-path rust/Cargo.toml
   cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
   npm run parity:check
   ```
5. Keep generated parity artifacts (`contract/`) gitignored; never commit them.
6. Do not publish packages, push release tags or add repository secrets unless explicitly asked.

## Repository boundaries

- Keep `joai-sdk` self-contained: no dependency on the TypeScript source at runtime; parity is verified by tooling and conformance tests.
- Never commit `node_modules`, `target/`, `typescript/dist/` or generated `contract/` files.
- Never weaken the parity gate to make CI pass; fix the missing language surface or update both sides together.
