#![allow(dead_code, reason = "each test crate uses some of the helpers")]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use unicon::IconServiceProvider;

pub const CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1em" height="1em" viewBox="0 0 24 24"><path fill="none" stroke="currentColor" d="M12 6v6h4.5"/></svg>"#;

/// The clock with attributes added to its `<svg>` tag.
pub fn clock_with(attributes: &str) -> String {
    CLOCK.replacen("<svg ", &format!("<svg {attributes} "), 1)
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/app"))
        .with_providers(|providers| {
            providers.add(IconServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                for name in ["plain", "custom_name", "attributes", "class", "wrapped"] {
                    route.view(&format!("/{name}"), name);
                }
                route.get("/escaped", async || {
                    view("escaped", data! { title => "\"><script>" })
                });
                route.get("/unknown", async || {
                    view("named", data! { name => "nope:nope" })
                });
                route.get("/unprefixed", async || {
                    view("named", data! { name => "clock" })
                });
                route.get("/empty", async || view("named", data! { name => "" }));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
