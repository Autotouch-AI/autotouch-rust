//! HTTP client and builder for the Autotouch AI REST API.

use std::env;
use std::fmt::{self, Write as _};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::auth::AuthClient;
use crate::companies::CompaniesClient;
use crate::error::{extract_error_message, Error, Result};
use crate::leads::LeadsClient;

/// Default base URL for the Autotouch REST API.
pub const DEFAULT_BASE_URL: &str = "https://app.autotouch.ai/api";

/// Default request timeout in seconds.
pub const DEFAULT_TIMEOUT_SECS: u64 = 30;

/// Crate version sent in the default `User-Agent` header.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Synchronous client for the Autotouch AI REST API.
#[derive(Clone)]
pub struct AutotouchClient {
    api_key: String,
    base_url: String,
    timeout: Duration,
    user_agent: String,
    agent: ureq::Agent,
}

impl fmt::Debug for AutotouchClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AutotouchClient")
            .field("api_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("user_agent", &self.user_agent)
            .finish()
    }
}

/// Builder for configuring an [`AutotouchClient`].
#[derive(Clone, Default)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: Option<String>,
    timeout: Option<Duration>,
    user_agent: Option<String>,
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .field("user_agent", &self.user_agent)
            .finish()
    }
}

impl ClientBuilder {
    /// Creates a new builder with default settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the Autotouch Developer API key (`Authorization: Bearer <api_key>`).
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Sets the API base URL. Defaults to [`DEFAULT_BASE_URL`].
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Sets the per-request timeout. Defaults to 30 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Sets a custom `User-Agent` header.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// Builds an [`AutotouchClient`], falling back to `AUTOTOUCH_API_KEY` and
    /// `AUTOTOUCH_BASE_URL` environment variables when not explicitly set.
    pub fn build(self) -> Result<AutotouchClient> {
        let raw_key = match self.api_key {
            Some(key) => key,
            None => env::var("AUTOTOUCH_API_KEY").unwrap_or_default(),
        };
        let api_key = raw_key.trim().to_string();
        if api_key.is_empty() {
            return Err(Error::Config(
                "missing Autotouch API key; pass an API key or set AUTOTOUCH_API_KEY".to_string(),
            ));
        }

        let raw_base_url = match self.base_url {
            Some(url) => url,
            None => env::var("AUTOTOUCH_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string()),
        };
        let base_url = raw_base_url.trim().trim_end_matches('/').to_string();
        if base_url.is_empty() {
            return Err(Error::Config(
                "base_url must be a non-empty URL".to_string(),
            ));
        }

        let timeout = self
            .timeout
            .unwrap_or_else(|| Duration::from_secs(DEFAULT_TIMEOUT_SECS));
        if timeout.is_zero() {
            return Err(Error::Config(
                "timeout must be greater than zero".to_string(),
            ));
        }

        let user_agent = self
            .user_agent
            .map(|ua| ua.trim().to_string())
            .filter(|ua| !ua.is_empty())
            .unwrap_or_else(|| format!("autotouch-rust/{SDK_VERSION}"));

        let agent = ureq::AgentBuilder::new().timeout(timeout).build();

        Ok(AutotouchClient {
            api_key,
            base_url,
            timeout,
            user_agent,
            agent,
        })
    }
}

impl AutotouchClient {
    /// Creates a new client using the provided API key and default settings.
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Self::builder().api_key(api_key).build()
    }

    /// Creates a new client reading `AUTOTOUCH_API_KEY` (and optionally
    /// `AUTOTOUCH_BASE_URL`) from the environment.
    pub fn from_env() -> Result<Self> {
        Self::builder().build()
    }

    /// Returns a [`ClientBuilder`] for customizing the client.
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// Returns the configured API base URL without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Returns the configured request timeout.
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// Returns the configured `User-Agent` header value.
    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// Returns the authentication resource client.
    pub fn auth(&self) -> AuthClient<'_> {
        AuthClient::new(self)
    }

    /// Returns the leads resource client.
    pub fn leads(&self) -> LeadsClient<'_> {
        LeadsClient::new(self)
    }

    /// Returns the companies resource client.
    pub fn companies(&self) -> CompaniesClient<'_> {
        CompaniesClient::new(self)
    }

    /// Sends an authenticated JSON request to the Autotouch API and deserializes the response.
    pub fn request<T, B>(&self, method: &str, path: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let normalized_path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        let url = format!("{}{normalized_path}", self.base_url);

        let req = self
            .agent
            .request(method, &url)
            .set("Authorization", &format!("Bearer {}", self.api_key))
            .set("Accept", "application/json")
            .set("User-Agent", &self.user_agent);

        let outcome = match body {
            Some(payload) => {
                let serialized = serde_json::to_string(payload)?;
                req.set("Content-Type", "application/json")
                    .send_string(&serialized)
            }
            None => req.call(),
        };

        match outcome {
            Ok(response) => {
                let text = response.into_string().map_err(|err| {
                    Error::Transport(format!("failed to read response body: {err}"))
                })?;
                if text.trim().is_empty() {
                    serde_json::from_value(Value::Null).map_err(Error::Serialization)
                } else {
                    serde_json::from_str(&text).map_err(Error::Serialization)
                }
            }
            Err(ureq::Error::Status(status, response)) => {
                let raw = response.into_string().ok();
                let parsed_body = raw
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .and_then(|s| serde_json::from_str::<Value>(s).ok());
                let message = extract_error_message(status, parsed_body.as_ref(), raw.as_deref());
                if status == 401 {
                    Err(Error::Auth {
                        status,
                        message,
                        body: parsed_body,
                    })
                } else {
                    Err(Error::Api {
                        status,
                        message,
                        body: parsed_body,
                    })
                }
            }
            Err(ureq::Error::Transport(transport)) => Err(Error::Transport(format!(
                "network error calling {method} {path}: {transport}"
            ))),
        }
    }
}

pub(crate) fn encode_path_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

pub(crate) fn normalize_id(value: &str, label: &str) -> Result<String> {
    let cleaned = value.trim();
    if cleaned.is_empty() {
        return Err(Error::Validation(format!(
            "{label} must be a non-empty string"
        )));
    }
    Ok(cleaned.to_string())
}

pub(crate) fn normalize_ids<I, S>(values: I, label: &str) -> Result<Vec<String>>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let ids: Vec<String> = values
        .into_iter()
        .map(|item| item.as_ref().trim().to_string())
        .filter(|item| !item.is_empty())
        .collect();
    if ids.is_empty() {
        return Err(Error::Validation(format!(
            "{label} must contain at least one non-empty ID"
        )));
    }
    Ok(ids)
}
