//! `port` — entry point.
//!
//! Parses the CLI, applies global options, and dispatches to the appropriate
//! command handler.  All errors are caught here and printed with a consistent
//! style; the process exits with a meaningful POSIX exit code.

// Public API constants and functions in utility modules are intentionally
// retained for future commands even if not yet used everywhere.
#![allow(dead_code)]

mod cli;
mod commands;
mod error;
mod platform;
mod utils;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use platform::get_platform;
use utils::colors::set_color_enabled;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // ── Global option: color ──────────────────────────────────────────────
    if cli.no_color {
        set_color_enabled(false);
    }

    let opts = cli.global_opts();

    // ── Dispatch ──────────────────────────────────────────────────────────
    let result = dispatch(&cli.command, &opts).await;

    // ── Error handling ────────────────────────────────────────────────────
    if let Err(err) = result {
        // Check if it's one of our structured errors for a specific exit code
        let exit_code = err
            .downcast_ref::<error::PortError>()
            .map(|e| e.exit_code())
            .unwrap_or(1);

        if opts.json {
            eprintln!("{}", serde_json::json!({ "error": err.to_string() }));
        } else {
            eprintln!();
            eprintln!(
                "  {} {}",
                "error:".bright_red().bold(),
                err.to_string().bright_white()
            );

            // Print the full error chain for verbose mode
            if opts.verbose {
                let mut source = err.source();
                while let Some(cause) = source {
                    eprintln!("  {} {}", "caused by:".dimmed(), cause.to_string().dimmed());
                    source = cause.source();
                }
            }

            eprintln!();
        }

        std::process::exit(exit_code);
    }
}

/// Route the parsed command to its handler.
async fn dispatch(command: &Commands, opts: &cli::GlobalOpts) -> Result<()> {
    // Commands that need the platform
    let needs_platform = matches!(
        command,
        Commands::Who { .. }
            | Commands::Free { .. }
            | Commands::Check { .. }
            | Commands::List { .. }
            | Commands::Search { .. }
            | Commands::Doctor
    );

    if needs_platform {
        let platform = get_platform();
        dispatch_with_platform(command, platform.as_ref(), opts).await
    } else {
        dispatch_standalone(command, opts).await
    }
}

async fn dispatch_with_platform(
    command: &Commands,
    platform: &dyn platform::Platform,
    opts: &cli::GlobalOpts,
) -> Result<()> {
    match command {
        Commands::Who { port } => commands::who::run(*port, platform, opts).await,
        Commands::Free { port, yes, force } => {
            commands::free::run(*port, *force, *yes, platform, opts).await
        }
        Commands::Check { port } => commands::check::run(*port, platform, opts).await,
        Commands::List { sort } => commands::list::run(platform, *sort, opts).await,
        Commands::Search { process } => commands::search::run(process, platform, opts).await,
        Commands::Doctor => commands::doctor::run(platform, opts).await,
        _ => unreachable!("dispatch_with_platform called for a standalone command"),
    }
}

async fn dispatch_standalone(command: &Commands, opts: &cli::GlobalOpts) -> Result<()> {
    match command {
        Commands::Next { start } => commands::next::run(*start, opts).await,
        Commands::Scan { range } => commands::scan::run(range, opts).await,
        Commands::Open { port } => commands::open::run(*port, opts).await,
        Commands::Ping { port } => commands::ping::run(*port, opts).await,
        Commands::Services { filter } => commands::services::run(filter.as_deref(), opts).await,
        _ => unreachable!("dispatch_standalone called for a platform command"),
    }
}
