//! `port list` — display all listening ports in a formatted table.

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::muted;
use crate::utils::table::TableBuilder;
use anyhow::Result;
use colored::Colorize;

/// Column to sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum SortBy {
    Port,
    Pid,
    Process,
    User,
}

pub async fn run(platform: &dyn Platform, sort: SortBy, opts: &GlobalOpts) -> Result<()> {
    let mut entries = platform.list_listeners()?;

    if entries.is_empty() {
        if opts.json {
            println!("[]");
        } else {
            println!(
                "{}",
                crate::utils::colors::ok_line("No listening ports found")
            );
        }
        return Ok(());
    }

    // Sort
    match sort {
        SortBy::Port => entries.sort_by_key(|e| e.port),
        SortBy::Pid => entries.sort_by_key(|e| e.pid),
        SortBy::Process => entries.sort_by(|a, b| a.name.cmp(&b.name)),
        SortBy::User => entries.sort_by(|a, b| a.user.cmp(&b.user)),
    }

    if opts.json {
        println!("{}", serde_json::to_string_pretty(&entries)?);
        return Ok(());
    }

    println!();
    let mut table = TableBuilder::new(vec![
        "PORT", "PROCESS", "PID", "USER", "PROTO", "STATE", "ADDRESS",
    ]);

    for e in &entries {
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
    println!(
        "\n  {} {} listening port(s) found\n",
        muted("→"),
        entries.len().to_string().bright_white().bold()
    );

    Ok(())
}
