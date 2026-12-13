use app::notifications::{GitHubUsageNotification, UsageItem, UsageReport};
use laravel::http::client;
use laravel::notification;
use laravel::testing::prelude::*;
use laravel_rust_notify::Discord;

const API: &str = "https://api.github.com/users/test-user/settings/billing/ai_credit/usage";
const WEBHOOK: &str = "https://discord.com/api/webhooks/test/token?with_components=true";

fn usage() -> serde_json::Value {
    json!({
        "timePeriod": { "year": 2026, "month": 12 },
        "user": "test-user",
        "usageItems": [
            { "model": "GPT-5", "grossQuantity": 100, "grossAmount": 1 },
            { "model": "Claude", "grossQuantity": 250.5, "grossAmount": 2.505 },
            { "model": "GPT-5", "grossQuantity": 349.5, "grossAmount": 3.495 },
        ],
    })
}

#[laravel::test]
async fn github_usage_sends_the_php_report_as_one_synchronous_notification(app: Application) {
    let http = client::fake().with(API, usage()).prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage").await.assert_successful();

    http.assert_sent_count(1).assert_sent(|request| {
        request.method() == "GET"
            && request.url() == API
            && request.has_header("authorization", "Bearer test-token")
            && request.has_header("accept", "application/vnd.github+json")
            && request.has_header("x-github-api-version", "2026-03-10")
    });
    notifications.assert_sent_times::<GitHubUsageNotification>(1);
    notifications.assert_sent_where::<GitHubUsageNotification>(|sent| {
        !sent.queued()
            && sent.message::<Discord>().is_some_and(|message| {
                message.content.is_none()
                    && message.options["flags"] == 32768
                    && message.options["components"] == json!([{
                        "type": 10,
                        "content": "**AI Credits**: 700 (10 %)\n**Cost**: 7\n\n- GPT-5: 100 / 1\n- Claude: 250.5 / 2.505\n- GPT-5: 349.5 / 3.495",
                    }])
            })
    });
}

fn app_with_custom_credits() -> Application {
    app::testing::configure().with_env("GH_USAGE_CREDITS", "1400").create()
}

#[laravel::test(app = app_with_custom_credits)]
async fn github_usage_uses_the_configured_credit_allowance(app: Application) {
    let http = client::fake().with(API, usage()).prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage").await.assert_successful();

    http.assert_sent_count(1);
    notifications.assert_sent_where::<GitHubUsageNotification>(|sent| {
        sent.message::<Discord>().is_some_and(|message| {
            message.options["components"][0]["content"]
                .as_str()
                .is_some_and(|content| content.starts_with("**AI Credits**: 700 (50 %)"))
        })
    });
}

#[laravel::test]
async fn github_usage_sends_zero_usage_for_an_empty_report(app: Application) {
    let http = client::fake()
        .with(API, json!({ "usageItems": [] }))
        .prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage").await.assert_successful();

    http.assert_sent_count(1);
    notifications.assert_sent_where::<GitHubUsageNotification>(|sent| {
        sent.message::<Discord>().is_some_and(|message| {
            message.options["components"][0]["content"] == "**AI Credits**: 0 (0 %)\n**Cost**: 0\n\n"
        })
    });
}

fn console_only_app() -> Application {
    app::configure()
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_KEY", ""),
            ("LOG_CHANNEL", "stderr"),
            ("GH_USAGE_TOKEN", "test-token"),
            ("GH_USAGE_USER", "test-user"),
            ("GH_USAGE_CREDITS", "7000"),
            ("DISCORD_WEBHOOK", "https://discord.com/api/webhooks/test/token"),
        ])
        .create()
}

#[laravel::test(app = console_only_app)]
async fn github_usage_delivers_components_through_the_package(app: Application) {
    let http = client::fake()
        .with(API, usage())
        .with(WEBHOOK, 204)
        .prevent_stray_requests();

    app.command("github:usage").await.assert_successful();

    http.assert_sent_count(2).assert_sent(|request| {
        request.method() == "POST"
            && request.url() == WEBHOOK
            && request.json::<serde_json::Value>().is_ok_and(|payload| {
                payload == json!({
                    "flags": 32768,
                    "components": [{
                        "type": 10,
                        "content": "**AI Credits**: 700 (10 %)\n**Cost**: 7\n\n- GPT-5: 100 / 1\n- Claude: 250.5 / 2.505\n- GPT-5: 349.5 / 3.495",
                    }],
                })
            })
    });
}

