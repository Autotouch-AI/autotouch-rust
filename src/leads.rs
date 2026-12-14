//! Leads resource (`/leads/*`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::client::{encode_path_segment, normalize_id, normalize_ids, AutotouchClient};
use crate::error::{Error, Result};
use crate::types::{BulkDeletePayload, DeleteResult};

/// Structured email address entry returned inside `Lead::email_addresses`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EmailAddress {
    /// Email address string (`email_addresses[].address`).
    #[serde(default)]
    pub address: Option<String>,
    /// Alternate email field, if returned by an endpoint.
    #[serde(default)]
    pub email: Option<String>,
    /// Alternate value field, if returned by an endpoint.
    #[serde(default)]
    pub value: Option<String>,
    /// Additional metadata fields (such as verification status or primary flag).
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl EmailAddress {
    /// Returns the email string from `address`, `email`, or `value`.
    pub fn as_str(&self) -> Option<&str> {
        self.address
            .as_deref()
            .or(self.email.as_deref())
            .or(self.value.as_deref())
    }
}

/// Entry in `Lead::email_addresses`, supporting either structured objects or plain strings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmailAddressEntry {
    /// Plain email address string.
    Plain(String),
    /// Structured email object (`{ "address": "..." }`).
    Detailed(EmailAddress),
}

impl EmailAddressEntry {
    /// Returns the underlying email address string, if present.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Plain(value) => Some(value.as_str()),
            Self::Detailed(entry) => entry.as_str(),
        }
    }
}

/// Lead record returned by the Autotouch API.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Lead {
    /// Lead identifier.
    #[serde(default, alias = "_id")]
    pub id: Option<String>,
    /// Primary email address, when present at top level.
    #[serde(default)]
    pub email: Option<String>,
    /// Contact email entries (query responses return emails in `email_addresses[].address`).
    #[serde(default)]
    pub email_addresses: Vec<EmailAddressEntry>,
    /// First name.
    #[serde(default)]
    pub first_name: Option<String>,
    /// Last name.
    #[serde(default)]
    pub last_name: Option<String>,
    /// Job title.
    #[serde(default)]
    pub title: Option<String>,
    /// Company name.
    #[serde(default)]
    pub company_name: Option<String>,
    /// Company domain.
    #[serde(default)]
    pub company_domain: Option<String>,
    /// LinkedIn profile URL.
    #[serde(default)]
    pub linkedin_url: Option<String>,
    /// Lead lifecycle status.
    #[serde(default)]
    pub lead_status: Option<String>,
    /// Notes associated with the lead.
    #[serde(default)]
    pub notes: Option<String>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Lead {
    /// Returns the lead's primary email from `email` or the first entry in `email_addresses`.
    pub fn primary_email(&self) -> Option<&str> {
        self.email
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .or_else(|| {
                self.email_addresses
                    .iter()
                    .filter_map(EmailAddressEntry::as_str)
                    .find(|value| !value.trim().is_empty())
            })
    }

    /// Performs a case-insensitive exact match against `email` and `email_addresses[].address`.
    pub fn matches_email(&self, target_email: &str) -> bool {
        let target = target_email.trim();
        if target.is_empty() {
            return false;
        }
        if let Some(primary) = self.email.as_deref() {
            if primary.trim().eq_ignore_ascii_case(target) {
                return true;
            }
        }
        self.email_addresses.iter().any(|entry| {
            entry
                .as_str()
                .is_some_and(|addr| addr.trim().eq_ignore_ascii_case(target))
        })
    }
}

/// Request payload for `POST /leads/`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateLeadRequest {
    /// Primary email address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// First name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Job title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Company name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Company domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_domain: Option<String>,
    /// LinkedIn profile URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_url: Option<String>,
    /// Phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Primary phone number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_phone: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State or province.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Free-form location string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Lead status (for example, `"new"` or `"qualified"`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lead_status: Option<String>,
    /// Notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Custom fields keyed by field slug.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<Map<String, Value>>,
    /// Additional top-level fields.
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
}

