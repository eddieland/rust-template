# AGENTS.md

Guidance for coding agents working in this repository. Humans should read it too.

Read `README.md` first: what the crate is for and how to work on it.

## How to work

- Small PRs. One concern per PR. Conventional commit messages.
- A change to what other projects or users rely on (the command's flags, output and exit codes, the library's public
  API) says so in its PR.
- When unsure, prefer the smaller change and leave a note in the PR. Do not invent requirements.
- Never edit `.github/workflows/` unless the task is about CI, and say so in the PR.

## Commands

The toolchain is pinned in `rust-toolchain.toml`. This is the full check, the same one CI runs:

```sh
make check
```

`make format` reformats in place. `make deny` checks advisories, licenses and crate sources and needs `cargo-deny`.

## Code conventions

- Lints live in `[workspace.lints]` in `Cargo.toml`. CI denies every warning. Silence one locally with
  `#[expect(lint, reason = "...")]`, never `#[allow]`, and never by loosening `Cargo.toml` without saying why.
- No `unsafe`. No `unwrap()` outside tests: return an error, or `expect("why this cannot fail")`.
- Every public item has a doc comment. A function that returns `Result` has an `# Errors` section, and one that can
  panic a `# Panics` section.
- The library (`src/lib.rs`) holds the logic. `src/main.rs` only parses arguments with clap, calls the library, prints,
  and returns an `ExitCode`.
- Errors are enums that implement `Display` and `std::error::Error`. Add `thiserror` when there are several.
- A new dependency needs a reason in its PR, a license `deny.toml` allows, and crates.io as its source.
- Maximum line length is 120 characters, for code (`rustfmt.toml`) and prose alike.

## Tests

- Integration tests in `tests/` call the public API. Unit tests sit in a `#[cfg(test)] mod tests` beside the code.
- Every `assert!` and `assert_eq!` carries a message saying what it checks.
- No network in tests.
