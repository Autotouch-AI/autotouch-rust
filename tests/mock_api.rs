use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use autotouch::{
    AutotouchClient, CompanyQueryRequest, ContactChannelsRequest, CreateCompanyRequest,
    CreateLeadRequest, Error, LeadQueryRequest, UpdateCompanyRequest, UpdateLeadRequest,
};
use serde_json::{json, Value};

struct MockResponse {
    status: u16,
    reason: &'static str,
    body: String,
}

impl MockResponse {
    fn ok(body: Value) -> Self {
        Self {
            status: 200,
            reason: "OK",
            body: body.to_string(),
        }
    }

    fn status(status: u16, reason: &'static str, body: Value) -> Self {
        Self {
            status,
            reason,
            body: body.to_string(),
        }
    }
}

struct CapturedRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: String,
}

impl CapturedRequest {
    fn json_body(&self) -> Value {
        serde_json::from_str(&self.body).expect("request body should be valid JSON")
    }
}

fn read_http_request(stream: &mut impl Read) -> CapturedRequest {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    let header_end = loop {
        let n = stream.read(&mut chunk).expect("read request chunk");
        assert!(n > 0, "unexpected EOF while reading HTTP headers");
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
    };

    let header_str = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = header_str.split("\r\n");
    let request_line = lines.next().expect("HTTP request line");
    let mut parts = request_line.split_whitespace();
    let method = parts.next().expect("HTTP method").to_string();
    let path = parts.next().expect("HTTP path").to_string();

    let mut headers = HashMap::new();
    for line in lines {
        if let Some((key, value)) = line.split_once(':') {
            headers.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
        }
    }

    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let mut body_bytes = buf[(header_end + 4)..].to_vec();
    while body_bytes.len() < content_length {
        let n = stream.read(&mut chunk).expect("read request body");
        assert!(n > 0, "unexpected EOF while reading HTTP body");
        body_bytes.extend_from_slice(&chunk[..n]);
    }
    body_bytes.truncate(content_length);

    CapturedRequest {
        method,
        path,
        headers,
        body: String::from_utf8_lossy(&body_bytes).into_owned(),
    }
}

fn spawn_mock_server(
    responses: Vec<MockResponse>,
) -> (String, thread::JoinHandle<Vec<CapturedRequest>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let addr = listener.local_addr().expect("get local addr");
    let base_url = format!("http://{addr}/api");

    let handle = thread::spawn(move || {
        let mut captured = Vec::with_capacity(responses.len());
        for response in responses {
            let (mut stream, _) = listener.accept().expect("accept connection");
            let req = read_http_request(&mut stream);
            captured.push(req);

            let raw = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.status,
                response.reason,
                response.body.len(),
                response.body
            );
            stream.write_all(raw.as_bytes()).expect("write response");
            stream.flush().expect("flush response");
        }
        captured
    });

    (base_url, handle)
}

fn test_client(base_url: &str) -> AutotouchClient {
    AutotouchClient::builder()
        .api_key("at_test_secret_key")
        .base_url(base_url)
        .timeout(Duration::from_secs(5))
        .build()
        .expect("build test client")
}

#[test]
fn auth_check_sends_bearer_and_parses_scopes() {
    let (base_url, handle) = spawn_mock_server(vec![MockResponse::ok(json!({
        "ok": true,
        "auth_type": "api_key",
        "user_id": "usr_1",
        "email": "rep@acme.com",
        "organization_id": "org_1",
        "granted_scopes": ["leads:read", "leads:write", "companies:read", "companies:write"]
    }))]);

    let client = test_client(&base_url);
    let auth = client.auth().check().expect("auth check succeeds");

    assert_eq!(auth.ok, Some(true));
    assert_eq!(auth.email.as_deref(), Some("rep@acme.com"));
    assert_eq!(auth.organization_id.as_deref(), Some("org_1"));
    assert_eq!(auth.granted_scopes.len(), 4);

    let requests = handle.join().expect("server thread");
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].path, "/api/auth/check");
    assert_eq!(
        requests[0].headers.get("authorization").map(String::as_str),
        Some("Bearer at_test_secret_key")
    );
    assert_eq!(
        requests[0].headers.get("accept").map(String::as_str),
        Some("application/json")
    );
    assert!(requests[0]
        .headers
        .get("user-agent")
        .is_some_and(|ua| ua.starts_with("autotouch-rust/")));
}

