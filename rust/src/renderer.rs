use laravel::config::Section;
use laravel::container::singleton;
use laravel::view::Html;

use crate::cache::IconCache;
use crate::downloader::IconDownloader;
use crate::{IconConfig, MissingPrefix, UnknownIcon};

/// Finds icons in the cache, or downloads and caches them.
///
/// Inject it with `Inject<IconRenderer>`, or call [`icon()`] for an icon that must exist.
#[derive(Debug, Clone)]
pub struct IconRenderer {
    prefix: Option<String>,
    cache: IconCache,
    downloader: IconDownloader,
}

impl IconRenderer {
    /// Creates a renderer with these settings.
    #[must_use]
    pub fn new(config: &IconConfig) -> Self {
        Self {
            prefix: config.prefix.clone().filter(|prefix| !prefix.is_empty()),
            cache: IconCache::new(config),
            downloader: IconDownloader::new(config),
        }
    }

    /// The SVG of an icon such as `heroicons:clock`, or `None` when it can't be found.
    ///
    /// An icon that downloads but can't be cached is still returned, and the failure is logged.
    ///
    /// # Errors
    ///
    /// Fails with [`MissingPrefix`] when neither the name nor the configuration has a prefix, and
    /// when the cache's disk can't be read.
    pub async fn render(&self, name: &str) -> laravel::Result<Option<Html>> {
        let (prefix, icon) = match name.split_once(':') {
            Some((prefix, icon)) => (Some(prefix), icon),
            None => (self.prefix.as_deref(), name),
        };
        let prefix = prefix
            .filter(|prefix| !prefix.is_empty())
            .ok_or_else(|| MissingPrefix {
                name: name.to_owned(),
            })?;

        if let Some(svg) = self.cache.get(prefix, icon).await? {
            return Ok(Some(Html::raw(svg)));
        }

        let Some(svg) = self.downloader.download(prefix, icon).await else {
            return Ok(None);
        };
        if let Err(error) = self.cache.put(prefix, icon, &svg).await {
            tracing::warn!(icon = name, %error, "the icon couldn't be cached");
        }

        Ok(Some(Html::raw(svg)))
    }
}

#[singleton]
async fn icon_renderer(config: Section<IconConfig>) -> laravel::Result<IconRenderer> {
    Ok(IconRenderer::new(&config))
}

/// The SVG of an icon such as `heroicons:clock`.
///
/// ```no_run
/// use laravel::view::{View, view};
/// use unicon::icon;
///
/// async fn show() -> laravel::Result<View> {
///     Ok(view("clock", ()).with_html("clock", icon("heroicons:clock").await?))
/// }
/// ```
///
/// # Errors
///
/// Fails with [`UnknownIcon`] when the icon can't be found, and as [`IconRenderer::render`] does.
///
/// # Panics
///
/// Panics outside of the application.
pub async fn icon(name: &str) -> laravel::Result<Html> {
    let renderer = laravel::resolve::<IconRenderer>().await?;

    match renderer.render(name).await? {
        Some(svg) => Ok(svg),
        None => Err(UnknownIcon {
            name: name.to_owned(),
        }
        .into()),
    }
}
