# httpx-rust

Fast HTTP toolkit for probing web endpoints written in Rust — inspired by [httpx](https://github.com/projectdiscovery/httpx).

## Features

- **Fast**: Tokio async with configurable concurrency
- **Rich Output**: Status code, content length, content type, title, server, RTT
- **Filters**: Filter by status code, content length, content type, title
- **JSON Output**: Structured output for pipeline integration
- **TLS Options**: Insecure mode for self-signed certs
- **User-Agent**: Custom User-Agent string
- **Input File**: Batch probe from file

## Installation

```bash
cargo install httpx-rust
```

## Usage

```bash
# Basic probe
httpx-rust -u example.com

# Multiple targets
httpx-rust -u example.com test.com

# From file
httpx-rust -l targets.txt

# JSON output
httpx-rust -u example.com --json

# Filter by status code
httpx-rust -u example.com --status-code 200,301

# Exclude 404s
httpx-rust -u example.com --exclude-status-code 404

# Custom User-Agent
httpx-rust -u example.com -u "MyBot/1.0"

# Verbose
httpx-rust -u example.com -v
```

## CLI Reference

| Flag | Description | Default |
|------|-------------|---------|
| `-u, --url` | Target URL(s) | required |
| `-l, --input` | Input file | - |
| `-c, --concurrency` | Concurrency | 25 |
| `-t, --timeout` | Timeout (seconds) | 10 |
| `-m, --method` | HTTP method | GET |
| `-u, --user-agent` | User-Agent | - |
| `--follow-redirects` | Follow redirects | true |
| `--status-code` | Accept status codes | - |
| `--content-length` | Accept content lengths | - |
| `--content-type` | Accept content types | - |
| `--title` | Accept titles | - |
| `--exclude-status-code` | Exclude status codes | - |
| `--json` | JSON output | false |
| `-o, --output` | Output file | stdout |
| `-v, --verbose` | Verbose | false |
| `--insecure` | Accept invalid certs | false |
| `--http2` | Use HTTP/2 | false |

## Output

### Plain
```
[200] http://example.com (1234 bytes, 42ms)
[301] http://example.com/old (0 bytes, 15ms)
```

### JSON
```json
{"url":"http://example.com","status_code":200,"content_length":1234,"content_type":"text/html","title":"Example","server":"nginx","rtt_ms":42}
```

## Architecture

```
httpx-rust/
├── src/
│   ├── main.rs        # CLI entry point
│   ├── lib.rs         # Library exports
│   ├── cli.rs         # CLI arguments (clap)
│   ├── prober.rs      # HTTP probe engine
│   └── output.rs      # Output formatting
├── .github/workflows/ # CI
├── Cargo.toml
└── README.md
```

## Testing

```bash
cargo test
```

## License

MIT
