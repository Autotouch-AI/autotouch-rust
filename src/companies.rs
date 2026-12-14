//! Companies resource (`/companies/*`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::client::{encode_path_segment, normalize_id, normalize_ids, AutotouchClient};
use crate::error::{Error, Result};
use crate::types::{BulkDeletePayload, DeleteResult};

/// Company record returned by the Autotouch API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Company {
    /// Company identifier.
    #[serde(default, alias = "_id")]
    pub id: Option<String>,
    /// Company name.
    #[serde(default)]
    pub name: Option<String>,
    /// Primary company domain.
    #[serde(default)]
    pub domain: Option<String>,
    /// Industry classification.
    #[serde(default)]
    pub industry: Option<String>,
    /// Employee count (string or numeric value depending on source).
    #[serde(default)]
    pub employee_count: Option<Value>,
    /// Main phone number.
    #[serde(default)]
    pub phone: Option<String>,
    /// LinkedIn company URL.
    #[serde(default)]
    pub linkedin_url: Option<String>,
    /// Free-form location string.
    #[serde(default)]
    pub location: Option<String>,
    /// City.
    #[serde(default)]
    pub city: Option<String>,
    /// State or province.
    #[serde(default)]
    pub state: Option<String>,
    /// Country.
    #[serde(default)]
    pub country: Option<String>,
    /// Postal or ZIP code.
    #[serde(default)]
    pub zip_code: Option<String>,
    /// IANA timezone identifier.
    #[serde(default)]
    pub timezone: Option<String>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Request payload for `POST /companies/`.
///
/// `employee_count` is serialized as a JSON string to match the API schema.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateCompanyRequest {
    /// Company name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Company domain (for example, `"acme.com"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Industry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// Employee count serialized as a string (for example, `"120"` or `"51-200"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_count: Option<String>,
    /// Phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// LinkedIn company URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_url: Option<String>,
    /// Location string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State or province.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Postal or ZIP code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_code: Option<String>,
    /// IANA timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Custom fields keyed by field slug.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Map<String, Value>>,
    /// Additional top-level fields.
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
}

impl CreateCompanyRequest {
    /// Creates an empty company creation request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `name`.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `domain`.
    pub fn domain(mut self, value: impl Into<String>) -> Self {
        self.domain = Some(value.into());
        self
    }

    /// Sets `industry`.
    pub fn industry(mut self, value: impl Into<String>) -> Self {
        self.industry = Some(value.into());
        self
    }

    /// Sets `employee_count`, converting numbers or strings into a JSON string.
    pub fn employee_count(mut self, value: impl ToString) -> Self {
        self.employee_count = Some(value.to_string());
        self
    }

    /// Sets `phone`.
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// Sets `linkedin_url`.
    pub fn linkedin_url(mut self, value: impl Into<String>) -> Self {
        self.linkedin_url = Some(value.into());
        self
    }

    /// Sets `location`.
    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    /// Sets `city`.
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    /// Sets `state`.
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// Sets `country`.
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    /// Sets `zip_code`.
    pub fn zip_code(mut self, value: impl Into<String>) -> Self {
        self.zip_code = Some(value.into());
        self
    }

    /// Sets `timezone`.
    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Sets `custom_fields`.
    pub fn custom_fields(mut self, fields: Map<String, Value>) -> Self {
        self.custom_fields = Some(fields);
        self
    }

    /// Inserts an extra top-level JSON field.
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// Request payload for `PATCH /companies/{id}` (immutable `domain` is intentionally omitted).
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateCompanyRequest {
    /// Company name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Industry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub industry: Option<String>,
    /// Employee count serialized as a string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub employee_count: Option<String>,
    /// Phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// LinkedIn company URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_url: Option<String>,
    /// Location string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State or province.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Postal or ZIP code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip_code: Option<String>,
    /// IANA timezone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Additional mutable fields.
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
}

impl UpdateCompanyRequest {
    /// Creates an empty company update request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `name`.
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Sets `industry`.
    pub fn industry(mut self, value: impl Into<String>) -> Self {
        self.industry = Some(value.into());
        self
    }

    /// Sets `employee_count`, converting numbers or strings into a JSON string.
    pub fn employee_count(mut self, value: impl ToString) -> Self {
        self.employee_count = Some(value.to_string());
        self
    }

    /// Sets `phone`.
    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    /// Sets `linkedin_url`.
    pub fn linkedin_url(mut self, value: impl Into<String>) -> Self {
        self.linkedin_url = Some(value.into());
        self
    }

    /// Sets `location`.
    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    /// Sets `city`.
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    /// Sets `state`.
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// Sets `country`.
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.country = Some(value.into());
        self
    }

    /// Sets `zip_code`.
    pub fn zip_code(mut self, value: impl Into<String>) -> Self {
        self.zip_code = Some(value.into());
        self
    }

    /// Sets `timezone`.
    pub fn timezone(mut self, value: impl Into<String>) -> Self {
        self.timezone = Some(value.into());
        self
    }

