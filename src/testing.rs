use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_envs([
        ("APP_ENV", "testing"),
        ("APP_DEBUG", "true"),
        ("CACHE_STORE", "memory"),
        ("QUEUE_CONNECTION", "sync"),
        ("SESSION_DRIVER", "memory"),
        ("GH_USAGE_TOKEN", "test-token"),
        ("GH_USAGE_USER", "test-user"),
        ("GH_USAGE_CREDITS", "7000"),
        ("DISCORD_WEBHOOK", "https://discord.com/api/webhooks/test/token"),
    ])
}