#[test]
fn leads_crud_and_contact_channels() {
    let (base_url, handle) = spawn_mock_server(vec![
        MockResponse::ok(json!({
            "id": "lead_123",
            "email": "alex@acme.com",
            "first_name": "Alex",
            "title": "VP of Sales"
        })),
        MockResponse::ok(json!({
            "id": "lead/123",
            "email_addresses": [{"address": "alex@acme.com", "primary": true}],
            "first_name": "Alex"
        })),
        MockResponse::ok(json!({
            "id": "lead_123",
            "title": "SVP of Sales"
        })),
        MockResponse::ok(json!({
            "success": true,
            "lead": {"id": "lead_123"}
        })),
        MockResponse::ok(json!({
            "success": true,
            "status": "queued",
            "matched_count": 2
        })),
    ]);

    let client = test_client(&base_url);

    let created = client
        .leads()
        .create(
            &CreateLeadRequest::new()
                .email("alex@acme.com")
                .first_name("Alex")
                .last_name("Rivera")
                .title("VP of Sales")
                .company_name("Acme Corp")
                .company_domain("acme.com"),
        )
        .expect("create lead");
    assert_eq!(created.id.as_deref(), Some("lead_123"));

    let fetched = client.leads().get("lead/123").expect("get lead");
    assert_eq!(fetched.primary_email(), Some("alex@acme.com"));
    assert!(fetched.matches_email("ALEX@ACME.COM"));

    let updated = client
        .leads()
        .update("lead_123", &UpdateLeadRequest::new().title("SVP of Sales"))
        .expect("update lead");
    assert_eq!(updated.title.as_deref(), Some("SVP of Sales"));

    let channels = client
        .leads()
        .add_contact_channels(
            "lead_123",
            &ContactChannelsRequest::new()
                .with_email("alex.alt@acme.com")
                .with_phone("+15550100"),
        )
        .expect("add contact channels");
    assert_eq!(channels.get("success").and_then(Value::as_bool), Some(true));

    let deleted = client
        .leads()
        .delete(["lead_123", "lead_456"])
        .expect("delete leads");
    assert_eq!(deleted.success, Some(true));
    assert_eq!(deleted.matched_count, Some(2));

    let requests = handle.join().expect("server thread");
    assert_eq!(requests.len(), 5);

    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/api/leads/");
    assert_eq!(requests[0].json_body()["email"], "alex@acme.com");

    assert_eq!(requests[1].method, "GET");
    assert_eq!(requests[1].path, "/api/leads/lead%2F123");

    assert_eq!(requests[2].method, "PUT");
    assert_eq!(requests[2].path, "/api/leads/lead_123");
    assert_eq!(requests[2].json_body(), json!({"title": "SVP of Sales"}));

    assert_eq!(requests[3].method, "POST");
    assert_eq!(requests[3].path, "/api/leads/lead_123/contact-channels");
    assert_eq!(
        requests[3].json_body(),
        json!({"emails": ["alex.alt@acme.com"], "phones": ["+15550100"]})
    );

    assert_eq!(requests[4].method, "POST");
    assert_eq!(requests[4].path, "/api/leads/delete");
    assert_eq!(
        requests[4].json_body(),
        json!({"selection": {"mode": "ids", "ids": ["lead_123", "lead_456"]}})
    );
}

#[test]
fn leads_query_and_upsert_by_email_matches_email_addresses() {
    let (base_url, handle) = spawn_mock_server(vec![
        MockResponse::ok(json!({
            "leads": [
                {
                    "id": "lead_existing",
                    "email_addresses": [{"address": "alex@acme.com"}],
                    "title": "VP of Sales"
                }
            ],
            "has_more": false
        })),
        MockResponse::ok(json!({
            "id": "lead_existing",
            "title": "CRO"
        })),
        MockResponse::ok(json!({
            "leads": [],
            "has_more": false
        })),
        MockResponse::ok(json!({
            "id": "lead_created",
            "email": "new@acme.com",
            "first_name": "Sam"
        })),
    ]);

    let client = test_client(&base_url);

    let updated = client
        .leads()
        .upsert_by_email("Alex@Acme.com", &CreateLeadRequest::new().title("CRO"))
        .expect("upsert existing");
    assert_eq!(updated.id.as_deref(), Some("lead_existing"));
    assert_eq!(updated.title.as_deref(), Some("CRO"));

    let created = client
        .leads()
        .upsert_by_email("new@acme.com", &CreateLeadRequest::new().first_name("Sam"))
        .expect("upsert new");
    assert_eq!(created.id.as_deref(), Some("lead_created"));

    let requests = handle.join().expect("server thread");
    assert_eq!(requests.len(), 4);
    assert_eq!(requests[0].path, "/api/leads/query");
    assert_eq!(requests[0].json_body()["pagination"]["limit"], 25);
    assert_eq!(requests[1].method, "PUT");
    assert_eq!(requests[1].path, "/api/leads/lead_existing");
    assert_eq!(requests[2].path, "/api/leads/query");
    assert_eq!(requests[3].method, "POST");
    assert_eq!(requests[3].path, "/api/leads/");
    assert_eq!(requests[3].json_body()["email"], "new@acme.com");
}

