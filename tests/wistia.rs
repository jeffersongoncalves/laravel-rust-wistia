use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_wistia::{Wistia, WistiaConfig, WistiaError};
use serde_json::{Value, json};

fn wistia() -> Wistia {
    Wistia::new(WistiaConfig {
        token: "tok".into(),
        ..WistiaConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake()
                .with(
                    "*/medias.json*",
                    json!([{ "hashed_id": "m1" }, { "hashed_id": "m2" }]),
                )
                .with("*", json!({ "id": 1 }));
            let wistia = wistia();
            let medias = wistia
                .medias(&[("project_id", "p1"), ("per_page", "10")])
                .await?;
            assert_eq!(medias.len(), 2);
            wistia.create_project("Demos", Some(false), None).await?;
            wistia
                .media_stats_by_date("m1", Some("2026-12-01"), None)
                .await?;
            wistia.delete_media("m1").await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://api.wistia.com/v1/medias.json?project_id=p1&per_page=10"
            );
            assert_eq!(sent[0].header("authorization"), Some("Basic dG9rOg=="));
            assert_eq!(
                sent[1].json::<Value>().unwrap(),
                json!({ "name": "Demos", "public": false })
            );
            assert_eq!(
                sent[2].url(),
                "https://api.wistia.com/v1/stats/medias/m1/by_date.json?start_date=2026-12-01"
            );
            assert_eq!(sent[3].method(), "DELETE");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reports_errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(404)
                    .json(json!({ "error": "Media not found" })),
            );
            match wistia().media("nope").await {
                Err(WistiaError::Api {
                    status, message, ..
                }) => {
                    assert_eq!((status, message.as_str()), (404, "Media not found"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
