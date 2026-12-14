//! Official Rust SDK for the [Autotouch AI](https://www.autotouch.ai) REST API.
//!
//! # Quickstart
//!
//! ```rust,no_run
//! use autotouch::{AutotouchClient, CreateLeadRequest};
//!
//! fn main() -> autotouch::Result<()> {
//!     let client = AutotouchClient::from_env()?;
//!     let auth = client.auth().check()?;
//!     println!("Authenticated as {:?}", auth.email);
//!
//!     let lead = client.leads().create(
//!         &CreateLeadRequest::new()
//!             .email("alex@acme.com")
//!             .first_name("Alex")
//!             .last_name("Rivera")
//!             .title("VP of Sales")
//!             .company_name("Acme Corp"),
//!     )?;
//!     println!("Created lead {:?}", lead.id);
//!     Ok(())
//! }
//! ```
//!
//! See the [REST API Quickstart](https://www.autotouch.ai/docs/api/quickstart) for scopes and
//! endpoint details.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod auth;
pub mod client;
pub mod companies;
pub mod error;
pub mod leads;
pub mod types;

pub use crate::auth::{AuthCheckResponse, AuthClient};
pub use crate::client::{
    AutotouchClient, ClientBuilder, DEFAULT_BASE_URL, DEFAULT_TIMEOUT_SECS, SDK_VERSION,
};
pub use crate::companies::{
    CompaniesClient, Company, CompanyQueryRequest, CompanyQueryResponse, CreateCompanyRequest,
    UpdateCompanyRequest,
};
pub use crate::error::{Error, Result};
pub use crate::leads::{
    ContactChannelsRequest, CreateLeadRequest, EmailAddress, EmailAddressEntry, Lead,
    LeadQueryRequest, LeadQueryResponse, LeadsClient, UpdateLeadRequest,
};
pub use crate::types::DeleteResult;
