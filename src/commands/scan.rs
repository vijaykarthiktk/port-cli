//! `port scan <START>-<END>` — scan a range of ports concurrently.

use crate::cli::GlobalOpts;
use crate::utils::colors::{error, muted, success};
use crate::utils::network::{is_port_open, parse_range};
use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Maximum number of concurrent TCP probes.
const MAX_CONCURRENT: usize = 100;

/// Probe timeout in milliseconds.
const PROBE_TIMEOUT_MS: u64 = 300;

pub async fn run(range: &str, opts: &GlobalOpts) -> Result<()> {
    let (start, end) = parse_range(range)?;
    let total = (end - start + 1) as u64;

    // Progress bar (only in human mode)
    let pb = if !opts.json {
        let bar = ProgressBar::new(total);
        bar.set_style(
            ProgressStyle::with_template(
                "  {spinner:.cyan} [{bar:40.cyan/blue}] {pos}/{len} ports scanned",
            )
            .unwrap()
            .progress_chars("█▓░"),
        );
        bar.enable_steady_tick(Duration::from_millis(80));
        Some(Arc::new(bar))
    } else {
        None
    };

    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT));
    let mut set = JoinSet::new();

    for port in start..=end {
        let sem = semaphore.clone();
        let pb_clone = pb.clone();
        set.spawn(async move {
            let _permit = sem.acquire().await.unwrap();
            let open = is_port_open(port, PROBE_TIMEOUT_MS).await;
            if let Some(ref bar) = pb_clone {
                bar.inc(1);
            }
            (port, open)
        });
    }

    // Collect results
    let mut results: Vec<(u16, bool)> = Vec::with_capacity(total as usize);
    while let Some(res) = set.join_next().await {
        if let Ok(pair) = res {
            results.push(pair);
        }
    }

    if let Some(ref bar) = pb {
        bar.finish_and_clear();
    }

    // Sort ascending
    results.sort_by_key(|(p, _)| *p);

    if opts.json {
        let json_results: Vec<_> = results
            .iter()
            .map(|(p, open)| {
                json!({
                    "port": p,
                    "available": !open,
                    "in_use": open
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&json_results)?);
        return Ok(());
    }

    // Human output
    println!();
    let available_count = results.iter().filter(|(_, o)| !o).count();
    let in_use_count = results.iter().filter(|(_, o)| *o).count();

    for (port, open) in &results {
        if *open {
            println!(
                "  {:>5}  {}  {}",
                port.to_string().bright_yellow().bold(),
                error("✗"),
                muted("in use")
            );
        } else {
            println!(
                "  {:>5}  {}  {}",
                port.to_string().bright_white(),
                success("✓"),
                muted("available")
            );
        }
    }

    println!();
    println!(
        "  {} {} available   {} in use",
        muted("→"),
        available_count.to_string().bright_green().bold(),
        in_use_count.to_string().bright_red().bold(),
    );
    println!();

    Ok(())
}
