//! `port who <PORT>` — show detailed information about what is using a port.

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::{highlight, muted, separator};
use anyhow::Result;
use colored::Colorize;
use serde_json::json;

pub async fn run(port: u16, platform: &dyn Platform, opts: &GlobalOpts) -> Result<()> {
    match platform.get_port_info(port)? {
        None => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "port": port,
                        "available": true
                    }))?
                );
            } else {
                println!(
                    "{}",
                    crate::utils::colors::ok_line(&format!("Port {} is not in use", port))
                );
            }
        }
        Some(entry) => {
            if opts.json {
                println!("{}", serde_json::to_string_pretty(&entry)?);
                return Ok(());
            }

            // ── Header ──────────────────────────────────────────────────
            println!();
            println!("  {} {}", muted("Port:"), highlight(&port.to_string()));
            println!("  {}", separator());

            // ── Fields ───────────────────────────────────────────────────
            let field = |label: &str, value: &str| {
                println!("  {:<12}{}", muted(label), highlight(value));
            };

            field("PID", &entry.pid.to_string());
            field("Process", &entry.name);
            field("User", &entry.user);
            field("Protocol", &entry.protocol);
            field(
                "State",
                &match entry.state.as_str() {
                    "LISTEN" | "LISTENING" => format!("{}", entry.state.bright_green().bold()),
                    "TIME_WAIT" => format!("{}", entry.state.bright_yellow().bold()),
                    "ESTABLISHED" => format!("{}", entry.state.bright_blue().bold()),
                    _ => entry.state.clone(),
                },
            );
            field("Address", &entry.local_addr);

            if !entry.command.is_empty() {
                field("Command", &entry.command);
            }
            if let Some(ref ts) = entry.start_time {
                field("Started", ts);
            }

            println!();
        }
    }

    Ok(())
}
