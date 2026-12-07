//! Wistia Data API v1 client for Laravel for Rust: account, projects, medias, stats, visitors,
//! events and captions.

use std::fmt;
use std::time::Duration;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Map, Value, json};

/// Package config, read from `WISTIA_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WistiaConfig {
    /// API token, `WISTIA_API_KEY`, sent as the basic-auth user.
    pub token: String,
    /// `WISTIA_TIMEOUT` (seconds), default 8.
    pub timeout: Duration,
    /// Default `https://api.wistia.com/v1`.
    pub base_url: String,
}

impl Default for WistiaConfig {
    fn default() -> Self {
        Self {
            token: String::new(),
            timeout: Duration::from_secs(8),
            base_url: "https://api.wistia.com/v1".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum WistiaError {
    /// Wistia refused the call: its `error` (else the raw body), the HTTP status and the decoded
    /// body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for WistiaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Wistia request failed: {error}"),
        }
    }
}

impl std::error::Error for WistiaError {}

pub type Result<T> = std::result::Result<T, WistiaError>;

/// Query parameters (`page`, `per_page`, `sort_by`, `project_id`, `media_id`, ...).
pub type Params<'a> = &'a [(&'a str, &'a str)];

fn query(params: Params<'_>) -> Vec<(&str, String)> {
    params.iter().map(|(k, v)| (*k, (*v).to_owned())).collect()
}

fn list(body: Value) -> Vec<Value> {
    match body {
        Value::Array(items) => items,
        Value::Object(map) => map.into_iter().map(|(_, v)| v).collect(),
        _ => Vec::new(),
    }
}

/// A JSON object of the pairs whose value is set.
fn fields<const N: usize>(pairs: [(&str, Option<Value>); N]) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .filter_map(|(k, v)| Some((k.to_owned(), v?)))
            .collect::<Map<_, _>>(),
    )
}

/// Wistia Data API v1 client.
#[derive(Debug, Clone, Default)]
pub struct Wistia {
    config: WistiaConfig,
}

#[allow(clippy::missing_errors_doc)]
impl Wistia {
    #[must_use]
    pub fn new(config: WistiaConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let mut pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .timeout(self.config.timeout)
            .accept_json();
        if !self.config.token.is_empty() {
            pending = pending.basic_auth(&self.config.token, "");
        }
        let response = request(pending).send().await.map_err(WistiaError::Http)?;
        let text = response.text().into_owned();
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["error"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| (!text.is_empty()).then(|| text.clone()))
                .unwrap_or_else(|| format!("Wistia API error (HTTP {status})."));
            return Err(WistiaError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, params: Params<'_>) -> Result<Value> {
        let query = query(params);
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(path).json(body)).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.put(path).json(body)).await
    }

    pub async fn delete(&self, path: &str) -> Result<()> {
        self.send(|r| r.delete(path)).await.map(drop)
    }

    pub async fn account(&self) -> Result<Value> {
        self.get("/account.json", &[]).await
    }

    // Projects

    pub async fn projects(&self, params: Params<'_>) -> Result<Vec<Value>> {
        self.get("/projects.json", params).await.map(list)
    }

    pub async fn project(&self, id: &str) -> Result<Value> {
        self.get(&format!("/projects/{id}.json"), &[]).await
    }

    pub async fn create_project(
        &self,
        name: &str,
        public: Option<bool>,
        description: Option<&str>,
    ) -> Result<Value> {
        let body = fields([
            ("name", Some(json!(name))),
            ("public", public.map(Value::from)),
            ("description", description.map(Value::from)),
        ]);
        self.post("/projects.json", body).await
    }

    pub async fn update_project(&self, id: &str, attributes: Value) -> Result<Value> {
        self.put(&format!("/projects/{id}.json"), attributes).await
    }

    pub async fn delete_project(&self, id: &str) -> Result<()> {
        self.delete(&format!("/projects/{id}.json")).await
    }

    // Medias

    pub async fn medias(&self, params: Params<'_>) -> Result<Vec<Value>> {
        self.get("/medias.json", params).await.map(list)
    }

    pub async fn media(&self, id: &str) -> Result<Value> {
        self.get(&format!("/medias/{id}.json"), &[]).await
    }

    pub async fn update_media(&self, id: &str, attributes: Value) -> Result<Value> {
        self.put(&format!("/medias/{id}.json"), attributes).await
    }

    pub async fn delete_media(&self, id: &str) -> Result<()> {
        self.delete(&format!("/medias/{id}.json")).await
    }

    /// Copy into another project (default: the same one).
    pub async fn copy_media(&self, id: &str, target_project_id: Option<&str>) -> Result<Value> {
        let body = fields([("project_id", target_project_id.map(Value::from))]);
        self.post(&format!("/medias/{id}/copy.json"), body).await
    }

    pub async fn media_stats(&self, id: &str) -> Result<Value> {
        self.get(&format!("/medias/{id}/stats.json"), &[]).await
    }

    // Stats

    pub async fn account_stats(&self) -> Result<Value> {
        self.get("/stats/account.json", &[]).await
    }

    pub async fn project_stats(&self, id: &str) -> Result<Value> {
        self.get(&format!("/stats/projects/{id}.json"), &[]).await
    }

    /// Daily stats, optionally between `YYYY-MM-DD` dates.
    pub async fn media_stats_by_date(
        &self,
        id: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Result<Value> {
        let mut params = Vec::new();
        params.extend(start_date.map(|d| ("start_date", d)));
        params.extend(end_date.map(|d| ("end_date", d)));
        self.get(&format!("/stats/medias/{id}/by_date.json"), &params)
            .await
    }

    pub async fn media_engagement(&self, id: &str) -> Result<Value> {
        self.get(&format!("/stats/medias/{id}/engagement.json"), &[])
            .await
    }

    pub async fn visitors(&self, params: Params<'_>) -> Result<Vec<Value>> {
        self.get("/stats/visitors.json", params).await.map(list)
    }

    pub async fn visitor(&self, key: &str) -> Result<Value> {
        self.get(&format!("/stats/visitors/{key}.json"), &[]).await
    }

    pub async fn events(&self, params: Params<'_>) -> Result<Vec<Value>> {
        self.get("/stats/events.json", params).await.map(list)
    }

    // Captions

    pub async fn captions(&self, media_id: &str) -> Result<Vec<Value>> {
        self.get(&format!("/medias/{media_id}/captions.json"), &[])
            .await
            .map(list)
    }

    /// `language`: ISO 639-2 code (`eng`, `por`, ...); `caption_file`: SRT contents.
    pub async fn create_caption(
        &self,
        media_id: &str,
        language: &str,
        caption_file: Option<&str>,
    ) -> Result<Value> {
        let body = fields([
            ("language", Some(json!(language))),
            ("caption_file", caption_file.map(Value::from)),
        ]);
        self.post(&format!("/medias/{media_id}/captions.json"), body)
            .await
    }
}

/// Reads `WISTIA_*` and registers a shared [`Wistia`] (`Inject<Wistia>`).
pub struct WistiaServiceProvider;

impl ServiceProvider for WistiaServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = WistiaConfig::default();
        config.set(WistiaConfig {
            token: env.get("WISTIA_API_KEY").unwrap_or_default(),
            timeout: env
                .get::<u64>("WISTIA_TIMEOUT")
                .map_or(defaults.timeout, Duration::from_secs),
            base_url: defaults.base_url,
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<WistiaConfig>().clone();
        app.instance(Wistia::new(config));
    }
}
