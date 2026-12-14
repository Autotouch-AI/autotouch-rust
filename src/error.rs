//! Error types for the Autotouch SDK.

use std::fmt;

use serde_json::Value;

/// Result type alias using [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the Autotouch SDK.
#[derive(Debug)]
pub enum Error {
    /// Missing or invalid client configuration (for example, an empty API key).
    Config(String),
    /// Invalid input passed to an SDK method (for example, an empty ID).
    Validation(String),
    /// Authentication failed (HTTP 401).
    Auth {
        /// HTTP status code (`401`).
        status: u16,
        /// Human-readable error message from the API response.
        message: String,
        /// Parsed JSON response body, if available.
        body: Option<Value>,
    },
    /// Non-success HTTP response from the Autotouch API (HTTP 4xx/5xx other than 401).
    Api {
        /// HTTP status code returned by the API.
        status: u16,
        /// Human-readable error message from the API response.
        message: String,
        /// Parsed JSON response body, if available.
        body: Option<Value>,
    },
    /// Network or HTTP transport failure.
    Transport(String),
    /// JSON serialization or deserialization failure.
    Serialization(serde_json::Error),
}

impl Error {
    /// Returns the HTTP status code if this error came from an HTTP response.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Auth { status, .. } | Self::Api { status, .. } => Some(*status),
            Self::Config(_)
            | Self::Validation(_)
            | Self::Transport(_)
            | Self::Serialization(_) => None,
        }
    }

    /// Returns `true` if this is an authentication failure (HTTP 401).
    pub fn is_auth(&self) -> bool {
        matches!(self, Self::Auth { .. })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "configuration error: {msg}"),
            Self::Validation(msg) => write!(f, "validation error: {msg}"),
            Self::Auth {
                status, message, ..
            } => write!(f, "authentication error (HTTP {status}): {message}"),
            Self::Api {
                status, message, ..
            } => write!(f, "API error (HTTP {status}): {message}"),
            Self::Transport(msg) => write!(f, "transport error: {msg}"),
            Self::Serialization(err) => write!(f, "serialization error: {err}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialization(err) => Some(err),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for Error {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err)
    }
}

pub(crate) fn extract_error_message(
    status: u16,
    body: Option<&Value>,
    raw: Option<&str>,
) -> String {
    if let Some(value) = body {
        if let Some(detail) = value.get("detail") {
            if let Some(text) = detail.as_str() {
                if !text.trim().is_empty() {
                    return text.trim().to_string();
                }
            }
            if let Some(items) = detail.as_array() {
                let parts: Vec<String> = items
                    .iter()
                    .filter_map(|item| {
                        let msg = item.get("msg").and_then(Value::as_str)?;
                        let loc = item
                            .get("loc")
                            .and_then(Value::as_array)
                            .map(|parts| {
                                parts
                                    .iter()
                                    .filter_map(|p| {
                                        p.as_str()
                                            .map(ToString::to_string)
                                            .or_else(|| p.as_u64().map(|n| n.to_string()))
                                    })
                                    .collect::<Vec<_>>()
                                    .join(".")
                            })
                            .unwrap_or_default();
                        if loc.is_empty() {
                            Some(msg.to_string())
                        } else {
                            Some(format!("{loc}: {msg}"))
                        }
                    })
                    .collect();
                if !parts.is_empty() {
                    return parts.join("; ");
                }
            }
        }
        for key in ["message", "error"] {
            if let Some(text) = value.get(key).and_then(Value::as_str) {
                if !text.trim().is_empty() {
                    return text.trim().to_string();
                }
            }
        }
    }

    if let Some(text) = raw {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }

    format!("HTTP {status}")
}
