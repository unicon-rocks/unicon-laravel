use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::{IconConfig, template};

/// Registers the icon renderer, the template function, and the `icons:preload` command.
#[derive(Debug, Clone, Copy, Default)]
pub struct IconServiceProvider;

impl ServiceProvider for IconServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        let config = app.config().section::<IconConfig>().clone();
        app.views()
            .minijinja(move |environment| template::register(environment, &config));
    }
}
