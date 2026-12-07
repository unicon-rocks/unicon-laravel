use laravel::storage::{self, NotFound};

use crate::IconConfig;

/// Downloaded icons, on one of the application's storage disks.
#[derive(Debug, Clone)]
pub(crate) struct IconCache {
    disk: String,
    directory: String,
}

impl IconCache {
    pub(crate) fn new(config: &IconConfig) -> Self {
        Self {
            disk: config.cache_disk.clone(),
            directory: config.cache_path.trim_matches('/').to_owned(),
        }
    }

    pub(crate) async fn get(&self, prefix: &str, name: &str) -> laravel::Result<Option<String>> {
        match storage::disk(&self.disk)?
            .get(&self.path(prefix, name))
            .await
        {
            Ok(svg) => Ok(Some(String::from_utf8_lossy(&svg).into_owned())),
            Err(error) if error.is::<NotFound>() => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub(crate) async fn put(&self, prefix: &str, name: &str, svg: &str) -> laravel::Result<()> {
        storage::disk(&self.disk)?
            .put(&self.path(prefix, name), svg.to_owned())
            .await
    }

    fn path(&self, prefix: &str, name: &str) -> String {
        if self.directory.is_empty() {
            format!("{prefix}/{name}.svg")
        } else {
            format!("{}/{prefix}/{name}.svg", self.directory)
        }
    }
}
