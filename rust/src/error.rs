/// The error for an icon that doesn't exist, or that couldn't be downloaded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown icon: {name}")]
pub struct UnknownIcon {
    pub(crate) name: String,
}

impl UnknownIcon {
    /// The name the icon was requested with.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// The error for an icon name without a prefix, when no default prefix is configured.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "the icon `{name}` has no prefix: name its icon set, as in `heroicons:clock`, or set `UNICON_PREFIX`"
)]
pub struct MissingPrefix {
    pub(crate) name: String,
}

impl MissingPrefix {
    /// The name the icon was requested with.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}
