//! `port open <PORT>` — open http://localhost:<PORT> in the system browser.

use crate::cli::GlobalOpts;
use crate::utils::browser::open_url;
use crate::utils::colors::{err_line, info, ok_line};
use anyhow::Result;
use colored::Colorize;

pub async fn run(port: u16, opts: &GlobalOpts) -> Result<()> {
    let url = format!("http://localhost:{}", port);

    if !opts.json {
        println!(
            "  {} Opening {}",
            "→".bright_cyan(),
            url.bright_white().underline()
        );
    }

    match open_url(&url) {
        Ok(_) => {
            if opts.json {
                println!("{}", serde_json::json!({ "opened": true, "url": url }));
            } else {
                println!("{}", ok_line(&format!("Browser opened for {}", url)));
            }
        }
        Err(e) => {
            if opts.json {
                println!(
                    "{}",
                    serde_json::json!({ "opened": false, "url": url, "error": e.to_string() })
                );
            } else {
                eprintln!("{}", err_line(&format!("Failed to open browser: {}", e)));
                eprintln!(
                    "  {} Try manually: {}",
                    info("ℹ"),
                    url.bright_white().underline()
                );
            }
            std::process::exit(1);
        }
    }

    Ok(())
}
