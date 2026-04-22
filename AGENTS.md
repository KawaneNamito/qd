# Repository Guidelines

## Project Structure & Module Organization

This repository is a small Rust CLI project named `qd`, described in `README.ja.md` as a quick dictionary tool backed by LLM APIs. The current source entry point is `src/main.rs`. Keep production Rust code under `src/`; split larger features into focused modules such as `src/config.rs`, `src/provider.rs`, or `src/cli.rs` as the CLI grows.

There is no dedicated asset directory today. Documentation lives at the repository root: `README.ja.md` for the current Japanese product notes and `README.md` for future English-facing documentation.

## Build, Test, and Development Commands

- `cargo run` runs the CLI locally from `src/main.rs`.
- `cargo build` compiles the debug build.
- `cargo build --release` creates an optimized binary under `target/release/`.
- `cargo test` runs all unit and integration tests.
- `cargo fmt` formats Rust code using `rustfmt`.
- `cargo clippy --all-targets --all-features` checks for common Rust issues before review.

The `target/` directory is generated build output and is ignored by Git.

## Coding Style & Naming Conventions

Use Rust 2024 edition conventions. Format all Rust changes with `cargo fmt` before committing. Prefer clear module boundaries and small functions over large command handlers. Use `snake_case` for functions, variables, modules, and test names; use `PascalCase` for structs, enums, traits, and enum variants; use `SCREAMING_SNAKE_CASE` for constants.

Handle user-facing CLI errors explicitly and avoid panics outside of tests or unrecoverable startup failures.

## Testing Guidelines

Place unit tests near the code they cover in `#[cfg(test)]` modules. Add integration tests under `tests/` when behavior crosses module boundaries or exercises CLI workflows. Name tests by behavior, for example `parses_provider_from_config` or `rejects_empty_query`.

Run `cargo test` before submitting changes. For code that calls external LLM APIs, prefer mocked clients or trait-based test doubles so tests remain deterministic and do not require network access or API keys.

## Commit & Pull Request Guidelines

This repository has no existing commit history yet, so no project-specific commit convention is established. Use concise imperative commit messages, for example `Add provider configuration flow` or `Handle empty CLI input`.

Pull requests should include a short summary, the commands run for verification, linked issues when applicable, and screenshots or terminal output for visible CLI behavior changes.

## Security & Configuration Tips

Never commit API keys, model credentials, or generated local configuration. Keep secrets in user-local config files or environment variables, and document any required variable names when introducing them.