fn app_without_token() -> Application {
    app::testing::configure().with_env("GH_USAGE_TOKEN", "").create()
}

#[laravel::test(app = app_without_token)]
async fn github_usage_requires_credentials_before_sending_requests(app: Application) {
    let http = client::fake().prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage")
        .await
        .assert_failed()
        .assert_error_output_contains("GH_USAGE_TOKEN is required");

    http.assert_nothing_sent();
    notifications.assert_nothing_sent();
    app.command("github:usage --help").await.assert_successful();
}

fn app_with_zero_credits() -> Application {
    app::testing::configure().with_env("GH_USAGE_CREDITS", "0").create()
}

#[laravel::test(app = app_with_zero_credits)]
async fn github_usage_rejects_an_invalid_allowance_before_fetching(app: Application) {
    let http = client::fake().prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage")
        .await
        .assert_failed()
        .assert_error_output_contains("GH_USAGE_CREDITS must be a positive finite number");

    http.assert_nothing_sent();
    notifications.assert_nothing_sent();
}

#[laravel::test]
async fn github_usage_does_not_notify_when_github_fails(app: Application) {
    let http = client::fake()
        .with(
            API,
            client::sequence().push(403).push(503).push(client::failed_connection()),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    for _ in 0..3 {
        app.command("github:usage").await.assert_failed();
    }

    http.assert_sent_count(3);
    notifications.assert_nothing_sent();
}

#[laravel::test]
async fn github_usage_rejects_malformed_or_incomplete_usage(app: Application) {
    let http = client::fake()
        .with(
            API,
            client::sequence()
                .push("not JSON")
                .push(json!({}))
                .push(json!({ "usageItems": [{ "model": "GPT-5", "grossQuantity": 1 }] }))
                .push(json!({ "usageItems": [{ "model": "GPT-5", "grossQuantity": "1", "grossAmount": 1 }] }))
                .push(json!({ "usageItems": [{ "model": "GPT-5", "grossQuantity": -1, "grossAmount": 1 }] })),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    for _ in 0..5 {
        app.command("github:usage").await.assert_failed();
    }

    http.assert_sent_count(5);
    notifications.assert_nothing_sent();
}

#[laravel::test]
async fn github_usage_fails_when_discord_rejects_the_message(app: Application) {
    let http = client::fake()
        .with(API, usage())
        .with(WEBHOOK, 400)
        .prevent_stray_requests();

    app.command("github:usage")
        .await
        .assert_failed()
        .assert_error_output_missing("/webhooks/test/token");

    http.assert_sent_count(2);
}

#[laravel::test]
async fn github_usage_does_not_send_a_report_over_the_discord_limit(app: Application) {
    let http = client::fake()
        .with(
            API,
            json!({ "usageItems": [{
            "model": "a".repeat(4000), "grossQuantity": 0, "grossAmount": 0,
        }] }),
        )
        .prevent_stray_requests();
    let notifications = notification::fake();

    app.command("github:usage")
        .await
        .assert_failed()
        .assert_error_output_contains("Discord Components v2 text exceeds 4,000 characters");

    http.assert_sent_count(1);
    notifications.assert_nothing_sent();
}

#[test]
fn github_usage_respects_the_components_text_boundary_including_unicode() {
    let prefix = "**AI Credits**: 0 (0 %)\n**Cost**: 0\n\n- ";
    let suffix = ": 0 / 0";
    let model_length = 4000 - prefix.chars().count() - suffix.chars().count();

    for (extra, valid) in [(0, true), (1, false)] {
        let report = UsageReport {
            usage_items: vec![UsageItem {
                model: "あ".repeat(model_length + extra),
                gross_quantity: 0.0,
                gross_amount: 0.0,
            }],
        };
        assert_eq!(GitHubUsageNotification::new(report, 7000.0).is_ok(), valid);
    }
}

#[test]
fn github_usage_rejects_nonfinite_totals_and_allowances() {
    for allowance in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(GitHubUsageNotification::new(UsageReport { usage_items: vec![] }, allowance).is_err());
    }

    for quantity in [f64::INFINITY, f64::MAX] {
        let report = UsageReport {
            usage_items: vec![UsageItem {
                model: "GPT-5".into(),
                gross_quantity: quantity,
                gross_amount: 0.0,
            }],
        };
        assert!(GitHubUsageNotification::new(report, 1.0).is_err());
    }
}
