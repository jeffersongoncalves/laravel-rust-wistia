![Laravel Rust Wistia](banners/laravel-rust-wistia.png)

# Laravel Rust Wistia

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-wistia?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-wistia/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-wistia/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-wistia/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-wistia?style=flat-square)](LICENSE.md)

[Wistia](https://wistia.com/) Data API v1 client for [Laravel for Rust](https://laravel.com/rust): account, projects, medias, stats, visitors, events and captions.

Rust port of [jeffersongoncalves/laravel-wistia](https://github.com/jeffersongoncalves/laravel-wistia). The PHP client logs and returns `null`/`false` on failure; here every failure is an `Err` with Wistia's status and message.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-wistia = { git = "https://github.com/jeffersongoncalves/laravel-rust-wistia" }
```

```rust
providers.add(laravel_rust_wistia::WistiaServiceProvider);
```

| Env | Default | |
|---|---|---|
| `WISTIA_API_KEY` | empty | API token (basic-auth user) |
| `WISTIA_TIMEOUT` | `8` | Seconds |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_wistia::Wistia;

async fn videos(wistia: Inject<Wistia>) -> laravel::Result<()> {
    let medias = wistia.medias(&[("project_id", "abc123"), ("per_page", "25")]).await?;
    let stats = wistia.media_stats_by_date("m1x2y3", Some("2026-12-01"), Some("2026-12-07")).await?;
    let engagement = wistia.media_engagement("m1x2y3").await?;
    Ok(())
}
```

| Area | Calls |
|---|---|
| Account | `account()`, `account_stats()` |
| Projects | `projects(params)`, `project(id)`, `create_project(name, public, description)`, `update_project`, `delete_project`, `project_stats(id)` |
| Medias | `medias(params)`, `media(id)`, `update_media`, `delete_media`, `copy_media(id, project)`, `media_stats`, `media_stats_by_date(id, start, end)`, `media_engagement` |
| Visitors, events | `visitors(params)`, `visitor(key)`, `events(params)` |
| Captions | `captions(media)`, `create_caption(media, language, srt)` |

Lists come back as `Vec<Value>`, deletes as `()`, the rest as `serde_json::Value`; `get/post/put/delete` reach any other endpoint.

## Errors

`Result<_, WistiaError>`: `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
