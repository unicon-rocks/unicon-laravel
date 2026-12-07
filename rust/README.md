<p align="center">
  <a href="https://unicon.rocks">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/unicon-rocks/unicon-laravel/main/art/logo-dark.svg">
      <img src="https://raw.githubusercontent.com/unicon-rocks/unicon-laravel/main/art/logo-light.svg" alt="Unicon" width="320">
    </picture>
  </a>
</p>

# Unicon for Laravel Rust

Unicon is a package for [Laravel Rust] that enables seamless, on-demand integration of over 200,000 icons from the [Iconify] API, with caching for optimized performance.

It is the Rust port of [Unicon for Laravel PHP][php], which lives in the same repository. Laravel Rust is in beta, so this package may change with it.

[Laravel Rust]: https://laravel.com/rust
[Iconify]: https://iconify.design/
[php]: https://github.com/unicon-rocks/unicon-laravel

## Installation

Add the crate to your application:

```bash
cargo add unicon-laravel
```

Then register its service provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(unicon::IconServiceProvider);
    })
```

## Usage

### In templates

Pass the name of an icon to `icon`, with any attributes for its `<svg>` element:

```html
{{ icon("heroicons:clock") }}
{{ icon("heroicons:clock", class="size-6") }}
```

Attributes whose names aren't valid identifiers go in a map:

```html
{{ icon("heroicons:clock", {"data-slot": "icon", "aria-hidden": "true"}, class="size-6") }}
```

An unknown icon is an error, except in production, where it renders nothing.

### In Rust

```rust
use laravel::view::{View, view};
use unicon::icon;

pub async fn show() -> laravel::Result<View> {
    Ok(view("clock", ()).with_html("clock", icon("heroicons:clock").await?))
}
```

`icon` fails with `UnknownIcon` when the icon can't be found. To handle missing icons yourself, inject `IconRenderer`, whose `render` method returns an `Option`.

### Preloading icons

A page waits for the icons it downloads the first time it renders. To download them ahead of time, run:

```bash
laravel icons:preload
```

The command finds icons whose names are written out in your `.html` templates. It can't find names that a template computes.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `UNICON_CLASS` | | Class names given to every icon a template renders |
| `UNICON_PREFIX` | | The icon set of names without a prefix |
| `UNICON_NAME` | `icon` | The name of the template function |
| `UNICON_CACHE_DISK` | `local` | The storage disk that caches icons |
| `UNICON_CACHE_PATH` | `icons` | The directory on that disk |
| `UNICON_ICONIFY_URL` | `https://api.iconify.design` | The URL of the Iconify API |
| `UNICON_ICONIFY_TIMEOUT` | `5` | Seconds to wait for the Iconify API |

You may also change `unicon::IconConfig` in your application's `with_config`.

## Example

The [example](https://github.com/unicon-rocks/unicon-laravel/tree/main/rust/example) directory has an application that shows each of these features.

## License

Unicon is open-source software licensed under the [MIT license](LICENSE).
