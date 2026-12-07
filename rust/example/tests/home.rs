use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1em" height="1em"></svg>"#;

#[laravel::test(app = app::testing::create)]
async fn the_home_page_renders_icons(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let http = client::fake().with("*", SVG);

    let response = app.get("/").await;

    response.assert_ok().assert_view_is("home");
    assert!(response.text().contains(r#"<svg class="icon large red" "#));
    http.assert_sent(|request| request.url().ends_with("/lucide/star.svg"));
    Ok(())
}

#[laravel::test(app = app::testing::create)]
async fn unknown_icons_are_errors(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let _http = client::fake().with("*", 404);

    app.get("/unknown").await.assert_status(500);
    Ok(())
}