impl CreateLeadRequest {
    /// Creates an empty lead creation request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `email`.
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// Sets `first_name`.
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// Sets `last_name`.
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `title`.
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `company_name`.
    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    /// Sets `company_domain`.
    pub fn company_domain(mut self, value: impl Into<String>) -> Self {
        self.company_domain = Some(value.into());
        self
    }

    /// Sets `linkedin_url`.
    pub fn linkedin_url(mut self, value: impl Into<String>) -> Self {
        self.linkedin_url = Some(value.into());
        self
    }

    /// Sets `phone_number`.
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// Sets `primary_phone`.
    pub fn primary_phone(mut self, value: impl Into<String>) -> Self {
        self.primary_phone = Some(value.into());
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

    /// Sets `location`.
    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    /// Sets `lead_status`.
    pub fn lead_status(mut self, value: impl Into<String>) -> Self {
        self.lead_status = Some(value.into());
        self
    }

    /// Sets `notes`.
    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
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

/// Request payload for `PUT /leads/{id}` (scalar profile fields only).
///
/// To add email addresses or phone numbers to an existing lead, use
/// [`LeadsClient::add_contact_channels`] (`POST /leads/{id}/contact-channels`).
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateLeadRequest {
    /// First name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Job title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Company name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<String>,
    /// Company domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_domain: Option<String>,
    /// LinkedIn profile URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linkedin_url: Option<String>,
    /// City.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// State or province.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Country.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Free-form location string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Lead status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lead_status: Option<String>,
    /// Notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Additional scalar fields.
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
}

impl UpdateLeadRequest {
    /// Creates an empty lead update request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets `first_name`.
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// Sets `last_name`.
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// Sets `title`.
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Sets `company_name`.
    pub fn company_name(mut self, value: impl Into<String>) -> Self {
        self.company_name = Some(value.into());
        self
    }

    /// Sets `company_domain`.
    pub fn company_domain(mut self, value: impl Into<String>) -> Self {
        self.company_domain = Some(value.into());
        self
    }

    /// Sets `linkedin_url`.
    pub fn linkedin_url(mut self, value: impl Into<String>) -> Self {
        self.linkedin_url = Some(value.into());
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

    /// Sets `location`.
    pub fn location(mut self, value: impl Into<String>) -> Self {
        self.location = Some(value.into());
        self
    }

    /// Sets `lead_status`.
    pub fn lead_status(mut self, value: impl Into<String>) -> Self {
        self.lead_status = Some(value.into());
        self
    }

    /// Sets `notes`.
    pub fn notes(mut self, value: impl Into<String>) -> Self {
        self.notes = Some(value.into());
        self
    }

    /// Inserts an extra top-level JSON field.
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }

    /// Returns `true` when no fields are set on this update request.
    pub fn is_empty(&self) -> bool {
        self.first_name.is_none()
            && self.last_name.is_none()
            && self.title.is_none()
            && self.company_name.is_none()
            && self.company_domain.is_none()
            && self.linkedin_url.is_none()
            && self.city.is_none()
            && self.state.is_none()
            && self.country.is_none()
            && self.location.is_none()
            && self.lead_status.is_none()
            && self.notes.is_none()
            && self.extra.is_empty()
    }
}

/// Request payload for `POST /leads/{id}/contact-channels`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ContactChannelsRequest {
    /// Email addresses (strings or structured channel objects) to merge into the lead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<Value>>,
    /// Phone numbers (strings or structured channel objects) to merge into the lead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phones: Option<Vec<Value>>,
    /// Structured email address objects (`email_addresses`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_addresses: Option<Vec<Value>>,
    /// Structured phone number objects (`phone_numbers`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<Value>>,
}

impl ContactChannelsRequest {
    /// Creates an empty contact-channels request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an email address string to `emails`.
    pub fn with_email(mut self, email: impl Into<String>) -> Self {
        self.emails
            .get_or_insert_with(Vec::new)
            .push(Value::String(email.into()));
        self
    }

    /// Appends a phone number string to `phones`.
    pub fn with_phone(mut self, phone: impl Into<String>) -> Self {
        self.phones
            .get_or_insert_with(Vec::new)
            .push(Value::String(phone.into()));
        self
    }

    /// Sets `emails` directly.
    pub fn emails(mut self, emails: Vec<Value>) -> Self {
        self.emails = Some(emails);
        self
    }

