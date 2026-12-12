use laravel::foundation::ApplicationBuilder;
use laravel::{Application};

use crate::http::middleware::{example_middleware};
use crate::routes;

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
}

pub fn create() -> Application {
    configure().create()
}
