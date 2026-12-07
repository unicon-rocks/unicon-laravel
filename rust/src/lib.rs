//! Universal icon component for Laravel Rust.
//!
//! Unicon renders any of the 200,000+ icons of the [Iconify](https://iconify.design) API as
//! inline SVG. An icon is downloaded the first time it's rendered, then read from a storage disk.
//!
//! Register the provider in `src/app.rs`:
//!
//! ```
//! use laravel::Application;
//! use unicon::IconServiceProvider;
//!
//! let builder = Application::configure().with_providers(|providers| {
//!     providers.add(IconServiceProvider);
//! });
//! ```
//!
//! Then render icons in any template, with any attributes:
//!
//! ```html
//! {{ icon("heroicons:clock", class="size-6") }}
//! {{ icon("heroicons:clock", {"data-slot": "icon"}) }}
//! ```
//!
//! In Rust, call [`icon()`], or inject [`IconRenderer`].

mod bridge;
mod cache;
mod config;
mod downloader;
mod error;
mod preload;
mod provider;
mod renderer;
mod template;

pub use self::config::IconConfig;
pub use self::error::{MissingPrefix, UnknownIcon};
pub use self::provider::IconServiceProvider;
pub use self::renderer::{IconRenderer, icon};