    /// Sets `phones` directly.
    pub fn phones(mut self, phones: Vec<Value>) -> Self {
        self.phones = Some(phones);
        self
    }

    /// Sets `email_addresses` directly.
    pub fn email_addresses(mut self, email_addresses: Vec<Value>) -> Self {
        self.email_addresses = Some(email_addresses);
        self
    }

    /// Sets `phone_numbers` directly.
    pub fn phone_numbers(mut self, phone_numbers: Vec<Value>) -> Self {
        self.phone_numbers = Some(phone_numbers);
        self
    }

    fn has_any_channels(&self) -> bool {
        self.emails.as_ref().is_some_and(|v| !v.is_empty())
            || self.phones.as_ref().is_some_and(|v| !v.is_empty())
            || self.email_addresses.as_ref().is_some_and(|v| !v.is_empty())
            || self.phone_numbers.as_ref().is_some_and(|v| !v.is_empty())
    }
}

/// Request options for `POST /leads/query`.
#[derive(Debug, Clone, Default)]
pub struct LeadQueryRequest {
    /// Free-text search query.
    pub search: Option<String>,
    /// Filter descriptor object.
    pub filter: Option<Value>,
    /// Sort specifications.
    pub sort: Option<Vec<Value>>,
    /// Page size (defaults to `25`, must be at least `1`).
    pub limit: Option<u32>,
    /// Pagination cursor from a previous response.
    pub cursor: Option<String>,
    /// Whether to include `total_count` in the response.
    pub include_count: Option<bool>,
    /// Whether to include research data columns.
    pub include_research_data: Option<bool>,
    /// Optional subset of visible column IDs.
    pub visible_columns: Option<Vec<String>>,
    /// Additional query parameters.
    pub extra: Map<String, Value>,
}

impl LeadQueryRequest {
    /// Creates a new query request with default pagination (`limit = 25`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the free-text `search` term.
    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    /// Sets the `filter` descriptor.
    pub fn filter(mut self, filter: Value) -> Self {
        self.filter = Some(filter);
        self
    }

    /// Sets the `sort` specifications.
    pub fn sort(mut self, sort: Vec<Value>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Sets the pagination `limit` (must be at least `1`).
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets the pagination `cursor`.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Sets `include_count`.
    pub fn include_count(mut self, include: bool) -> Self {
        self.include_count = Some(include);
        self
    }

    /// Sets `include_research_data`.
    pub fn include_research_data(mut self, include: bool) -> Self {
        self.include_research_data = Some(include);
        self
    }

    /// Sets `visible_columns`.
    pub fn visible_columns(mut self, columns: Vec<String>) -> Self {
        self.visible_columns = Some(columns);
        self
    }

    /// Inserts an extra top-level JSON field.
    pub fn extra_field(mut self, key: impl Into<String>, value: Value) -> Self {
        self.extra.insert(key.into(), value);
        self
    }
}

#[derive(Serialize)]
struct LeadQueryPagination<'a> {
    limit: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
}

#[derive(Serialize)]
struct LeadQueryPayload<'a> {
    pagination: LeadQueryPagination<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    search: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter: Option<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<&'a [Value]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_count: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    include_research_data: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    visible_columns: Option<&'a [String]>,
    #[serde(flatten, skip_serializing_if = "Map::is_empty")]
    extra: &'a Map<String, Value>,
}

/// Response returned by `POST /leads/query`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LeadQueryResponse {
    /// Matching leads on this page.
    #[serde(default)]
    pub leads: Vec<Lead>,
    /// Cursor for fetching the next page, if any.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Whether additional pages exist.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Total number of matching leads, when `include_count` is requested.
    #[serde(default)]
    pub total_count: Option<u64>,
    /// Additional fields returned by the API.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Client for lead endpoints.
#[derive(Debug, Clone, Copy)]
pub struct LeadsClient<'a> {
    client: &'a AutotouchClient,
}

impl<'a> LeadsClient<'a> {
    pub(crate) fn new(client: &'a AutotouchClient) -> Self {
        Self { client }
    }

