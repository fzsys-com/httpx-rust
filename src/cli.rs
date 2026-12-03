use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "httpx-rust",
    version,
    about = "Fast HTTP toolkit for probing web endpoints — inspired by httpx",
)]
pub struct CliArgs {
    /// Target URLs or domains
    #[arg(short, long)]
    pub url: Vec<String>,

    /// Input file (one URL/domain per line)
    #[arg(short = 'l', long)]
    pub input: Option<String>,

    /// Concurrency
    #[arg(short, long, default_value_t = 25)]
    pub concurrency: usize,

    /// Request timeout (seconds)
    #[arg(short, long, default_value_t = 10)]
    pub timeout: u64,

    /// HTTP method
    #[arg(short, long, default_value = "GET")]
    pub method: String,

    /// User-Agent string
    #[arg(short, long)]
    pub user_agent: Option<String>,

    /// Follow redirects
    #[arg(long, default_value_t = true)]
    pub follow_redirects: bool,

    /// Accept only specific status codes (e.g. "200,301,404")
    #[arg(long, value_delimiter = ',')]
    pub status_code: Option<Vec<String>>,

    /// Accept only specific content length
    #[arg(long, value_delimiter = ',')]
    pub content_length: Option<Vec<String>>,

    /// Accept only specific content type
    #[arg(long, value_delimiter = ',')]
    pub content_type: Option<Vec<String>>,

    /// Accept only specific titles
    #[arg(long, value_delimiter = ',')]
    pub title: Option<Vec<String>>,

    /// Exclude specific status codes
    #[arg(long, value_delimiter = ',')]
    pub exclude_status_code: Option<Vec<String>>,

    /// JSON output
    #[arg(long)]
    pub json: bool,

    /// Output file
    #[arg(short, long)]
    pub output: Option<String>,

    /// Verbose
    #[arg(short, long)]
    pub verbose: bool,

    /// No color output
    #[arg(long)]
    pub no_color: bool,

    /// TLS insecure (accept invalid certs)
    #[arg(long)]
    pub insecure: bool,

    /// HTTP/2
    #[arg(long)]
    pub http2: bool,
}

impl CliArgs {
    pub fn resolve_targets(&self) -> anyhow::Result<Vec<String>> {
        let mut targets = Vec::new();
        for u in &self.url {
            targets.push(u.trim().to_string());
        }
        if let Some(file) = &self.input {
            let content = std::fs::read_to_string(file)
                .map_err(|e| anyhow::anyhow!("Failed to read input file {}: {}", file, e))?;
            for line in content.lines() {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') {
                    targets.push(line.to_string());
                }
            }
        }
        if targets.is_empty() {
            anyhow::bail!("No targets specified. Use -u <url> or -l <file>.");
        }
        Ok(targets)
    }

    pub fn normalize_url(&self, target: &str) -> String {
        if target.starts_with("http://") || target.starts_with("https://") {
            target.to_string()
        } else {
            format!("http://{}", target)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_url() {
        let args = CliArgs {
            url: vec![],
            input: None,
            concurrency: 25,
            timeout: 10,
            method: "GET".to_string(),
            user_agent: None,
            follow_redirects: true,
            status_code: None,
            content_length: None,
            content_type: None,
            title: None,
            exclude_status_code: None,
            json: false,
            output: None,
            verbose: false,
            no_color: false,
            insecure: false,
            http2: false,
        };
        assert_eq!(args.normalize_url("example.com"), "http://example.com");
        assert_eq!(args.normalize_url("https://example.com"), "https://example.com");
        assert_eq!(args.normalize_url("http://example.com/path"), "http://example.com/path");
    }
}
