use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Environment, Error, ErrorKind, State};

use crate::{IconConfig, IconRenderer, UnknownIcon, bridge};

/// Adds the `icon(name, attrs={}, **attrs)` function to the templates.
pub(crate) fn register(environment: &mut Environment<'static>, config: &IconConfig) {
    // Take the framework's `attributes(..)` helper now, as a template may have a variable of that name.
    let attributes = environment
        .globals()
        .find_map(|(name, helper)| (name == "attributes").then_some(helper))
        .unwrap_or_default();
    let class = config.class.clone();

    environment.add_function(
        config.name.clone(),
        move |state: &State,
              name: &str,
              attrs: Option<Value>,
              kwargs: Kwargs|
              -> Result<Value, Error> {
            let Some(svg) = find(name)? else {
                return Ok(Value::from_safe_string(String::new()));
            };

            let named: Value = kwargs
                .args()
                .map(|name| Ok((name.to_owned(), kwargs.get::<Value>(name)?)))
                .collect::<Result<Value, Error>>()?;
            let defaults =
                Value::from_iter([("class", (!class.is_empty()).then(|| class.clone()))]);
            let attributes = attributes
                .call(state, &[attrs.unwrap_or_default()])?
                .call_method(state, "merge", &[named])?
                .call_method(state, "merge", &[defaults])?
                .to_string();

            Ok(Value::from_safe_string(with_attributes(svg, &attributes)))
        },
    );
}

/// The icon's SVG. In production, a missing icon is `None` rather than an error, so that it
/// doesn't take the page down.
fn find(name: &str) -> Result<Option<String>, Error> {
    let svg = if name.is_empty() {
        None
    } else {
        bridge::wait(async {
            let renderer = laravel::resolve::<IconRenderer>().await?;
            renderer.render(name).await
        })
        .map_err(|error| Error::new(ErrorKind::InvalidOperation, error.to_string()))?
    };

    match svg.map(laravel::view::Html::into_string) {
        Some(svg) if !svg.is_empty() => Ok(Some(svg)),
        _ if laravel::config().app.env.is_production() => Ok(None),
        _ => {
            let error = UnknownIcon {
                name: name.to_owned(),
            };
            Err(Error::new(ErrorKind::InvalidOperation, error.to_string()).with_source(error))
        }
    }
}

/// Puts the attributes first in the `<svg>` tag, since browsers keep the first of two attributes
/// with the same name. That lets `width="24"` replace the icon's own width.
fn with_attributes(svg: String, attributes: &str) -> String {
    if attributes.is_empty() {
        return svg;
    }

    svg.replacen("<svg ", &format!("<svg {attributes} "), 1)
}
