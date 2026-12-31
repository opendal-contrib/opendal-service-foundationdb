# Changelog

All notable changes to this project are documented in this file.

## Unreleased

### Documentation

- Corrected independent community-maintenance, support, and Apache trademark
  statements in the README and NOTICE.
- Documented `opendal-core` 0.60 compatibility, Rust 1.95 minimum, crates.io
  and docs.rs links, and `foundationdb` URI registration for
  `Operator::from_uri` and `Operator::via_iter`.

### Packaging

- Replaced the `LICENSE` and `NOTICE` symlinks with regular Apache-2.0 license
  and attribution files.
- Added Cargo discovery metadata and verified packaged archives in CI.

### CI

- Pinned CI GitHub Actions to verified commit SHAs while preserving explicit
  toolchain inputs and existing test coverage.
- Added weekly grouped Dependabot updates for the root Cargo package and GitHub
  Actions.
