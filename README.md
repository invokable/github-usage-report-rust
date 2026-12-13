# GitHub Usage Report

A console-only [Laravel for Rust](https://laravel.com/rust) application that reports
personal GitHub AI credit usage to Discord. Ported from
[github-usage-report](https://github.com/invokable/github-usage-report), using
[laravel-rust-notify](https://github.com/invokable/laravel-rust-notify).

No database, frontend, Node.js, application key, queue worker, or web server is
needed. GitHub Actions runs the command directly.

## Usage

Requires Rust 1.99 or newer.

Copy `.env.example` to `.env` and configure the following variables, or supply
them directly in the process environment:

| Variable | Description | Default |
| --- | --- | --- |
| `GH_USAGE_TOKEN` | Personal access token for the account's billing API | Required |
| `GH_USAGE_USER` | GitHub username whose personal usage is reported | Required |
| `GH_USAGE_CREDITS` | Included AI credit allowance; a positive finite number | `7000` |
| `DISCORD_WEBHOOK` | Discord webhook HTTPS URL | Required |

```shell
cargo run --locked -- github:usage
```

For a compiled binary:

```shell
cargo build --locked
./target/debug/github-usage-report-rust github:usage
```

Help is available without credentials:

```shell
cargo run --locked -- github:usage --help
```

The command uses
[`GET /users/{username}/settings/billing/ai_credit/usage`](https://docs.github.com/en/rest/billing/usage?apiVersion=2026-03-10#get-billing-ai-credit-usage-report-for-a-user)
with API version `2026-03-10`. A fine-grained personal access token needs **Plan
user permissions (read)**. The endpoint reports usage billed to a personal
Copilot plan, not an organization-managed license. Never commit a token or
webhook URL.

## Report

All returned `usageItems` contribute to the `grossQuantity` and `grossAmount`
totals. The usage percentage is total credits divided by the configured allowance
times 100. Model rows remain in API order, including repeated model names.

For example:

```text
**AI Credits**: 700 (10 %)
**Cost**: 7

- GPT-5: 100 / 1
- Claude: 600 / 6
```

Discord receives one Components v2 message, built with
`DiscordMessage::create().with(...)`: `flags: 32768` and a type-10 Text Display.
The package enables `with_components=true` on the webhook request.

Notifications are synchronous. An empty usage list sends zero totals. Missing or
invalid settings, malformed API data, failed HTTP requests, and text exceeding
Discord's 4,000-character Components v2 limit cause a nonzero exit. The command
does not truncate, split, queue, or suppress reports.

## GitHub Actions

The [report workflow](.github/workflows/cron.yml) runs manually with
`workflow_dispatch`, or at minute 40 every three hours (`40 */3 * * *`, UTC).
Scheduled execution uses the default branch.

Configure repository **Secrets** named `GH_USAGE_TOKEN`, `GH_USAGE_USER`, and
`DISCORD_WEBHOOK`. Optionally set the repository **Variable** `GH_USAGE_CREDITS`;
otherwise the workflow uses `7000`. No `.env` copy or application-key generation
is necessary.

## Development

```shell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Tests use Laravel's HTTP and notification fakes without contacting GitHub or
Discord. They cover aggregation, payloads, package delivery, configuration and
HTTP failures, and the Components v2 text boundary.

## License

MIT. See [LICENSE.md](LICENSE.md).
