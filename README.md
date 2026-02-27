# cloudflare-cli

`cloudflare-cli` is a Rust workspace for Cloudflare tooling.

- `crates/cli`: CLI wrapper around [`cloudflare-rs`](https://github.com/cloudflare/cloudflare-rs/tree/master)
- `crates/cloudflare-api`: progenitor-based crate for OpenAPI-generated API definitions

The implementation follows patterns from upstream examples (`cloudflare-examples/src/main.rs`) and uses the blocking API client.

## Setup

Build:

```bash
cargo build --workspace
```

You must provide one of the supported auth methods:

1. API token
   - Flag: `--api-token`
   - Env: `CLOUDFLARE_API_TOKEN`
2. Global API key
   - Flags: `--email` and `--api-key`
   - Env: `CLOUDFLARE_EMAIL`, `CLOUDFLARE_API_KEY`
3. User service key
   - Flag: `--service-key`
   - Env: `CLOUDFLARE_SERVICE_KEY`

Optional:

- `--api-base-url` / `CLOUDFLARE_API_BASE_URL` to target a custom Cloudflare API base URL.

## Available Services in cloudflare-rs

The upstream crate currently exposes these service groups:

- `account`
- `ai`
- `argo_tunnel`
- `cfd_tunnel`
- `dns`
- `load_balancing`
- `r2`
- `workers`
- `workerskv`
- `zones`

## Implemented Commands in this CLI

The baseline is intentionally scoped to three subapplications while the structure is stabilized:

- `zones`
- `dns`
- `workers`

Other service groups from `cloudflare-rs` will be added in later iterations.

### Zones

```bash
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" zones list
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" zones list --name example.com --status active
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" zones get --zone-id <ZONE_ID>
```

### DNS

```bash
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" dns list --zone-id <ZONE_ID>
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" dns create-txt --zone-id <ZONE_ID> --name _acme-challenge.example.com --content "token-value" --ttl 120
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" dns delete --zone-id <ZONE_ID> --record-id <RECORD_ID>
```

### Workers Routes

```bash
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" workers routes list --zone-id <ZONE_ID>
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" workers routes create --zone-id <ZONE_ID> --pattern "example.com/*" --script my-worker
cargo run -p cloudflare-cli -- --api-token "$CLOUDFLARE_API_TOKEN" workers routes delete --zone-id <ZONE_ID> --route-id <ROUTE_ID>
```

## Verification

```bash
cargo check --workspace
cargo test --workspace
cargo build --workspace
```

## Progenitor Static Generation

The `crates/cloudflare-api` crate uses a static generated source file (`src/generated.rs`) with progenitor's builder-style interface.

1. Install cargo-progenitor:

```bash
cargo install cargo-progenitor
```

2. Generate from schema (JSON or YAML):

```bash
scripts/generate-cloudflare-api.sh crates/cloudflare-api/openapi/cloudflare.openapi.json
```

This runs `cargo progenitor --interface builder` and updates `crates/cloudflare-api/src/generated.rs`.

Default input is the git submodule schema path: `crates/cloudflare-api/schema/openapi.json`.
