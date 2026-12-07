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

| File | Shows |
| --- | --- |
| `src/app.rs` | Registering `IconServiceProvider` |
| `.env.example` | Configuring a default prefix and class |
| `resources/views/home.html` | Rendering icons in templates |
| `resources/views/components/button.html` | Rendering icons in a component |
| `src/http/handlers/home.rs` | Rendering icons in Rust |
| `tests/home.rs` | Faking the Iconify API in tests |
