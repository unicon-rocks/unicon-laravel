use laravel::prelude::*;
use laravel::view::View;
use unicon::icon;

/// `GET /`: each way to render an icon.
pub async fn show() -> laravel::Result<View> {
    let forecast = [
        data! { day => "Mon", icon => "sun" },
        data! { day => "Tue", icon => "cloud-sun" },
        data! { day => "Wed", icon => "cloud-rain" },
        data! { day => "Thu", icon => "cloud-lightning" },
        data! { day => "Fri", icon => "snowflake" },
    ];

    Ok(view("home", data! { forecast }).with_html("crab", icon("noto:crab").await?))
}
