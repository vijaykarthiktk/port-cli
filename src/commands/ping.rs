//! `port ping <PORT>` — check whether an HTTP server is responding on a port.

use crate::cli::GlobalOpts;
use crate::utils::colors::muted;
use anyhow::Result;
use colored::Colorize;
use std::time::{Duration, Instant};

pub async fn run(port: u16, opts: &GlobalOpts) -> Result<()> {
    let url = format!("http://localhost:{}", port);

    if !opts.json {
        println!("  {} Pinging {}", "→".bright_cyan(), url.bright_white());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    let start = Instant::now();
    match client.get(&url).send().await {
        Ok(resp) => {
            let elapsed_ms = start.elapsed().as_millis();
            let status = resp.status();
            let code = status.as_u16();

            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "port": port,
                        "url": url,
                        "status": code,
                        "ok": status.is_success(),
                        "elapsed_ms": elapsed_ms
                    }))?
                );
            } else if status.is_success() {
                println!(
                    "  {} HTTP {}  {}",
                    "✓".bright_green().bold(),
                    code.to_string().bright_green().bold(),
                    muted(&format!("({}ms)", elapsed_ms))
                );
            } else if status.is_redirection() {
                println!(
                    "  {} HTTP {}  {}",
                    "⚠".bright_yellow().bold(),
                    code.to_string().bright_yellow().bold(),
                    muted(&format!("redirect ({}ms)", elapsed_ms))
                );
            } else {
                println!(
                    "  {} HTTP {}  {}",
                    "✗".bright_red().bold(),
                    code.to_string().bright_red().bold(),
                    muted(&format!("({}ms)", elapsed_ms))
                );
                if !opts.json {
                    std::process::exit(1);
                }
            }
        }

        Err(e) => {
            let elapsed_ms = start.elapsed().as_millis();

            let (kind, hint) = if e.is_connect() {
                (
                    "Connection refused",
                    format!("Nothing is listening on port {}", port),
                )
            } else if e.is_timeout() {
                (
                    "Timeout",
                    format!(
                        "The server on port {} did not respond within 5 seconds",
                        port
                    ),
                )
            } else if e.is_request() {
                (
                    "Request error",
                    "The server may not speak HTTP — try `nc` or a specific protocol client"
                        .to_string(),
                )
            } else {
                ("Unknown error", e.to_string())
            };

            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "port": port,
                        "url": url,
                        "error": kind,
                        "detail": hint,
                        "elapsed_ms": elapsed_ms
                    }))?
                );
            } else {
                println!(
                    "  {} {}  {}",
                    "✗".bright_red().bold(),
                    kind.bright_red().bold(),
                    muted(&format!("({}ms)", elapsed_ms))
                );
                println!("  {} {}", muted("→"), muted(&hint));
            }
            std::process::exit(1);
        }
    }

    Ok(())
}
