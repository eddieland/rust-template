# AGENTS.md

Instructions for any agent working in this repository. Humans should read it too.

Read `README.md` first: what the crate is for and how to work on it.

## Commands

The toolchain is pinned in `rust-toolchain.toml`; rustup installs it on first use.

```sh
make check                    # the full check, as in CI: fmt, clippy, doc and test, every warning an error
make format                   # reformat in place
cargo test <part of a name>   # one test; `cargo test --test <file>` runs one file of tests/
cargo run -- <args>           # run it
cargo build --release         # the release binary
make deny                     # advisories, licenses and crate sources: run it when a dependency changes
```

`make` alone lists the targets. `make deny` needs `cargo install cargo-deny`.

## How to work

- Work on a branch and open a pull request; never push to `main`. One concern per pull request, kept small.
- Pull requests are squash-merged, and the title (or a single commit's subject) becomes the commit on `main`: give
  both the same words, ones a person can read, with a conventional commit prefix (`feat:`, `fix:`, `docs:`).
- Before you open one, run `make check`. Say in it what changed, how you checked it and what you could not check.
- Open it as a draft. A fresh reviewer (an agent that did not write it) reads the diff, and its findings are settled,
  before it merges. Leave merging to Eddie unless he says otherwise.
- Record in the repository what a future session needs (a decision, a trap, a measurement): nothing else is kept.
- A change to what other projects or users rely on (the command's flags, output and exit codes, the library's public
  API) says so in its pull request.
- When unsure, prefer the smaller change and leave a note in the pull request. Do not invent requirements.
- Never edit `.github/workflows/` unless the task is about CI, and say so in the pull request. `ci-passed` is the one
  required check: a new job goes in its `needs`.
- Never create, move or delete a `v*` tag: it publishes a release.

## Code conventions

- Lints live in `[workspace.lints]` in `Cargo.toml`. CI denies every warning. Silence one locally with
  `#[expect(lint, reason = "...")]`, never `#[allow]`, and never by loosening `Cargo.toml` without saying why.
- No `unsafe`. No `unwrap()` outside tests: return an error, or `expect("why this cannot fail")`.
- The library (`src/lib.rs`) holds the logic. `src/main.rs` only parses arguments with clap, calls the library, prints,
  and returns an `ExitCode`.
- Errors are enums that implement `Display` and `std::error::Error`. Add `thiserror` when there are several.
- A new dependency needs a reason in its pull request, a license `deny.toml` allows, and crates.io as its source.
- Maximum line length is 120 characters, for code (`rustfmt.toml`) and prose alike.

## Tests

- Integration tests in `tests/` call the public API. Unit tests sit in a `#[cfg(test)] mod tests` beside the code.
- Every `assert!` and `assert_eq!` carries a message saying what it checks: clippy does not look at asserts in tests.
- No network in tests.