    /// Inserts an extra top-level JSON field.
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

/// Request options for `POST /companies/query`.
#[derive(Debug, Clone, Default)]
pub struct CompanyQueryRequest {
    /// Free-text search query.
    pub search: Option<String>,
    /// Whether to return only qualified companies (defaults to `false`).
    pub qualified_only: bool,
    /// Filter descriptor object.
    pub filter: Option<Value>,
    /// Sort field name.
    pub sort: Option<String>,
    /// Sort direction (`"asc"` or `"desc"`).
    pub order: Option<String>,
    /// Maximum number of records per page (defaults to `25`, must be at least `1`).
    pub limit: Option<u32>,
    /// Offset for offset-based pagination.
    pub offset: Option<u32>,
    /// Cursor for cursor-based pagination.
    pub cursor: Option<String>,
    /// Whether to include company memory fields.
    pub include_memory: Option<bool>,
    /// Subset of columns to return.
    pub columns: Option<Vec<String>>,
    /// Additional query parameters.
    pub extra: Map<String, Value>,
}

impl CompanyQueryRequest {
    /// Creates a new company query request (`qualified_only = false`, `limit = 25`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the free-text `search` term.
    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Sets `qualified_only`.
    pub fn qualified_only(mut self, qualified_only: bool) -> Self {
        self.qualified_only = qualified_only;
        self
    }

    /// Sets the `filter` descriptor.
    pub fn filter(mut self, filter: Value) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Sets the `sort` field name.
    pub fn sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    /// Sets the sort `order` (`"asc"` or `"desc"`).
    pub fn order(mut self, order: impl Into<String>) -> Self {
        self.order = Some(order.into());
        self
    }

    /// Sets the page `limit` (must be at least `1`).
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the pagination `offset`.
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the pagination `cursor`.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Sets `include_memory`.
    pub fn include_memory(mut self, include: bool) -> Self {
        self.include_memory = Some(include);
        self
    }

    /// Sets `columns`.
    pub fn columns(mut self, columns: Vec<String>) -> Self {
        self.columns = Some(columns);
        self
    }

    /// Inserts an extra top-level JSON field.
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

#[derive(Serialize)]
struct CompanyQueryPayload<'a> {
    qualified_only: bool,
    limit: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    search: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter: Option<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_memory: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    columns: Option<&'a [String]>,
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    extra: &'a Map<String, Value>,
}

/// Response returned by `POST /companies/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompanyQueryResponse {
    /// Matching companies on this page.
    #[serde(default)]
    pub companies: Vec<Company>,
    /// Cursor for fetching the next page, if any.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Whether additional pages exist.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Total number of matching companies, when provided.
    #[serde(default)]
    pub total_count: Option<u64>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Client for company endpoints.
#[derive(Debug, Clone, Copy)]
pub struct CompaniesClient<'a> {
    client: &'a AutotouchClient,
}

impl<'a> CompaniesClient<'a> {
    pub(crate) fn new(client: &'a AutotouchClient) -> Self {
        Self { client }
    }

    /// Creates a new company via `POST /companies/`.
    pub fn create(&self, request: &CreateCompanyRequest) -> Result<Company> {
        self.client.request("POST", "/companies/", Some(request))
    }

    /// Fetches a company by ID via `GET /companies/{id}`.
    pub fn get(&self, company_id: &str) -> Result<Company> {
        let id = normalize_id(company_id, "company_id")?;
        let path = format!("/companies/{}", encode_path_segment(&id));
        self.client.request::<Company, ()>("GET", &path, None)
    }

    /// Updates mutable fields on an existing company via `PATCH /companies/{id}`.
    pub fn update(&self, company_id: &str, request: &UpdateCompanyRequest) -> Result<Company> {
        let id = normalize_id(company_id, "company_id")?;
        let path = format!("/companies/{}", encode_path_segment(&id));
        self.client.request("PATCH", &path, Some(request))
    }

    /// Searches, filters, and paginates companies via `POST /companies/query`.
    pub fn query(&self, request: &CompanyQueryRequest) -> Result<CompanyQueryResponse> {
        let limit = request.limit.unwrap_or(25);
        if limit == 0 {
            return Err(Error::Validation("limit must be at least 1".to_string()));
        }

        let payload = CompanyQueryPayload {
            qualified_only: request.qualified_only,
            limit,
            search: request.search.as_deref(),
            filter: request.filter.as_ref(),
            sort: request.sort.as_deref(),
            order: request.order.as_deref(),
            offset: request.offset,
            cursor: request.cursor.as_deref(),
            include_memory: request.include_memory,
            columns: request.columns.as_deref(),
            extra: &request.extra,
        };
        self.client
            .request("POST", "/companies/query", Some(&payload))
    }

    /// Deletes one or more companies by ID via `POST /companies/delete`.
    pub fn delete<I, S>(&self, company_ids: I) -> Result<DeleteResult>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let ids = normalize_ids(company_ids, "company_ids")?;
        let payload = BulkDeletePayload::from_ids(ids);
        self.client
            .request("POST", "/companies/delete", Some(&payload))
    }
}
