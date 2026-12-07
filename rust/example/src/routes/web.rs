use laravel::routing::Router;

use crate::http::handlers::home;

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.view("/unknown", "unknown");
}
