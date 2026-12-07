//! The `icon(..)` template function.

mod common;

use common::{CLOCK, clock_with, configure, create};
use laravel::config::app::Environment;
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::view::Html;

async fn rendered(app: &Application, path: &str) -> String {
    let response = app.get(path).await;
    response.assert_ok();
    response.text().trim().to_owned()
}

#[laravel::test(app = create)]
async fn it_renders_the_icon(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*/heroicons/clock.svg", CLOCK);

    assert_eq!(rendered(&app, "/plain").await, CLOCK);
    Ok(())
}

fn custom_name() -> Application {
    configure().with_env("UNICON_NAME", "iconify").create()
}

#[laravel::test(app = custom_name)]
async fn it_renders_the_icon_with_a_custom_name(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", CLOCK);

    assert_eq!(rendered(&app, "/custom_name").await, CLOCK);
    Ok(())
}

#[laravel::test(app = create)]
async fn it_forwards_attributes_to_the_svg_element(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", CLOCK);

    assert_eq!(
        rendered(&app, "/attributes").await,
        clock_with(r#"data-slot="icon""#)
    );
    Ok(())
}

fn default_class() -> Application {
    configure().with_env("UNICON_CLASS", "w-6").create()
}

#[laravel::test(app = default_class)]
async fn it_merges_the_class_attribute_with_the_default_class_names(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", CLOCK);

    assert_eq!(
        rendered(&app, "/class").await,
        clock_with(r#"class="w-6 h-6""#)
    );
    assert_eq!(rendered(&app, "/plain").await, clock_with(r#"class="w-6""#));
    Ok(())
}

#[laravel::test(app = create)]
async fn attribute_values_are_escaped(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", CLOCK);

    let html = rendered(&app, "/escaped").await;
    assert!(
        html.starts_with("<svg title=\"&quot;&gt;&lt;script&gt;\" "),
        "{html}"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn components_can_wrap_icons(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", CLOCK);

    assert_eq!(
        rendered(&app, "/wrapped").await,
        clock_with(r#"class="size-4 mr-2" width="24""#)
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn unknown_icons_are_errors_outside_of_production(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", 404);

    app.get("/unknown").await.assert_status(500);
    app.get("/empty").await.assert_status(500);
    Ok(())
}

fn production() -> Application {
    configure()
        .with_config(|config, _| config.app.env = Environment::Production)
        .create()
}

#[laravel::test(app = production)]
async fn unknown_icons_render_nothing_in_production(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", 404);

    assert_eq!(rendered(&app, "/unknown").await, "");
    assert_eq!(rendered(&app, "/empty").await, "");
    app.get("/unprefixed").await.assert_status(500);
    Ok(())
}

/// The server runs on a multi-threaded runtime, unlike `#[laravel::test]`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn icons_render_at_once_on_the_servers_runtime() {
    let app = create();

    app.scope(async || {
        let _disk = storage::fake("local").expect("the disk should be faked");
        let _http = client::fake().with("*", CLOCK);

        let pages = (0..32).map(|_| {
            laravel::task::spawn(async { view("plain", ()).render().map(Html::into_string) })
        });
        for page in pages.collect::<Vec<_>>() {
            let html = page
                .await
                .expect("the task shouldn't panic")
                .expect("the view should render");
            assert_eq!(html.trim(), CLOCK);
        }
    })
    .await;
}
