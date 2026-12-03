//! HTTP probe: send request, capture response details.

use serde::Serialize;
use std::time::Duration;

#[derive(Debug, Clone, Serialize)]
pub struct ProbeResult {
    pub url: String,
    pub status_code: u16,
    pub content_length: u64,
    pub content_type: String,
    pub title: Option<String>,
    pub redirect_location: Option<String>,
    pub server: Option<String>,
    pub rtt_ms: u128,
}

pub struct Prober {
    client: reqwest::Client,
}

impl Prober {
    pub fn new(
        timeout: u64,
        user_agent: Option<&str>,
        insecure: bool,
    ) -> anyhow::Result<Self> {
        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout))
            .danger_accept_invalid_certs(insecure);

        if let Some(ua) = user_agent {
            builder = builder.user_agent(ua);
        }

        let client = builder.build()?;

        Ok(Self {
            client,
        })
    }

    pub async fn probe(&self, url: &str) -> anyhow::Result<ProbeResult> {
        let start = std::time::Instant::now();

        let resp = self.client.get(url).send().await?;

        let status = resp.status().as_u16();
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        let content_length = resp
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);

        let server = resp
            .headers()
            .get("server")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let redirect_location = resp
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let body = resp.text().await.unwrap_or_default();
        let rtt = start.elapsed().as_millis();

        // Extract title from HTML
        let title = extract_title(&body);

        Ok(ProbeResult {
            url: url.to_string(),
            status_code: status,
            content_length,
            content_type,
            title,
            redirect_location,
            server,
            rtt_ms: rtt,
        })
    }
}

/// Extract <title> from HTML body.
fn extract_title(body: &str) -> Option<String> {
    let lower = body.to_lowercase();
    if let Some(start) = lower.find("<title>") {
        let rest = &body[start + 7..];
        if let Some(end) = rest.find("</title>") {
            let title = rest[..end].trim();
            if !title.is_empty() {
                return Some(title.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_title() {
        assert_eq!(extract_title("<html><head><title>Hello</title></head></html>"), Some("Hello".to_string()));
        assert_eq!(extract_title("<html><head><title>  </title></head></html>"), None);
        assert_eq!(extract_title("<html><head></head></html>"), None);
    }
}
