//! Output: format probe results.

use crate::prober::ProbeResult;
use serde::Serialize;

#[derive(Serialize)]
pub struct OutputResult {
    pub url: String,
    pub status_code: u16,
    pub content_length: u64,
    pub content_type: String,
    pub title: Option<String>,
    pub server: Option<String>,
    pub rtt_ms: u128,
}

pub fn format_plain(result: &ProbeResult) -> String {
    format!(
        "[{}] {} ({} bytes, {})",
        result.status_code,
        result.url,
        result.content_length,
        result.rtt_ms
    )
}

pub fn format_json(result: &ProbeResult) -> String {
    let out = OutputResult {
        url: result.url.clone(),
        status_code: result.status_code,
        content_length: result.content_length,
        content_type: result.content_type.clone(),
        title: result.title.clone(),
        server: result.server.clone(),
        rtt_ms: result.rtt_ms,
    };
    serde_json::to_string(&out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_result() -> ProbeResult {
        ProbeResult {
            url: "http://example.com".to_string(),
            status_code: 200,
            content_length: 1234,
            content_type: "text/html".to_string(),
            title: Some("Example".to_string()),
            redirect_location: None,
            server: Some("nginx".to_string()),
            rtt_ms: 42,
        }
    }

    #[test]
    fn test_format_plain() {
        let s = format_plain(&test_result());
        assert!(s.contains("[200]"));
        assert!(s.contains("http://example.com"));
        assert!(s.contains("1234"));
    }

    #[test]
    fn test_format_json() {
        let s = format_json(&test_result());
        assert!(s.contains("\"url\""));
        assert!(s.contains("http://example.com"));
        assert!(s.contains("200"));
    }
}
