# Porting notes

How this crate maps to [the PHP package](..) at `e5989ce`.

## API

| PHP | Rust |
| --- | --- |
| `<x-icon name="a:b" class="c" />` | `{{ icon("a:b", class="c") }}` |
| `icon('a:b')`, `Icon::render('a:b')` | `unicon::icon("a:b").await?` |
| `IconRenderer::render(): ?string` | `IconRenderer::render() -> Result<Option<Html>>` |
| `UnknownIconException` | `UnknownIcon` |
| `InvalidArgumentException` (no prefix) | `MissingPrefix` |
| `IconServiceProvider` | `IconServiceProvider` |
| `config/unicon.php` | `IconConfig`, read from `UNICON_*` variables |
| `icons:preload` | `icons:preload` |
| `IconCache`, `IconDownloader` | Private; tests use `storage::fake` and `client::fake` |

## Tests

| PHP | Rust |
| --- | --- |
| `BladeComponentTest` (4 tests) | The tests of the same names in `tests/template.rs` |
| `IconDownloaderTest` (2 tests) | The tests of the same names in `tests/renderer.rs` |
| `IconRendererTest::it_retrieves_the_icon_from_the_iconify_api_on_first_render` | `it_downloads_the_icon_from_the_iconify_api` |
| `IconRendererTest` (the other 2 tests) | The tests of the same names in `tests/renderer.rs` |
| `IconFacadeTest`, `IconHelperTest` | `it_downloads_the_icon_from_the_iconify_api`, which calls `icon` |

## Deliberate differences

- `icons:preload` works when a template has no icons. The PHP command fails with a `TypeError`.
- `icon` returns an `UnknownIcon` error for a missing icon. The PHP helper fails with a `TypeError`.
- `icons:preload` warns about icons it can't find, and skips `target` rather than `vendor`, since
  `resources/views/vendor` holds an application's overrides of package views.
- Failed downloads and cache writes are logged. PHP ignores them.
- `IconCache::clear` is gone. Only the PHP tests used it, and it ignored the configured path.
- Of `iconify.request_options`, only the timeout has a setting. Other options belong to the
  application's HTTP client.
- Attributes are added to the first `<svg>` tag only, not to SVGs nested in the icon.

## Preserved behavior

- Unknown icons are errors, except in production, where they render nothing. A missing prefix is
  always an error.
- Attributes go before the icon's own, so `width="24"` appears alongside the icon's `width="1em"`.
  Browsers keep the first.
- An empty `200` response is cached, then treated as an unknown icon by templates.

## Waiting in templates

Templates render synchronously, but the HTTP client and storage are async. `src/bridge.rs` waits
with `block_in_place` on the server's multi-threaded runtime. `#[laravel::test]` uses a
single-threaded runtime, where that would panic, so there the work moves to a thread of its own.
