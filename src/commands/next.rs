//! `port next [START]` — find the next available port.

use crate::cli::GlobalOpts;
use crate::utils::colors::ok_line;
use crate::utils::network::is_port_available;
use anyhow::Result;
use serde_json::json;

pub async fn run(start: u16, opts: &GlobalOpts) -> Result<()> {
    let mut port = start;

    loop {
        if port == 0 {
            anyhow::bail!("No available ports found in range {}–65535", start);
        }

        if is_port_available(port) {
            if opts.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "port": port }))?
                );
            } else {
                println!("{}", ok_line(&format!("{}", port)));
            }
            return Ok(());
        }

        port = port.wrapping_add(1);

        if port < start {
            // Wrapped around
            anyhow::bail!("No available ports found starting from {}", start);
        }
    }
}
