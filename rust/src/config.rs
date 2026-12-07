use laravel::config::Section;
use laravel::time::ExactDuration;

/// Unicon's settings, read from the environment.
///
/// To set them in Rust instead, change the section in the application's `with_config`:
///
/// ```
/// use laravel::Application;
/// use unicon::{IconConfig, IconServiceProvider};
///
/// let builder = Application::configure()
///     .with_providers(|providers| {
///         providers.add(IconServiceProvider);
///     })
///     .with_config(|config, _| {
///         config.section_mut::<IconConfig>().prefix = Some("heroicons".to_owned());
///     });
/// ```
#[derive(Debug, Clone, Section)]
pub struct IconConfig {
    /// The class names given to every icon a template renders.
    #[env("UNICON_CLASS", default = "")]
    pub class: String,

    /// The icon set of names without a prefix, such as `heroicons` for `clock`.
    #[env("UNICON_PREFIX")]
    pub prefix: Option<String>,

    /// The storage disk that caches downloaded icons.
    #[env("UNICON_CACHE_DISK", default = "local")]
    pub cache_disk: String,

    /// The directory on the disk that holds the cached icons.
    #[env("UNICON_CACHE_PATH", default = "icons")]
    pub cache_path: String,

    /// The name of the template function.
    #[env("UNICON_NAME", default = "icon")]
    pub name: String,

    /// The URL of the Iconify API, for applications that host their own.
    #[env("UNICON_ICONIFY_URL", default = "https://api.iconify.design")]
    pub iconify_url: String,

    /// How long to wait for the Iconify API.
    #[env("UNICON_ICONIFY_TIMEOUT", seconds, default = 5)]
    pub iconify_timeout: ExactDuration,
}
