use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::http::middleware::example_middleware;
use crate::routes;

use laravel_rust_notify::NotificationsServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(example_middleware);
            });
        })
        .with_providers(|providers| {
            providers.add(NotificationsServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}
