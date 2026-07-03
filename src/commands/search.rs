//! `port search <PROCESS>` — find all ports used by a process name.

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::{highlight, muted};
use crate::utils::table::TableBuilder;
use anyhow::Result;
use colored::Colorize;

pub async fn run(query: &str, platform: &dyn Platform, opts: &GlobalOpts) -> Result<()> {
    let all = platform.list_listeners()?;

    let query_lower = query.to_lowercase();
    let matches: Vec<_> = all
        .iter()
        .filter(|e| e.name.to_lowercase().contains(&query_lower))
        .collect();

    if matches.is_empty() {
        if opts.json {
            println!("[]");
        } else {
            println!(
                "  {} No ports found for process matching \"{}\"",
                "✗".bright_red().bold(),
                highlight(query)
            );
        }
        return Ok(());
    }

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&matches)?);
        return Ok(());
    }

    println!();
    println!(
        "  {} Ports for {} ({})",
        "ℹ".bright_cyan(),
        highlight(query),
        muted(&format!("{} match(es)", matches.len()))
    );
    println!();

    let mut table = TableBuilder::new(vec![
        "PORT", "PROCESS", "PID", "USER", "PROTO", "STATE", "ADDRESS",
    ]);

    for e in &matches {
        table.add_row_with_state(
            e.port,
            &e.name,
            e.pid,
            &e.user,
            &e.protocol,
            &e.state,
            &e.local_addr,
        );
    }

    println!("{}", table.render());
    println!();

    Ok(())
}
