//! Authentication resource (`GET /auth/check`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::client::AutotouchClient;
use crate::error::Result;

/// Response returned by `GET /auth/check`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthCheckResponse {
    /// Whether the credentials are valid.
    #[serde(default)]
    pub ok: Option<bool>,
    /// Authentication mechanism (for example, `"api_key"`).
    #[serde(default)]
    pub auth_type: Option<String>,
    /// Authenticated user ID.
    #[serde(default)]
    pub user_id: Option<String>,
    /// Authenticated user email address.
    #[serde(default)]
    pub email: Option<String>,
    /// Organization ID associated with the API key.
    #[serde(default)]
    pub organization_id: Option<String>,
    /// Developer API key identifier.
    #[serde(default)]
    pub api_key_id: Option<String>,
    /// Developer API key display name.
    #[serde(default)]
    pub api_key_name: Option<String>,
    /// Scopes granted to the API key.
    #[serde(default)]
    pub granted_scopes: Vec<String>,
    /// Sales scopes missing from the API key, if any.
    #[serde(default)]
    pub missing_sales_scopes: Vec<String>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Client for authentication endpoints.
#[derive(Debug, Clone, Copy)]
pub struct AuthClient<'a> {
    client: &'a AutotouchClient,
}

impl<'a> AuthClient<'a> {
    pub(crate) fn new(client: &'a AutotouchClient) -> Self {
        Self { client }
    }

    /// Verifies the configured API key and returns granted scopes via `GET /auth/check`.
    pub fn check(&self) -> Result<AuthCheckResponse> {
        self.client
            .request::<AuthCheckResponse, ()>("GET", "/auth/check", None)
    }
}
