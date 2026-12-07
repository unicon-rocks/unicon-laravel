//! The `icons:preload` command.

mod common;

use common::{CLOCK, create};
use laravel::http::client;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test(app = create)]
async fn it_preloads_the_icons_that_templates_name(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let http = client::fake().with("*/mdi/home.svg", 404).with("*", CLOCK);

    app.command("icons:preload")
        .await
        .assert_successful()
        .assert_error_output_contains("Preloading heroicons:clock...")
        .assert_error_output_contains("The icon mdi:home couldn't be found.");

    // Each icon once, without computed names, other functions, and `node_modules`.
    let mut urls: Vec<String> = http
        .sent()
        .iter()
        .map(|request| request.url().to_string())
        .collect();
    urls.sort();
    assert_eq!(
        urls,
        [
            "https://api.iconify.design/heroicons/clock.svg",
            "https://api.iconify.design/lucide/star.svg",
            "https://api.iconify.design/mdi/home.svg",
        ]
    );
    disk.assert_contents("icons/lucide/star.svg", CLOCK).await;
    Ok(())
}
