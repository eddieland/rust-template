# rust-template

A Rust command line on eddieland's toolchain: a pinned stable toolchain, clippy's `pedantic`, `nursery` and `cargo`
groups plus hand-picked restriction lints, every warning an error in CI, cargo-deny for advisories, licenses and
sources, and zizmor on the workflows. Pushing a `v*` tag builds binaries for Linux, macOS and Windows and publishes a
GitHub release with checksums and build provenance.

## Start a project from it

1. On GitHub, **Use this template** → **Create a new repository**, then clone it.
2. Replace `rust-template` and `rust_template` everywhere (`Cargo.toml`, `src/main.rs`, `tests/`, the `BIN` variable
   in `.github/workflows/release.yml`, this README), then `cargo generate-lockfile && make check`. Edit the
   description, keywords and categories in `Cargo.toml`, replace `greet` with real code, and rewrite this README. Keep
   `AGENTS.md`, and add to it what the code does not show: decisions, traps, and things never to do.
3. Repository settings, so it matches the other eddieland repos:
   - **Rulesets**: on the default branch, require a pull request with 1 approval and the `ci-passed` status check,
     with Repository admin allowed to bypass. On tags `v*`, restrict creations, updates and deletions to Repository
     admin.
   - **Actions → General → Workflow permissions**: read repository contents and packages.

## Develop

The toolchain is pinned in `rust-toolchain.toml`; rustup installs it on first use.

```sh
make check    # fmt, clippy, doc and test, every warning an error: what CI runs
make format   # reformat in place
make deny     # advisories, licenses and sources (cargo install cargo-deny)
```

`make` alone lists every target. [AGENTS.md](AGENTS.md) holds the rules for humans and agents alike.

## Release

Set `version` in `Cargo.toml`, merge, then:

```sh
git tag v0.1.0 && git push origin v0.1.0
```
