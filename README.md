# Autotouch Rust SDK

Official Rust SDK for [Autotouch AI](https://www.autotouch.ai).

Autotouch is the outbound harness for B2B sales teams: find accounts and prospects showing intent, run account research, enrich verified work emails and mobile numbers, and coordinate multichannel outreach across email, phone calls, and LinkedIn with rep approval on every message.

- **Lightweight synchronous client** — built on `ureq` with pure-Rust TLS and minimal dependencies.
- **Strongly typed** — ergonomic request builders, forward-compatible response structs, and structured error handling.
- **Full CRUD + query coverage** — authentication checks, leads, lead contact channels, email upserts, and companies.

## Installation

Add `autotouch` to your `Cargo.toml`:

```toml
[dependencies]
autotouch = "0.1"
```

Or install it with `cargo add`:

```bash
cargo add autotouch
```

## Authentication

Generate a scoped Developer API Key in the [Autotouch web app](https://app.autotouch.ai) (**Settings -> Developer API Keys**). See the [REST API Quickstart](https://www.autotouch.ai/docs/api/quickstart) for required scopes such as `leads:read`, `leads:write`, `companies:read`, and `companies:write`.

Set `AUTOTOUCH_API_KEY` in your environment, or pass the key directly to `AutotouchClient`:

```bash
export AUTOTOUCH_API_KEY="your-api-key"
```

```rust
use autotouch::AutotouchClient;

fn main() -> autotouch::Result<()> {
    let client = AutotouchClient::from_env()?;
    let auth = client.auth().check()?;
    println!("Authenticated as {:?} with scopes {:?}", auth.email, auth.granted_scopes);
    Ok(())
}
```

You can also configure the API key, base URL, timeout, and custom user agent via the builder:

```rust
use std::time::Duration;
use autotouch::AutotouchClient;

fn main() -> autotouch::Result<()> {
    let client = AutotouchClient::builder()
        .api_key("your-api-key")
        .base_url("https://app.autotouch.ai/api")
        .timeout(Duration::from_secs(30))
        .build()?;

    let auth = client.auth().check()?;
    println!("Organization: {:?}", auth.organization_id);
    Ok(())
}
```

## Quickstart

### Leads

```rust
use autotouch::{
    AutotouchClient, ContactChannelsRequest, CreateLeadRequest, LeadQueryRequest,
    UpdateLeadRequest,
};

fn main() -> autotouch::Result<()> {
    let client = AutotouchClient::from_env()?;

    // Create a lead
    let lead = client.leads().create(
        &CreateLeadRequest::new()
            .email("alex@acme.com")
            .first_name("Alex")
            .last_name("Rivera")
            .title("VP of Sales")
            .company_name("Acme Corp")
            .company_domain("acme.com")
            .lead_status("qualified"),
    )?;
    let lead_id = lead.id.as_deref().expect("created lead has an id");

    // Fetch a lead by ID
    let fetched = client.leads().get(lead_id)?;
    println!("Fetched lead: {:?}", fetched.primary_email());

    // Update scalar profile fields on a lead
    let updated = client.leads().update(
        lead_id,
        &UpdateLeadRequest::new().title("SVP of Sales"),
    )?;
    println!("Updated title: {:?}", updated.title);

    // Add contact channels (emails / phones) via the contact-channels endpoint
    client.leads().add_contact_channels(
        lead_id,
        &ContactChannelsRequest::new()
            .with_email("alex.rivera@acme.com")
            .with_phone("+1-555-0100"),
    )?;

    // Query leads (emails are returned in email_addresses[].address)
    let page = client.leads().query(&LeadQueryRequest::new().search("acme.com").limit(25))?;
    for item in &page.leads {
        println!("{:?} {:?}", item.id, item.primary_email());
    }

    // Upsert a lead by exact email match
    let _upserted = client.leads().upsert_by_email(
        "alex@acme.com",
        &CreateLeadRequest::new().title("CRO").company_name("Acme Corp"),
    )?;

    // Delete one or more leads
    client.leads().delete([lead_id])?;
    Ok(())
}
```

### Companies

```rust
use autotouch::{
    AutotouchClient, CompanyQueryRequest, CreateCompanyRequest, UpdateCompanyRequest,
};

fn main() -> autotouch::Result<()> {
    let client = AutotouchClient::from_env()?;

    // Create a company (employee_count is serialized as a string)
    let company = client.companies().create(
        &CreateCompanyRequest::new()
            .name("Acme Corp")
            .domain("acme.com")
            .industry("Software")
            .employee_count(120)
            .city("New York")
            .country("United States"),
    )?;
    let company_id = company.id.as_deref().expect("created company has an id");

    // Fetch a company by ID
    let fetched = client.companies().get(company_id)?;
    println!("Fetched company: {:?}", fetched.name);

    // Update a company (PATCH does not modify domain)
    let updated = client.companies().update(
        company_id,
        &UpdateCompanyRequest::new().industry("B2B SaaS"),
    )?;
    println!("Updated industry: {:?}", updated.industry);

    // Query companies
    let page = client.companies().query(
        &CompanyQueryRequest::new()
            .search("acme.com")
            .qualified_only(false)
            .limit(25),
    )?;
    for item in &page.companies {
        println!("{:?} {:?}", item.id, item.name);
    }

    // Delete one or more companies
    client.companies().delete([company_id])?;
    Ok(())
}
```

### Error Handling

```rust
use autotouch::{AutotouchClient, Error};

fn main() {
    let client = match AutotouchClient::from_env() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("Configuration error: {err}");
            return;
        }
    };

    match client.auth().check() {
        Ok(auth) => println!("OK: {:?}", auth.email),
        Err(Error::Auth { status, message, .. }) => {
            eprintln!("Authentication failed ({status}): {message}");
        }
        Err(Error::Api { status, message, .. }) => {
            eprintln!("API error ({status}): {message}");
        }
        Err(err) => {
            eprintln!("Client error: {err}");
        }
    }
}
```

## API Reference

| Method | HTTP Endpoint | Description |
| --- | --- | --- |
| `client.auth().check()` | `GET /auth/check` | Verify credentials and inspect granted scopes |
| `client.leads().create(&req)` | `POST /leads/` | Create a lead |
| `client.leads().get(id)` | `GET /leads/{id}` | Retrieve a lead by ID |
| `client.leads().update(id, &req)` | `PUT /leads/{id}` | Update scalar profile fields on a lead |
| `client.leads().add_contact_channels(id, &req)` | `POST /leads/{id}/contact-channels` | Merge email and phone contact channels onto a lead |
| `client.leads().query(&req)` | `POST /leads/query` | Search, filter, and paginate leads |
| `client.leads().upsert_by_email(email, &req)` | `POST /leads/query` + `PUT`/`POST` | Update matching lead by email or create a new lead |
| `client.leads().delete(ids)` | `POST /leads/delete` | Delete one or more leads by ID |
| `client.companies().create(&req)` | `POST /companies/` | Create a company |
| `client.companies().get(id)` | `GET /companies/{id}` | Retrieve a company by ID |
| `client.companies().update(id, &req)` | `PATCH /companies/{id}` | Update mutable company fields (excludes `domain`) |
| `client.companies().query(&req)` | `POST /companies/query` | Search, filter, and paginate companies |
| `client.companies().delete(ids)` | `POST /companies/delete` | Delete one or more companies by ID |

## Related Resources

- [Autotouch AI](https://www.autotouch.ai)
- [Autotouch App](https://app.autotouch.ai)
- [REST API Quickstart](https://www.autotouch.ai/docs/api/quickstart)
- [Autotouch CLI (`pipx install autotouch-cli`)](https://www.autotouch.ai/docs/api/cli)
- [Connect ChatGPT, Claude & MCP Clients](https://www.autotouch.ai/docs/api/connect-chatgpt-claude)
- [Integrations](https://www.autotouch.ai/integrations)

## License

MIT — see [LICENSE](LICENSE).
