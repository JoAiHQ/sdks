# JoAi SDKs

Official SDKs for the [JoAi](https://joai.ai) API — build apps, integrations, storefronts, agents and automations with typed access to teams, contacts, commerce, courses, appointments, staff, media and the rest of the JoAi platform.

Every API method exists in both languages with enforced cross-language parity.

## Packages

| Package | Language | Runtime | Entry points |
| --- | --- | --- | --- |
| [`@joai/sdk`](./typescript) | TypeScript / JavaScript | Node.js 20+, modern browsers, edge runtimes | `@joai/sdk`, `@joai/sdk/bff`, `@joai/sdk/server` |
| [`joai-sdk`](./rust) | Rust | Tokio async | `joai_sdk` |

Current surface: **86 resources / 871 methods**, with 100% TypeScript ↔ Rust parity verified in CI.

## Installation

### TypeScript

```sh
npm install @joai/sdk
```

```ts
import { createClient } from '@joai/sdk'

const joai = createClient({
  apiToken: process.env.JOAI_API_TOKEN,
  team: 'my-team',
  env: 'mainnet',
  locale: 'en',
})

const teams = await joai.teams.list()
if (!teams.ok) throw new Error(teams.body?.message ?? 'JoAi request failed')
console.log(teams.data)
```

### Rust

```sh
cargo add joai-sdk serde_json tokio --features tokio/macros,tokio/rt-multi-thread
```

```rust
use joai_sdk::{JoAiClient, JoAiClientConfig};

#[tokio::main]
async fn main() -> joai_sdk::Result<()> {
    let client = JoAiClient::new(JoAiClientConfig {
        api_token: Some(std::env::var("JOAI_API_TOKEN").unwrap()),
        team: Some("my-team".into()),
        locale: Some("en".into()),
        ..Default::default()
    })?;

    let teams = client.teams().list().await?;
    println!("{teams:?}");

    let today = client.staff().me_today(None).await?;
    println!("{today:?}");
    Ok(())
}
```

## Authentication and configuration

| Option | TypeScript | Rust | Notes |
| --- | --- | --- | --- |
| API token | `apiToken` | `api_token` | Sent as `Authorization: Bearer …` |
| Team scope | `team` | `team` | Sent as `X-Team`; requests are scoped to that team |
| Environment | `env` | `env` | `mainnet`, `testnet`, `devnet`; TypeScript also supports `local` |
| Locale | `locale` | `locale` | Sent as `Accept-Language` |
| Agent auth | `agentAuthKey` | `agent_auth_key` | Sent as `X-Agent-Auth-Key` |
| Base URL | — | `base_url_override` | Override the derived API base URL |
| Cart token | `cartToken` | — | `X-Cart-Token` for guest carts (TypeScript) |
| Fetch/cache options | `customFetch`, `credentials`, `cache` | — | Browser/edge transport and GET cache controls |

Keep API tokens on the server. In browsers, prefer a same-origin BFF (see `@joai/sdk/bff` and `@joai/sdk/server`) or the short-lived token flows exposed by `client.auth`.

All methods return a typed response/result. TypeScript responses are `IAppResponse<T>` values (`ok`, `data`, `errors`, `original`); Rust methods return `joai_sdk::Result<T>` with concrete response models from `joai_sdk::types` and surface API failures as `joai_sdk::Error::Api { status, message, body }`.

## Common patterns

### Staff and workforce

```ts
// Employee self-service
const today = await joai.staff.meToday()
const shift = await joai.staff.meClock({
  type: 'clock_in',
  clientUuid: crypto.randomUUID(),
})
const absences = await joai.staff.meAbsences({ year: 2026 })

// Manager operations
const teamShifts = await joai.staff.listShifts('my-team', {
  from: '2026-12-01',
  to: '2026-12-31',
})
```

```rust
let entry = client
    .staff()
    .me_clock(serde_json::json!({
        "type": "clock_in",
        "clientUuid": "local-idempotency-key"
    }))
    .await?;
println!("{}", entry.occurred_at);
```

### Team scoping without mutating the client

```ts
const otherTeam = joai.withTeam('other-team')
const scoped = await otherTeam.contacts.list()
```

```rust
let other = client.with_team(Some("other-team".into()));
```

### Downloads and assets

Rust's `download_asset` fetches absolute asset URLs (team logos, public media) with a timeout and size limit. It never sends the JoAi bearer token to third-party hosts.

```rust
let bytes = client.download_asset(logo_url, 2 * 1024 * 1024).await?;
```

### Browser auth handoff and BFF

The TypeScript SDK includes PKCE helpers for hosted login and a same-origin BFF layer so your server keeps the bearer token in an HttpOnly cookie:

```ts
import { createBffFetch } from '@joai/sdk/bff'
import { createBffSessionCodec, handleBffProxy } from '@joai/sdk/server'
```

- `@joai/sdk` is browser-safe.
- `@joai/sdk/bff` provides `createBffFetch` for browser requests routed through your BFF.
- `@joai/sdk/server` is Node-only and provides the encrypted session cookie codec and allowlisted proxy handler.
- `createAppAuthRequest` / `exchangeAppAuthCode` implement the PKCE app authorization-code flow; `beginBrowserAppAuth` / `completeBrowserAppAuth` handle browser redirects and session storage.

See [`typescript/README.md`](./typescript/README.md) for the full TypeScript guide.

### Caching and guest carts (TypeScript)

```ts
const client = createClient({
  env: 'mainnet',
  cartToken: guestToken, // merges into the user cart after login
  cache: { enabled: true, defaultTtl: 30_000 },
})

await client.skipCache.meetings.listUpcoming() // bypass cached GETs
client.clearCache()
```

### Proposal payment schedules

Create or update a proposal with a milestone payment schedule, and trigger a manual milestone on the accepted quote:

```ts
const proposal = await joai.proposals.create({
  contactId: 'contact_1',
  title: 'Website relaunch',
  items: [{ id: 'service_1', type: 'service' }],
  paymentMilestones: [
    { label: 'Deposit', percentageBasisPoints: 3000, trigger: 'on_acceptance', dueDays: 14 },
    { label: 'Final payment', percentageBasisPoints: 7000, trigger: 'manual', dueDays: 14 },
  ],
})

if (proposal.ok) {
  console.log(proposal.data.paymentMilestones)
}

const triggered = await joai.orders.triggerPaymentMilestone('quote_1', 'milestone_1')
const rescheduled = await joai.orders.updatePaymentSchedule('quote_1', [
  { label: 'Deposit', percentageBasisPoints: 3000, trigger: 'on_acceptance', dueDays: 7 },
  { label: 'Final payment', percentageBasisPoints: 7000, trigger: 'manual', dueDays: 7 },
])
if (triggered.ok) console.log(triggered.data.paymentMilestones)
```

```rust
use serde_json::json;

let proposal = client
    .proposals()
    .create(json!({
        "contactId": "contact_1",
        "title": "Website relaunch",
        "items": [{"id": "service_1", "type": "service"}],
        "paymentMilestones": [
            {"label": "Deposit", "percentageBasisPoints": 3000, "trigger": "on_acceptance", "dueDays": 7},
            {"label": "Final payment", "percentageBasisPoints": 7000, "trigger": "manual", "dueDays": 7}
        ]
    }))
    .await?;

let quote = client
    .orders()
    .trigger_payment_milestone(json!("quote_1"), json!("milestone_1"))
    .await?;
let rescheduled = client
    .orders()
    .update_payment_schedule(
        json!("quote_1"),
        json!([
            {"label": "Deposit", "percentageBasisPoints": 3000, "trigger": "on_acceptance", "dueDays": 7},
            {"label": "Final payment", "percentageBasisPoints": 7000, "trigger": "manual", "dueDays": 7}
        ]),
    )
    .await?;
println!("{:?}", quote.payment_milestones);
```

### Document signing

```ts
// Team side: attach a PDF, collect signers and send the request
const draft = await joai.documents.attachSigningSource(documentId, mediaId)
await joai.documents.addSigner(documentId, { name: 'Anna', email: 'anna@example.test', role: 'external' })
const sent = await joai.documents.sendForSigning(documentId, { typedSignature: 'Maria' })

// Public signer: no API token required
const publicClient = createClient({ env: 'mainnet' })
const state = await publicClient.documents.getSigningState(signerToken)
await publicClient.documents.requestSigningOtp(signerToken)
const signed = await publicClient.documents.signPublic(signerToken, {
  otp: '123456',
  typedSignature: 'Anna',
  consent: true,
})
```

### Document signing

```rust
use serde_json::json;

let draft = client
    .documents()
    .attach_signing_source(json!(document_id), json!(media_id))
    .await?;
client
    .documents()
    .add_signer(
        json!(document_id),
        json!({"name": "Anna", "email": "anna@example.test", "role": "external"}),
    )
    .await?;
let sent = client
    .documents()
    .send_for_signing(json!(document_id), Some(json!({"typedSignature": "Maria"})))
    .await?;

let state = public_client
    .documents()
    .get_signing_state(json!(signer_token))
    .await?;
public_client
    .documents()
    .request_signing_otp(json!(signer_token))
    .await?;
let signed = public_client
    .documents()
    .sign_public(
        json!(signer_token),
        json!({"otp": "123456", "typedSignature": "Anna", "consent": true}),
    )
    .await?;
```

## Repository layout

```
typescript/     @joai/sdk source, types, tests and build config
rust/           joai-sdk crate, generated resource surface, conformance tests
tools/          surface extraction and parity gate scripts
.github/        CI and tag-driven release workflows
```

Rust resource methods live in `rust/src/resources/api.rs`, mirroring the TypeScript-generated surface with typed response models in `rust/src/types.rs` (`joai_sdk::types`). Hand-written multipart, download and helper methods live in `rust/src/resources/extras.rs`; typed helpers for auth, teams and staff are in their own modules.

## Development

```sh
# TypeScript
npm --prefix typescript install
npm --prefix typescript run build
npm --prefix typescript test -- --runInBand

# Rust
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings

# Cross-language parity (must stay at 100%)
npm run parity:check
```

`parity:check` extracts the public surface of both SDKs into gitignored `contract/` files and fails if any TypeScript resource or method is missing from Rust. When adding an API method:

1. Add/update the TypeScript resource and its tests.
2. Mirror the method in `rust/src/resources/api.rs` (or `extras.rs` for multipart/binary helpers).
3. Keep request shape and response conventions aligned with `rust/tests/conformance.rs`.
4. Run both test suites and `npm run parity:check`.

## Releasing

Releases are tag-driven through `.github/workflows/release.yml`:

- `typescript-vX.Y.Z` (or `vX.Y.Z`) builds, tests, checks parity and publishes `@joai/sdk`
- `rust-vX.Y.Z` (or `vX.Y.Z`) builds, tests, checks parity and publishes `joai-sdk`

Release jobs use repository secrets `NPM_TOKEN` and `CARGO_REGISTRY_TOKEN`. Changes to the public SDK surface should be reflected in the changelog and versioned before tagging.

## License

MIT
