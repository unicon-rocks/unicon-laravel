# Unicon example

A small Laravel Rust application that renders icons with Unicon. It needs no database and no Node.js.

From this directory, create the application's `.env` file and encryption key:

```bash
cp .env.example .env
```

```bash
cargo run -- key:generate
```

Then start the server, and open <http://localhost:8000>:

```bash
cargo run
```

To download the icons before the first visit, run `cargo run -- icons:preload`. Icons are cached in `storage/app/private/icons`.

## Deploying to Laravel Cloud

The example builds from the workspace, so set the application's root directory to `rust`, with these settings:

| Setting | Value |
| --- | --- |
| Build commands | `cargo build --release --locked -p unicon-example`<br>`APP_BASE_PATH=example UNICON_PREFIX=lucide cargo run --release --locked -p unicon-example -- icons:preload` |
| Start command | `unicon-example` |
| Environment variables | `APP_NAME="Unicon example"`<br>`APP_URL`, set to the address of the environment<br>`APP_BASE_PATH=example`<br>`UNICON_PREFIX=lucide`<br>`UNICON_CLASS=icon` |

In production, Laravel only answers requests for the host in `APP_URL`. The example needs no deploy commands, and no database.

## Files

| File | Shows |
| --- | --- |
| `src/app.rs` | Registering `IconServiceProvider` |
| `.env.example` | Configuring a default prefix and class |
| `resources/views/home.html` | Rendering icons in templates |
| `resources/views/components/button.html` | Rendering icons in a component |
| `src/http/handlers/home.rs` | Rendering icons in Rust |
| `tests/home.rs` | Faking the Iconify API in tests |
