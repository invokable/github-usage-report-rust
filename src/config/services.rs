use laravel::config::Section;

#[derive(Clone, Section)]
pub struct GitHub {
    #[env("GH_USAGE_TOKEN")]
    pub token: Option<String>,
    #[env("GH_USAGE_USER")]
    pub user: Option<String>,
    #[env("GH_USAGE_CREDITS", default = 7000.0)]
    pub included_credits: f64,
}

#[derive(Clone, Section)]
pub struct Discord {
    #[env("DISCORD_WEBHOOK")]
    pub webhook: Option<String>,
}
