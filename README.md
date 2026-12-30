# squarecloud-rs

[![Crates.io](https://img.shields.io/crates/v/squarecloud.svg)](https://crates.io/crates/squarecloud)
[![Docs.rs](https://docs.rs/squarecloud/badge.svg)](https://docs.rs/squarecloud)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/robert-nogueira/squarecloud-rs/actions/workflows/general.yaml/badge.svg)](https://github.com/robert-nogueira/squarecloud-rs/actions/workflows/general.yaml)

A lightweight, idiomatic, async Rust client for the [SquareCloud](https://squarecloud.app) API. Deploy applications, manage files and environment variables, provision databases, take snapshots, organize workspaces, and store objects in Blob Storage, with compile-time type safety and zero-cost async through Tokio.

## Installation

```toml
[dependencies]
squarecloud = "0.6"
tokio = { version = "1", features = ["full"] }
```

### TLS backend

HTTPS goes through `reqwest` with the system TLS library by default
(`native-tls`, which is OpenSSL on Linux). For a pure Rust stack, for
example a static musl build, switch to `rustls-tls` (available from 0.5.2):

```toml
[dependencies]
squarecloud = { version = "0.6", default-features = false, features = ["rustls-tls"] }
```

Keep `default-features = false`: with the defaults still on, `rustls-tls`
is the one used, but OpenSSL is still compiled and linked, which defeats a
static build. `rustls-tls` trusts the Mozilla root certificates bundled
into the binary, not the operating system's store, so a CA installed only
on the machine (for example by a TLS-inspecting proxy) is not trusted.

## Configuration

`Client::new` takes your API token directly. The crate never reads the environment or any file on its own. Source the token however you like, e.g. from an environment variable:

```env
API_TOKEN=your_squarecloud_api_token
```

## Quick start

```rust
use squarecloud::Client;

#[tokio::main]
async fn main() {
    let client = Client::new(std::env::var("API_TOKEN").expect("API_TOKEN not set"));

    let me = client.me().await.unwrap();
    println!("Logged in as {} ({})", me.user.name, me.user.email);

    let status = client.app("application_id").status().await.unwrap();
    println!("CPU: {}  RAM: {}", status.cpu, status.ram);
}
```

Resource factories (`app`, `database`, `workspace`, `blob`) borrow the client and clone it internally; the underlying connection pool is shared, so clones are cheap and the client stays usable.

## Error handling

Every method returns `ApiError<C>`, where `C` is the error-code enum of the route it calls, named after the route (`PostAppStartError` for `POST /apps/{app_id}/start`): you only ever match codes your call can actually return. Codes the catalogue does not know yet are preserved in an `Unknown` variant with the raw wire string.

```rust
use squarecloud::{ApiError, Client, errors::PostAppStartError};

match client.app("application_id").start().await {
    Ok(_) => println!("app started"),
    Err(ApiError::Transport(e)) => eprintln!("request failed: {e}"),
    Err(ApiError::Service { code }) => match code {
        PostAppStartError::AppNotFound => eprintln!("no such app"),
        PostAppStartError::Unknown(raw) => eprintln!("uncatalogued code: {raw}"),
        other => eprintln!("start rejected: {other:?}"),
    },
    Err(ApiError::Http { status, .. }) => eprintln!("HTTP {status} without an API code"),
    Err(other) => eprintln!("start failed: {other}"),
}
```

`Transport` covers a network failure, a success reply that does not decode into the expected type, or a request that could not be built. `Http` carries the status and body of an error reply that is not an API error envelope, such as the HTML page a proxy returns with a 502. `ApiError` is `#[non_exhaustive]`, hence the last arm. `ApiError::is_retryable()` tells whether sending the same request again can help.

Functions that compose calls to several routes can return the type-erased default `ApiError` and propagate everything with `?`; the erased code still compares against typed variants and strings:

```rust
use squarecloud::{ApiError, Client};

async fn ensure_running(client: &Client, id: &str) -> Result<(), ApiError> {
    let app = client.app(id);
    app.list_envs().await?; // ApiError<GetAppEnvsError>
    app.start().await?;     // ApiError<PostAppStartError>
    Ok(())
}
```

The catalogue is kept in sync with the live OpenAPI spec by a contract test, in both directions: a code the spec documents for a route must be in that route's enum, and a code the enum lists must be documented for the route (or be one kept from an earlier version). Upstream renames surface as test failures instead of silent `Unknown`s. The Blob Storage enums follow its documentation, which the test cannot read.

## Dates and times

Timestamps are [`jiff::Timestamp`](https://docs.rs/jiff/1/jiff/struct.Timestamp.html) values, and the crate re-exports `jiff` as `squarecloud::jiff`. The network methods take a time window as a `Timestamp` or a `jiff::ZonedDateTime`:

```rust
use squarecloud::jiff::{SignedDuration, Timestamp};

let end = Timestamp::now();
let logs = client.app("application_id").network_logs(end - SignedDuration::from_hours(24), end).await?;
```

The re-export is built without time-zone data, so a `ZonedDateTime` made through it is in UTC. To work in local or named zones (`in_tz("America/Sao_Paulo")`), add `jiff = "1"` with its default features to your own `Cargo.toml`; Cargo merges the features and the re-export gains them too.

## Realtime log streaming

`AppResource::realtime()` returns a live SSE stream of log, status, and system events:

```rust
use futures_util::StreamExt;
use squarecloud::{Client, RealtimeEvent};

#[tokio::main]
async fn main() {
    let client = Client::new(std::env::var("API_TOKEN").expect("API_TOKEN not set"));
    let mut stream = client.app("application_id").realtime();
    while let Some(event) = stream.next().await {
        match event.unwrap() {
            RealtimeEvent::Log { stream, line } => println!("[log:{stream:?}] {line}"),
            RealtimeEvent::System(msg) => println!("[system] {msg}"),
            RealtimeEvent::Status(status) => println!("[status] cpu={}", status.cpu),
            other => println!("[other] {other:?}"),
        }
    }
}
```

## Examples

The [`examples/`](examples/) directory contains one file per method, organized by resource:

| Folder | Covers |
|---|---|
| [`apps/`](examples/apps/) | info, status (formatted and raw), logs, realtime stream, metrics (24 hours and 7 days), start/stop/restart, commit, delete, network (including outbound connections), domains, load balancers |
| [`env/`](examples/env/) | list, upsert, overwrite, delete |
| [`files/`](examples/files/) | list, read, write, move, delete |
| [`snapshots/`](examples/snapshots/) | create, list, restore |
| [`deployments/`](examples/deployments/) | current deploy, history, webhook integration, GitHub App link |
| [`database/`](examples/database/) | full lifecycle: create, status (formatted and raw), metrics (24 hours and 7 days), credentials, snapshots, delete |
| [`workspaces/`](examples/workspaces/) | create, rename and icon, shared databases, members (invite with a deadline, update group, alerts and deadline), shared apps, status of shared resources, leave, delete |
| [`blob/`](examples/blob/) | upload (including files of up to 10 GiB in parts), list and folders, delete (one or many), info, make private, rename, download links, account stats, prefix rules, upload tokens, share links, S3 credentials |

```sh
cargo run --example me
cargo run --example error_handling -- <app_id>
cargo run --example app_status -- <app_id>
cargo run --example app_realtime -- <app_id>
cargo run --example database_info -- <db_id>
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT
