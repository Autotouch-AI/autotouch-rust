//! Shared request and response types for the Autotouch API.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Selection payload used by bulk delete endpoints (`/leads/delete`, `/companies/delete`).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct BulkDeletePayload {
    pub selection: BulkIdSelection,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct BulkIdSelection {
    pub mode: &'static str,
    pub ids: Vec<String>,
}

impl BulkDeletePayload {
    pub(crate) fn from_ids(ids: Vec<String>) -> Self {
        Self {
            selection: BulkIdSelection { mode: "ids", ids },
        }
    }
}

/// Response returned by bulk delete endpoints (`POST /leads/delete`, `POST /companies/delete`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeleteResult {
    /// Whether the delete request was accepted.
    #[serde(default)]
    pub success: Option<bool>,
    /// Current job or operation status.
    #[serde(default)]
    pub status: Option<String>,
    /// Background job identifier, when queued asynchronously.
    #[serde(default)]
    pub job_id: Option<String>,
    /// Background task identifier, when queued asynchronously.
    #[serde(default)]
    pub task_id: Option<String>,
    /// Operation run identifier, when tracked as an operation run.
    #[serde(default)]
    pub operation_run_id: Option<String>,
    /// Number of matched records.
    #[serde(default)]
    pub matched_count: Option<u64>,
    /// Number of queued records.
    #[serde(default)]
    pub queued_count: Option<u64>,
    /// Human-readable status message.
    #[serde(default)]
    pub message: Option<String>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