#[test]
fn companies_crud_and_query() {
    let (base_url, handle) = spawn_mock_server(vec![
        MockResponse::ok(json!({
            "id": "comp_1",
            "name": "Acme Corp",
            "domain": "acme.com",
            "employee_count": "120"
        })),
        MockResponse::ok(json!({
            "id": "comp_1",
            "name": "Acme Corp",
            "domain": "acme.com"
        })),
        MockResponse::ok(json!({
            "id": "comp_1",
            "industry": "B2B SaaS"
        })),
        MockResponse::ok(json!({
            "companies": [{"id": "comp_1", "name": "Acme Corp"}],
            "has_more": false,
            "total_count": 1
        })),
        MockResponse::ok(json!({
            "success": true,
            "status": "queued",
            "matched_count": 1
        })),
    ]);

    let client = test_client(&base_url);

    let created = client
        .companies()
        .create(
            &CreateCompanyRequest::new()
                .name("Acme Corp")
                .domain("acme.com")
                .industry("Software")
                .employee_count(120)
                .city("New York")
                .country("United States"),
        )
        .expect("create company");
    assert_eq!(created.id.as_deref(), Some("comp_1"));

    let fetched = client.companies().get("comp_1").expect("get company");
    assert_eq!(fetched.domain.as_deref(), Some("acme.com"));

    let updated = client
        .companies()
        .update("comp_1", &UpdateCompanyRequest::new().industry("B2B SaaS"))
        .expect("update company");
    assert_eq!(updated.industry.as_deref(), Some("B2B SaaS"));

    let page = client
        .companies()
        .query(
            &CompanyQueryRequest::new()
                .search("acme.com")
                .qualified_only(false)
                .limit(10),
        )
        .expect("query companies");
    assert_eq!(page.companies.len(), 1);
    assert_eq!(page.total_count, Some(1));

    let deleted = client
        .companies()
        .delete(["comp_1"])
        .expect("delete company");
    assert_eq!(deleted.success, Some(true));

    let requests = handle.join().expect("server thread");
    assert_eq!(requests.len(), 5);

    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, "/api/companies/");
    assert_eq!(requests[0].json_body()["employee_count"], json!("120"));

    assert_eq!(requests[1].method, "GET");
    assert_eq!(requests[1].path, "/api/companies/comp_1");

    assert_eq!(requests[2].method, "PATCH");
    assert_eq!(requests[2].path, "/api/companies/comp_1");
    assert!(requests[2].json_body().get("domain").is_none());
    assert_eq!(requests[2].json_body()["industry"], "B2B SaaS");

    assert_eq!(requests[3].method, "POST");
    assert_eq!(requests[3].path, "/api/companies/query");
    assert_eq!(requests[3].json_body()["qualified_only"], json!(false));
    assert_eq!(requests[3].json_body()["limit"], json!(10));

    assert_eq!(requests[4].method, "POST");
    assert_eq!(requests[4].path, "/api/companies/delete");
    assert_eq!(
        requests[4].json_body(),
        json!({"selection": {"mode": "ids", "ids": ["comp_1"]}})
    );
}

#[test]
fn error_handling_auth_api_and_validation() {
    let (base_url, handle) = spawn_mock_server(vec![
        MockResponse::status(401, "Unauthorized", json!({"detail": "Invalid API key"})),
        MockResponse::status(
            422,
            "Unprocessable Entity",
            json!({
                "detail": [{"loc": ["body", "employee_count"], "msg": "Input should be a valid string"}]
            }),
        ),
    ]);

    let client = test_client(&base_url);
    assert!(!format!("{client:?}").contains("at_test_secret_key"));

    let auth_err = client.auth().check().expect_err("401 returns Auth error");
    assert!(auth_err.is_auth());
    assert_eq!(auth_err.status(), Some(401));
    assert!(auth_err.to_string().contains("Invalid API key"));

    let api_err = client
        .companies()
        .create(&CreateCompanyRequest::new().name("Acme"))
        .expect_err("422 returns Api error");
    assert!(!api_err.is_auth());
    assert_eq!(api_err.status(), Some(422));
    assert!(api_err
        .to_string()
        .contains("body.employee_count: Input should be a valid string"));

    let _ = handle.join().expect("server thread");

    assert!(matches!(AutotouchClient::new("   "), Err(Error::Config(_))));
    assert!(matches!(client.leads().get(" "), Err(Error::Validation(_))));
    assert!(matches!(
        client.leads().query(&LeadQueryRequest::new().limit(0)),
        Err(Error::Validation(_))
    ));
    assert!(matches!(
        client
            .leads()
            .add_contact_channels("lead_1", &ContactChannelsRequest::new()),
        Err(Error::Validation(_))
    ));
    assert!(matches!(
        client.companies().delete::<[&str; 0], &str>([]),
        Err(Error::Validation(_))
    ));
}
