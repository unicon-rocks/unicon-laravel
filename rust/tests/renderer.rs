//! `IconRenderer`, the `icon` helper, and what they download and cache.

mod common;

use common::{CLOCK, configure, create};
use laravel::http::client;
use laravel::storage::{self, InvalidPath};
use laravel::testing::prelude::*;
use unicon::{IconRenderer, MissingPrefix, UnknownIcon, icon};

#[laravel::test(app = create)]
async fn it_downloads_the_icon_from_the_iconify_api(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = client::fake().with("*", CLOCK);

    assert_eq!(icon("heroicons:clock").await?.as_str(), CLOCK);

    http.assert_sent(|request| request.url() == "https://api.iconify.design/heroicons/clock.svg");
    Ok(())
}

fn custom_url() -> Application {
    configure()
        .with_env("UNICON_ICONIFY_URL", "http://localhost:3000")
        .create()
}

#[laravel::test(app = custom_url)]
async fn it_downloads_the_icon_from_a_custom_iconify_api_url(
    _app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = client::fake().with("*", CLOCK);

    let _ = icon("heroicons:clock").await?;

    http.assert_sent(|request| request.url() == "http://localhost:3000/heroicons/clock.svg");
    Ok(())
}

#[laravel::test(app = create)]
async fn it_retrieves_the_icon_from_the_cache_on_subsequent_renders(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = client::fake().with("*", CLOCK);
    let renderer = app.resolve::<IconRenderer>().await;

    for _ in 0..2 {
        let svg = renderer.render("heroicons:clock").await?;
        assert_eq!(svg.expect("the icon should be found").as_str(), CLOCK);
    }

    http.assert_sent_count(1);
    disk.assert_contents("icons/heroicons/clock.svg", CLOCK)
        .await;
    Ok(())
}

fn custom_cache() -> Application {
    configure()
        .with_envs([
            ("UNICON_CACHE_DISK", "public"),
            ("UNICON_CACHE_PATH", "svg/cache"),
        ])
        .create()
}

#[laravel::test(app = custom_cache)]
async fn it_caches_icons_on_the_configured_disk_and_path(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _http = client::fake().with("*", CLOCK);

    let _ = icon("heroicons:clock").await?;

    disk.assert_contents("svg/cache/heroicons/clock.svg", CLOCK)
        .await;
    Ok(())
}

fn default_prefix() -> Application {
    configure().with_env("UNICON_PREFIX", "heroicons").create()
}

#[laravel::test(app = default_prefix)]
async fn it_uses_the_default_prefix_if_the_prefix_is_not_specified(
    _app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = client::fake().with("*", CLOCK);

    let _ = icon("clock").await?;
    let _ = icon("mdi:home").await?;

    http.assert_sent(|request| request.url().ends_with("/heroicons/clock.svg"));
    http.assert_sent(|request| request.url().ends_with("/mdi/home.svg"));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_name_without_any_prefix_is_an_error(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    for name in ["clock", ":clock"] {
        let error = icon(name).await.expect_err("the prefix is missing");
        assert!(error.is::<MissingPrefix>(), "{error}");
    }

    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = create)]
async fn icons_that_cannot_be_downloaded_are_not_cached(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let _http = client::fake()
        .with("*/missing.svg", 404)
        .with("*/offline.svg", client::failed_connection());

    for name in ["missing", "offline"] {
        let error = icon(&format!("mdi:{name}"))
            .await
            .expect_err("there is no icon");
        assert!(error.is::<UnknownIcon>(), "{error}");
        disk.assert_missing(&format!("icons/mdi/{name}.svg")).await;
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn names_cannot_leave_the_cache_directory(_app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = client::fake().with("*", CLOCK);

    let error = icon("..:../secret").await.expect_err("the path is invalid");

    assert!(error.is::<InvalidPath>(), "{error}");
    http.assert_nothing_sent();
    Ok(())
}
