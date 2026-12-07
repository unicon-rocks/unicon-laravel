<p>
  <a href="https://unicon.rocks">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="art/logo-dark.svg">
      <img src="art/logo-light.svg" alt="Unicon" width="320">
    </picture>
  </a>
</p>

![GitHub License](https://img.shields.io/github/license/unicon-rocks/unicon-laravel)
![GitHub Tag](https://img.shields.io/github/v/tag/unicon-rocks/unicon-laravel?label=version)
![PHP Versions](https://img.shields.io/badge/php-%3E%3D8.2-blue)
![Laravel Versions](https://img.shields.io/badge/laravel-%3E%3D12-red)

Unicon is a package for [Laravel PHP][Laravel] and [Laravel Rust] that enables seamless, on-demand integration of over 200,000 icons from the [Iconify] API, with caching for optimized performance.

[Laravel]: https://laravel.com
[Laravel Rust]: https://laravel.com/rust
[Iconify]: https://iconify.design/

## Installation

### <img src="https://api.iconify.design/simple-icons/php.svg?color=%23777bb4&height=20" alt="" height="20"> Laravel PHP

You can install the package via [Composer] by running the following command.

```bash
composer require unicon-rocks/unicon-laravel
```

[Composer]: https://getcomposer.org

### <img src="https://api.iconify.design/simple-icons/rust.svg?color=%23ce6b3d&height=20" alt="" height="20"> Laravel Rust

You can install the crate via [Cargo] by running the following command.

```bash
cargo add unicon-laravel
```

Then register the service provider in `src/app.rs`.

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(unicon::IconServiceProvider);
    })
```

See the [Rust package](rust) for more details and an example application.

[Cargo]: https://doc.rust-lang.org/cargo/

## Documentation

The full documentation can be found at [unicon.rocks](https://unicon.rocks).

## License

Unicon is open-source software licensed under the [MIT license](LICENSE).
