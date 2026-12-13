use laravel::config::Section;
use laravel::console::command;
use laravel::http::client::{self, reqwest::Url};
use laravel::notification;

use crate::config::services::{Discord, GitHub};
use crate::notifications::{GitHubUsageNotification, UsageReport, Webhook};

/// Report GitHub AI credit usage to Discord.
#[command("github:usage")]
async fn github_usage(github: Section<GitHub>, discord: Section<Discord>) -> laravel::Result<()> {
    let token = required(github.token.as_deref(), "GH_USAGE_TOKEN")?;
    let user = required(github.user.as_deref(), "GH_USAGE_USER")?;
    let webhook = required(discord.webhook.as_deref(), "DISCORD_WEBHOOK")?;

    if user.len() > 39 || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(laravel::abort_with(500, "GH_USAGE_USER must be a GitHub username"));
    }
    if !github.included_credits.is_finite() || github.included_credits <= 0.0 {
        return Err(laravel::abort_with(
            500,
            "GH_USAGE_CREDITS must be a positive finite number",
        ));
    }
    if !Url::parse(webhook).is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some()) {
        return Err(laravel::abort_with(500, "DISCORD_WEBHOOK must be an HTTPS URL"));
    }

    let report: UsageReport = client::get(format!(
        "https://api.github.com/users/{user}/settings/billing/ai_credit/usage"
    ))
    .token(token)
    .accept("application/vnd.github+json")
    .header("X-GitHub-Api-Version", "2026-03-10")
    .ensure_successful()
    .await?
    .json()?;

    let notification = GitHubUsageNotification::new(report, github.included_credits)?;
    notification::to(&Webhook(webhook.to_owned()))
        .send(notification)
        .await?;

    Ok(())
}

fn required<'a>(value: Option<&'a str>, name: &str) -> laravel::Result<&'a str> {
    value
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| laravel::abort_with(500, format!("{name} is required")))
}
