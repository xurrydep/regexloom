use serde::{Deserialize, Serialize};

/// HTTP methods supported by the request builder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RequestMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

/// Configuration for an HTTP request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestConfig {
    pub method: RequestMethod,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    pub timeout_seconds: u64,
    pub follow_redirects: bool,
}

/// Result of an HTTP request analysis (since we're offline, we analyze the config).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestResult {
    pub method: RequestMethod,
    pub url: String,
    pub has_body: bool,
    pub header_count: usize,
    pub estimated_size: usize,
    pub missing_fields: Vec<String>,
}

/// Analyze a request configuration and produce a result.
/// Since we're offline, this doesn't actually send the request but validates and analyzes it.
pub fn send_request(config: &RequestConfig) -> RequestResult {
    let mut missing = Vec::new();
    if config.url.is_empty() {
        missing.push("URL".to_owned());
    }
    if config.method == RequestMethod::Post && config.body.is_none() {
        missing.push("Body".to_owned());
    }

    RequestResult {
        method: config.method,
        url: config.url.clone(),
        has_body: config.body.is_some(),
        header_count: config.headers.len(),
        estimated_size: config.body.as_ref().map(|b| b.len()).unwrap_or(0),
        missing_fields: missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_analysis() {
        let config = RequestConfig {
            method: RequestMethod::Post,
            url: "https://example.com/api".to_owned(),
            headers: vec![("Content-Type".to_owned(), "application/json".to_owned())],
            body: Some(r#"{"key":"value"}"#.to_owned()),
            timeout_seconds: 30,
            follow_redirects: true,
        };
        let result = send_request(&config);
        assert!(result.missing_fields.is_empty());
        assert_eq!(result.method, RequestMethod::Post);
        assert_eq!(result.url, "https://example.com/api");
        assert!(result.has_body);
        assert_eq!(result.header_count, 1);
    }

    #[test]
    fn test_request_missing_url() {
        let config = RequestConfig {
            method: RequestMethod::Get,
            url: "".to_owned(),
            headers: vec![],
            body: None,
            timeout_seconds: 30,
            follow_redirects: true,
        };
        let result = send_request(&config);
        assert!(!result.missing_fields.is_empty());
        assert!(result.missing_fields.contains(&"URL".to_owned()));
    }

    #[test]
    fn test_request_get_no_body() {
        let config = RequestConfig {
            method: RequestMethod::Get,
            url: "https://example.com".to_owned(),
            headers: vec![],
            body: None,
            timeout_seconds: 30,
            follow_redirects: false,
        };
        let result = send_request(&config);
        assert_eq!(result.method, RequestMethod::Get);
        assert!(!result.has_body);
        assert_eq!(result.header_count, 0);
    }
}
