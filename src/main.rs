use clap::Parser;
use httpx_rust::cli::CliArgs;
use httpx_rust::prober::Prober;
use httpx_rust::output::{format_plain, format_json};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();

    if args.url.is_empty() && args.input.is_none() {
        println!("httpx-rust: fast HTTP toolkit for probing web endpoints");
        println!("Usage: httpx-rust -u <url> [options]");
        println!("Run with --help for full options.");
        return Ok(());
    }

    let targets = args.resolve_targets()?;

    let prober = Prober::new(
        args.timeout,
        args.user_agent.as_deref(),
        args.insecure,
    )?;

    let mut open = 0usize;
    let closed = 0usize;
    let mut errors = 0usize;

    for target in &targets {
        let url = args.normalize_url(target);

        match prober.probe(&url).await {
            Ok(result) => {
                // Apply filters
                let mut show = true;

                if let Some(ref codes) = args.status_code {
                    if !codes.iter().any(|c| c == &result.status_code.to_string()) {
                        show = false;
                    }
                }

                if let Some(ref exclude_codes) = args.exclude_status_code {
                    if exclude_codes.iter().any(|c| c == &result.status_code.to_string()) {
                        show = false;
                    }
                }

                if let Some(ref titles) = args.title {
                    match &result.title {
                        Some(t) if !titles.iter().any(|x| x == t) => {
                            show = false;
                        }
                        _ => {
                            show = false;
                        }
                    }
                }

                if show {
                    open += 1;
                    if args.json {
                        println!("{}", format_json(&result));
                    } else {
                        println!("{}", format_plain(&result));
                    }
                }
            }
            Err(e) => {
                errors += 1;
                if args.verbose {
                    eprintln!("[!] {}: {}", url, e);
                }
            }
        }
    }

    if args.verbose {
        eprintln!("Summary: {} open, {} closed, {} errors", open, closed, errors);
    }

    Ok(())
}
