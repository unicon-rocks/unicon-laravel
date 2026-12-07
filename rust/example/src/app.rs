use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use unicon::IconServiceProvider;

use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(IconServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
