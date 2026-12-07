use laravel::http::client;
use laravel::time::ExactDuration;

use crate::IconConfig;

/// Downloads icons from the Iconify API.
#[derive(Debug, Clone)]
pub(crate) struct IconDownloader {
    url: String,
    timeout: ExactDuration,
}

impl IconDownloader {
    pub(crate) fn new(config: &IconConfig) -> Self {
        Self {
            url: config.iconify_url.clone(),
            timeout: config.iconify_timeout,
        }
    }

    /// The icon's SVG, or `None` when the API doesn't have it or can't be reached.
    pub(crate) async fn download(&self, prefix: &str, name: &str) -> Option<String> {
        let response = client::base_url(&self.url)
            .timeout(self.timeout)
            .get("/{prefix}/{name}.svg")
            .url_parameters([("prefix", prefix), ("name", name)])
            .await;

        match response {
            Ok(response) if response.status() == 200 => Some(response.text().into_owned()),
            Ok(_) => None,
            Err(error) => {
                tracing::warn!(icon = %format_args!("{prefix}:{name}"), %error, "the icon couldn't be downloaded");
                None
            }
        }
    }
}
