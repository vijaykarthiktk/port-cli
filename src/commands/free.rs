//! `port free <PORT>` — free a port by killing the process using it.

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::{err_line, highlight, muted, ok_line, warn_line};
use anyhow::Result;
use colored::Colorize;
use dialoguer::Confirm;
use serde_json::json;

pub async fn run(
    port: u16,
    force: bool,
    yes: bool,
    platform: &dyn Platform,
    opts: &GlobalOpts,
) -> Result<()> {
    match platform.get_port_info(port)? {
        // Port is already free
        None => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "port": port,
                        "was_free": true
                    }))?
                );
            } else {
                println!("{}", ok_line(&format!("Port {} is already free", port)));
            }
        }

        // Port is in use
        Some(entry) => {
            if !opts.json {
                println!();
                println!(
                    "  {} Port {} is occupied",
                    "⚠".bright_yellow().bold(),
                    highlight(&port.to_string())
                );
                println!();
                println!("  {:<10}{}", muted("Process:"), highlight(&entry.name));
                println!(
                    "  {:<10}{}",
                    muted("PID:"),
                    highlight(&entry.pid.to_string())
                );
                println!("  {:<10}{}", muted("User:"), muted(&entry.user));
                println!();
            }

            // Confirmation
            let confirmed = if force || yes {
                true
            } else {
                let prompt = format!(
                    "Kill {} (PID {})?",
                    entry.name.bright_white().bold(),
                    entry.pid.to_string().bright_yellow()
                );

                match Confirm::new().with_prompt(prompt).default(false).interact() {
                    Ok(v) => v,
                    Err(_) => {
                        // Non-interactive stdin (e.g., piped); require --yes
                        eprintln!(
                            "{}",
                            err_line(
                                "Non-interactive mode: use --yes or --force to skip confirmation"
                            )
                        );
                        std::process::exit(1);
                    }
                }
            };

            if !confirmed {
                println!("{}", warn_line("Aborted — port not freed"));
                return Ok(());
            }

            // Kill
            platform.kill_process(entry.pid, force)?;

            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "port": port,
                        "killed_pid": entry.pid,
                        "killed_process": entry.name,
                        "success": true
                    }))?
                );
            } else {
                println!(
                    "{}",
                    ok_line(&format!(
                        "Killed {} (PID {}) — port {} is now free",
                        entry.name, entry.pid, port
                    ))
                );
            }
        }
    }

    Ok(())
}
