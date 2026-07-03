//! `port doctor` — detect common port/process health issues and suggest fixes.

use crate::cli::GlobalOpts;
use crate::platform::Platform;
use crate::utils::colors::{err_line, info_line, muted, ok_line, warn_line};
use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// A single finding produced by the doctor.
#[derive(Debug, Serialize, Deserialize)]
pub struct Finding {
    pub severity: &'static str, // "error" | "warn" | "info"
    pub title: String,
    pub detail: String,
    pub suggestion: String,
}

/// Common development ports that could conflict.
const DEV_PORTS: &[(u16, &str)] = &[
    (3000, "React / Next.js / Rails"),
    (4200, "Angular"),
    (5000, "Flask"),
    (5173, "Vite"),
    (8000, "Django / FastAPI"),
    (8080, "Tomcat / Spring Boot"),
    (8888, "Jupyter"),
];

pub async fn run(platform: &dyn Platform, opts: &GlobalOpts) -> Result<()> {
    if !opts.json {
        println!();
        println!(
            "  {} Running port doctor…",
            "🔍".to_string().bright_cyan().bold()
        );
        println!();
    }

    let pb = if !opts.json {
        let bar = ProgressBar::new_spinner();
        bar.set_style(
            ProgressStyle::with_template("  {spinner:.cyan} {msg}")
                .unwrap()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"),
        );
        bar.enable_steady_tick(Duration::from_millis(80));
        Some(bar)
    } else {
        None
    };

    let set_msg = |msg: &str| {
        if let Some(ref bar) = pb {
            bar.set_message(msg.to_string());
        }
    };

    let mut findings: Vec<Finding> = Vec::new();

    // ── 1. List all listeners ─────────────────────────────────────────────
    set_msg("Fetching port list…");
    let listeners = platform.list_listeners().unwrap_or_default();

    // ── 2. Duplicate listeners (multiple PIDs on same port) ───────────────
    set_msg("Checking for duplicate listeners…");
    {
        let mut port_pids: HashMap<u16, Vec<(u32, String)>> = HashMap::new();
        for e in &listeners {
            port_pids
                .entry(e.port)
                .or_default()
                .push((e.pid, e.name.clone()));
        }
        for (port, pids) in &port_pids {
            if pids.len() > 1 {
                let procs: Vec<String> = pids
                    .iter()
                    .map(|(pid, name)| format!("{} (PID {})", name, pid))
                    .collect();
                findings.push(Finding {
                    severity: "error",
                    title: format!("Port {} has multiple listeners", port),
                    detail: format!("Listeners: {}", procs.join(", ")),
                    suggestion: format!(
                        "Run `port who {}` for details, then `port free {}` to resolve",
                        port, port
                    ),
                });
            }
        }
    }

    // ── 3. Common dev port conflicts ──────────────────────────────────────
    set_msg("Checking common development ports…");
    {
        let occupied_ports: HashMap<u16, &str> = listeners
            .iter()
            .map(|e| (e.port, e.name.as_str()))
            .collect();

        for (port, framework) in DEV_PORTS {
            if let Some(process) = occupied_ports.get(port) {
                findings.push(Finding {
                    severity: "warn",
                    title: format!("Dev port {} ({}) is occupied by `{}`", port, framework, process),
                    detail: format!("Port {} is the default for {} and is currently in use.", port, framework),
                    suggestion: format!(
                        "If you meant to start a new {} server, use `port next {}` to find a free port",
                        framework, port
                    ),
                });
            }
        }
    }

    // ── 4. Ports listening on all interfaces (0.0.0.0) ───────────────────
    set_msg("Checking for wide-open listeners…");
    {
        let sensitive: &[(u16, &str)] = &[
            (3306, "MySQL"),
            (5432, "PostgreSQL"),
            (6379, "Redis"),
            (27017, "MongoDB"),
            (9200, "Elasticsearch"),
        ];

        for e in &listeners {
            let is_wide = e.local_addr.starts_with("0.0.0.0") || e.local_addr.starts_with("*:");
            if is_wide {
                if let Some((_, svc)) = sensitive.iter().find(|(p, _)| *p == e.port) {
                    findings.push(Finding {
                        severity: "warn",
                        title: format!("{} (port {}) is exposed on all interfaces", svc, e.port),
                        detail: format!(
                            "Process `{}` (PID {}) is listening on {} — visible to the network.",
                            e.name, e.pid, e.local_addr
                        ),
                        suggestion: format!(
                            "Bind {} to 127.0.0.1:{} in its configuration for security",
                            svc, e.port
                        ),
                    });
                }
            }
        }
    }

    // ── 5. High-numbered ports with root/SYSTEM ownership ────────────────
    set_msg("Checking for suspicious processes…");
    {
        for e in &listeners {
            let is_suspicious = e.port > 1024
                && (e.user == "root" || e.user == "SYSTEM")
                && !matches!(
                    e.name.as_str(),
                    "nginx" | "apache2" | "httpd" | "sshd" | "docker" | "systemd"
                );
            if is_suspicious {
                findings.push(Finding {
                    severity: "warn",
                    title: format!(
                        "Process `{}` (PID {}) runs as {} on port {}",
                        e.name, e.pid, e.user, e.port
                    ),
                    detail: "Running a high-numbered port as root/SYSTEM is unusual.".to_string(),
                    suggestion: format!(
                        "Investigate with `port who {}` and verify this is intentional",
                        e.port
                    ),
                });
            }
        }
    }

    // ── 6. No listeners at all ────────────────────────────────────────────
    if listeners.is_empty() {
        findings.push(Finding {
            severity: "info",
            title: "No listening ports found".to_string(),
            detail: "No TCP or UDP sockets are in the LISTEN state.".to_string(),
            suggestion: "If you expected services to be running, check that they started correctly"
                .to_string(),
        });
    }

    if let Some(bar) = pb {
        bar.finish_and_clear();
    }

    // ── Output ────────────────────────────────────────────────────────────
    if opts.json {
        println!("{}", serde_json::to_string_pretty(&findings)?);
        return Ok(());
    }

    if findings.is_empty() {
        println!("{}", ok_line("All clear — no issues detected"));
        println!();
        return Ok(());
    }

    for f in &findings {
        let header = match f.severity {
            "error" => err_line(&f.title),
            "warn" => warn_line(&f.title),
            _ => info_line(&f.title),
        };
        println!("{}", header);
        println!("  {} {}", muted("→"), muted(&f.detail));
        println!(
            "  {} {}",
            "💡".to_string().bright_yellow(),
            f.suggestion.bright_white()
        );
        println!();
    }

    let errors = findings.iter().filter(|f| f.severity == "error").count();
    let warnings = findings.iter().filter(|f| f.severity == "warn").count();
    let infos = findings.iter().filter(|f| f.severity == "info").count();

    println!(
        "  {} {} error(s)  {} warning(s)  {} info",
        muted("Summary:"),
        errors.to_string().bright_red().bold(),
        warnings.to_string().bright_yellow().bold(),
        infos.to_string().bright_cyan().bold(),
    );
    println!();

    if errors > 0 {
        std::process::exit(1);
    }

    Ok(())
}
