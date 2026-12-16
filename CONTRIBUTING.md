# Contributing

## Prerequisites

- Rust 1.99+ (edition 2024)
- [pre-commit](https://pre-commit.com/): enforces formatting, clippy, and commit conventions
- A [SquareCloud](https://squarecloud.app) account and API token (integration tests only)

## Setup

```sh
git clone https://github.com/robert-nogueira/squarecloud-rs
cd squarecloud-rs
pre-commit install --hook-type commit-msg --hook-type pre-commit
```

For integration tests, copy `.env.test.example` to `.env.test` and fill in your token:

```sh
cp .env.test.example .env.test
# edit .env.test and set API_TOKEN
```

## Running tests

```sh
# Unit and internal tests (no credentials needed)
cargo test --lib

# Mock tests: isolated behavior, no real API calls
cargo test-mock

# Integration tests: hits the real SquareCloud API, runs sequentially to avoid rate limits
cargo test-integration

# Contract tests: validates implemented endpoints against the OpenAPI spec
cargo test-contract
```

## Checks

The pre-commit hooks run automatically on every commit:

```sh
pre-commit run --all-files   # run manually against all files
cargo fmt --check            # formatting (max 79 chars, see rustfmt.toml)
cargo clippy -- -D warnings  # lints
```

## Scheduled checks

The `Contract` workflow runs `cargo test-contract` every day and can also be
started by hand from the Actions tab. It needs no credentials: it only
downloads the public OpenAPI spec. SquareCloud changes the spec without
notice, so a failure usually means the API moved, not that the crate broke.
The job then opens an issue labeled `spec-drift`, or comments on the one
already open. Close it once the crate matches the spec again. A build error
or a failed download fails the run without touching the issue. Set
`SQUARECLOUD_OPENAPI_SPEC` to a downloaded copy of the spec to run the
contract tests against it instead of the live one.

The contract tests also list the response fields the spec documents that
the crate's types do not read yet. That list never fails the run: the job
posts it on a second `spec-drift` issue, "Response fields the crate does not
read yet", and comments again only when the list changes or empties. To
see it locally, run `cargo test-contract fields -- --nocapture`, or set
`SQUARECLOUD_FIELD_REPORT` to a file to write it there.

GitHub turns scheduled workflows off after 60 days without activity in the
repository; turn it back on from the Actions tab if that happens.

## Releases

The `Semver` job runs on `main` and on pull requests to it. It compares the
public API with the latest version on crates.io and fails when a breaking
change is not matched by the version in `Cargo.toml`. To run it locally:

```sh
cargo install cargo-semver-checks --locked
cargo semver-checks check-release
```

## Commit convention

Commits follow `cz-conventional-gitmoji` (enforced by the commit-msg hook):

```
<emoji> <type>(<scope>): <description>
```

Use `git cz` or `cz commit` to get an interactive prompt. Common types: `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `ci`.

## Pull requests

- Open a PR against `main`
- All CI jobs (fmt, clippy, tests, doc) must pass
- Integration tests are not run in CI (require credentials); cover new endpoints with mock tests instead (`cargo test-mock`)
- One logical change per PR; keep the scope focused
