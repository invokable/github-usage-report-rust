use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use laravel_rust_notify::NotificationsServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(NotificationsServiceProvider);
    })
}

pub fn create() -> Application {
    configure().create()
}
