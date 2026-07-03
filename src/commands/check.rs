//! `port check <PORT>` — check if a port is available.
//!
//! Exit codes:
//! - `0` → port is free
//! - `1` → port is occupied

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::{err_line, ok_line};
use anyhow::Result;
use serde_json::json;

pub async fn run(port: u16, platform: &dyn Platform, opts: &GlobalOpts) -> Result<()> {
    match platform.get_port_info(port)? {
        None => {
            // Port is free → exit 0
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "port": port,
                        "available": true
                    }))?
                );
            } else {
                println!("{}", ok_line("Available"));
            }
            // exit 0 is the default
        }

        Some(entry) => {
            // Port is occupied → exit 1
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "port": port,
                        "available": false,
                        "process": entry.name,
                        "pid": entry.pid,
                        "user": entry.user,
                        "state": entry.state
                    }))?
                );
            } else {
                println!(
                    "{}",
                    err_line(&format!("Occupied by {} (PID {})", entry.name, entry.pid))
                );
            }
            std::process::exit(1);
        }
    }

    Ok(())
}
