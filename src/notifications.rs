use laravel::notification::Receives;
use laravel_rust_notify::{Discord, DiscordMessage};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageReport {
    pub usage_items: Vec<UsageItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageItem {
    pub model: String,
    pub gross_quantity: f64,
    pub gross_amount: f64,
}

pub struct Webhook(pub String);

impl Receives<Discord> for Webhook {
    fn route(&self) -> Option<String> {
        Some(self.0.clone())
    }
}

pub struct GitHubUsageNotification {
    content: String,
}

impl GitHubUsageNotification {
    pub fn new(report: UsageReport, included_credits: f64) -> laravel::Result<Self> {
        if !included_credits.is_finite() || included_credits <= 0.0 {
            return Err(laravel::abort_with(
                500,
                "GH_USAGE_CREDITS must be a positive finite number",
            ));
        }

        let mut gross_quantity = 0.0;
        let mut gross_amount = 0.0;
        let mut items = Vec::with_capacity(report.usage_items.len());

        for item in report.usage_items {
            if !item.gross_quantity.is_finite()
                || !item.gross_amount.is_finite()
                || item.gross_quantity < 0.0
                || item.gross_amount < 0.0
            {
                return Err(laravel::abort_with(
                    500,
                    "GitHub usage amounts must be nonnegative finite numbers",
                ));
            }
            gross_quantity += item.gross_quantity;
            gross_amount += item.gross_amount;
            items.push(format!(
                "- {}: {} / {}",
                item.model, item.gross_quantity, item.gross_amount
            ));
        }

        let percentage = gross_quantity / included_credits * 100.0;
        if !gross_quantity.is_finite() || !gross_amount.is_finite() || !percentage.is_finite() {
            return Err(laravel::abort_with(
                500,
                "GitHub usage totals and percentage must be finite",
            ));
        }

        let content = format!(
            "**AI Credits**: {gross_quantity} ({percentage} %)\n**Cost**: {gross_amount}\n\n{}",
            items.join("\n")
        );
        if content.chars().count() > 4000 {
            return Err(laravel::abort_with(
                500,
                "Discord Components v2 text exceeds 4,000 characters",
            ));
        }

        Ok(Self { content })
    }
}

#[laravel::notification]
impl GitHubUsageNotification {
    #[via(Discord)]
    fn discord(&self, _webhook: &Webhook) -> DiscordMessage {
        DiscordMessage::create().with(json!({
            "flags": 1 << 15,
            "components": [{ "type": 10, "content": self.content }],
        }))
    }
}