    /// Creates a new lead via `POST /leads/`.
    pub fn create(&self, request: &CreateLeadRequest) -> Result<Lead> {
        self.client.request("POST", "/leads/", Some(request))
    }

    /// Fetches a lead by ID via `GET /leads/{id}`.
    pub fn get(&self, lead_id: &str) -> Result<Lead> {
        let id = normalize_id(lead_id, "lead_id")?;
        let path = format!("/leads/{}", encode_path_segment(&id));
        self.client.request::<Lead, ()>("GET", &path, None)
    }

    /// Updates scalar profile fields on an existing lead via `PUT /leads/{id}`.
    ///
    /// To add email addresses or phone numbers, call [`Self::add_contact_channels`].
    pub fn update(&self, lead_id: &str, request: &UpdateLeadRequest) -> Result<Lead> {
        let id = normalize_id(lead_id, "lead_id")?;
        let path = format!("/leads/{}", encode_path_segment(&id));
        self.client.request("PUT", &path, Some(request))
    }

    /// Merges contact channels (emails and/or phone numbers) onto an existing lead
    /// via `POST /leads/{id}/contact-channels`.
    pub fn add_contact_channels(
        &self,
        lead_id: &str,
        request: &ContactChannelsRequest,
    ) -> Result<Value> {
        let id = normalize_id(lead_id, "lead_id")?;
        if !request.has_any_channels() {
            return Err(Error::Validation(
                "provide at least one email or phone contact channel".to_string(),
            ));
        }
        let path = format!("/leads/{}/contact-channels", encode_path_segment(&id));
        self.client.request("POST", &path, Some(request))
    }

    /// Searches, filters, and paginates leads via `POST /leads/query`.
    pub fn query(&self, request: &LeadQueryRequest) -> Result<LeadQueryResponse> {
        let limit = request.limit.unwrap_or(25);
        if limit == 0 {
            return Err(Error::Validation("limit must be at least 1".to_string()));
        }

        let payload = LeadQueryPayload {
            pagination: LeadQueryPagination {
                limit,
                cursor: request.cursor.as_deref(),
            },
            search: request.search.as_deref(),
            filter: request.filter.as_ref(),
            sort: request.sort.as_deref(),
            include_count: request.include_count,
            include_research_data: request.include_research_data,
            visible_columns: request.visible_columns.as_deref(),
            extra: &request.extra,
        };
        self.client.request("POST", "/leads/query", Some(&payload))
    }

    /// Finds a lead by exact case-insensitive email match and updates its scalar profile
    /// fields via `PUT /leads/{id}`, or creates a new lead via `POST /leads/`.
    pub fn upsert_by_email(&self, email: &str, request: &CreateLeadRequest) -> Result<Lead> {
        let normalized_email = normalize_id(email, "email")?;
        let page = self.query(&LeadQueryRequest::new().search(&normalized_email).limit(25))?;

        if let Some(existing) = page
            .leads
            .into_iter()
            .find(|lead| lead.matches_email(&normalized_email))
        {
            if let Some(existing_id) = existing.id.as_deref() {
                let update = UpdateLeadRequest {
                    first_name: request.first_name.clone(),
                    last_name: request.last_name.clone(),
                    title: request.title.clone(),
                    company_name: request.company_name.clone(),
                    company_domain: request.company_domain.clone(),
                    linkedin_url: request.linkedin_url.clone(),
                    city: request.city.clone(),
                    state: request.state.clone(),
                    country: request.country.clone(),
                    location: request.location.clone(),
                    lead_status: request.lead_status.clone(),
                    notes: request.notes.clone(),
                    extra: request.extra.clone(),
                };
                if !update.is_empty() {
                    return self.update(existing_id, &update);
                }
                return Ok(existing);
            }
        }

        let mut create_req = request.clone();
        create_req.email = Some(normalized_email);
        self.create(&create_req)
    }

    /// Deletes one or more leads by ID via `POST /leads/delete`.
    pub fn delete<I, S>(&self, lead_ids: I) -> Result<DeleteResult>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let ids = normalize_ids(lead_ids, "lead_ids")?;
        let payload = BulkDeletePayload::from_ids(ids);
        self.client.request("POST", "/leads/delete", Some(&payload))
    }
}
