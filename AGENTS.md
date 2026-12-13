# GitHub Usage Report

This is a console-only Laravel for Rust application. It fetches personal GitHub
AI credit usage and synchronously notifies Discord through `laravel-rust-notify`.
There is no database, frontend, web routing, or application scheduler.

## Project Layout

- `src/app.rs` - Application configuration and notification service provider.
- `src/console/github_usage.rs` - The `github:usage` command.
- `src/config/services.rs` - Typed GitHub and Discord environment configuration.
- `src/notifications.rs` - Usage response types, aggregation, and Discord notification.
- `src/testing.rs` - Isolated test configuration without external services.
- `tests/github_usage.rs` - Command and notification behavior tests.
- `.github/workflows/cron.yml` - Manual and scheduled command execution.

## Commands

- Run the command: `cargo run --locked -- github:usage`
- Run tests: `cargo test --locked`
- Lint Rust: `cargo clippy --all-targets --locked -- -D warnings`
- Check formatting: `cargo fmt --check`
- Format Rust: `cargo fmt`
- Build: `cargo build --locked`

## Conventions

- Consult the installed framework's version-matched Markdown docs before using
  its APIs. Use `writing-laravel-rust-apps` to locate them.
- Keep `[lib] name = "app"` and Laravel's default features disabled. Enable only
  the Discord feature on `laravel-rust-notify`.
- Keep the command small and direct. Do not introduce database or frontend
  dependencies, queued delivery, or generic service abstractions for this feature.
- Read environment variables through typed configuration in `src/config/`.
  Never log credentials or webhook URLs.
- Preserve the PHP command name, API headers, totals, model ordering, notification
  text, and Actions schedule. Use `DiscordMessage::with` for Components v2 rather
  than bypassing the notification package.
- Propagate failures explicitly. Do not silently substitute missing usage data,
  truncate reports, or report success when notification delivery fails.
- Test app behavior with command assertions and HTTP/notification fakes. Cover
  package delivery with the HTTP fake, without real external calls.
- Use the `testing-laravel-rust-apps` skill when changing tests.
- Keep Rust idiomatic and comments rare. Avoid unrelated changes.
