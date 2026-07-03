//! CLI argument definitions using `clap` derive API.

use crate::commands::list::SortBy;
use clap::{Parser, Subcommand};

// ── Global options ────────────────────────────────────────────────────────

/// Options available on every subcommand.
#[derive(Debug, Clone)]
pub struct GlobalOpts {
    /// Emit machine-readable JSON instead of human output.
    pub json: bool,
    /// Print additional diagnostic information.
    pub verbose: bool,
}

// ── Top-level CLI ─────────────────────────────────────────────────────────

/// port — a beautiful CLI tool to manage network ports.
///
/// Replace `lsof`, `netstat`, `kill`, and friends with a single, memorable
/// command that feels as polished as `git` or `cargo`.
#[derive(Parser, Debug)]
#[command(
    name = "port",
    version,
    author,
    about = "A beautiful CLI tool to manage network ports",
    long_about = concat!(
        "port — replace lsof, netstat, and kill with one command.\n\n",
        "Examples:\n",
        "  port who 3000          Show what's using port 3000\n",
        "  port free 3000         Kill the process on port 3000\n",
        "  port list              List all listening ports\n",
        "  port scan 3000-3010    Scan a port range\n",
        "  port check 8080        Check if port 8080 is available (CI-friendly)\n",
        "  port next 3000         Find the next free port after 3000\n",
        "  port doctor            Detect common port issues\n",
    ),
    propagate_version = true,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output as JSON (machine-readable).
    #[arg(global = true, long, short = 'j', help = "Output as JSON")]
    pub json: bool,

    /// Print additional diagnostics.
    #[arg(global = true, long, short = 'v', help = "Verbose output")]
    pub verbose: bool,

    /// Disable ANSI colors (also respects NO_COLOR env var).
    #[arg(global = true, long, help = "Disable colored output")]
    pub no_color: bool,
}

impl Cli {
    pub fn global_opts(&self) -> GlobalOpts {
        GlobalOpts {
            json: self.json,
            verbose: self.verbose,
        }
    }
}

// ── Subcommands ───────────────────────────────────────────────────────────

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Show what process is using a port.
    ///
    /// Examples:
    ///   port who 3000
    ///   port who 5432 --json
    #[command(after_help = "Tip: use `port free <PORT>` to kill the process.")]
    Who {
        /// Port number to inspect.
        port: u16,
    },

    /// Free a port by killing its process.
    ///
    /// Examples:
    ///   port free 3000
    ///   port free 3000 --yes
    ///   port free 3000 --force
    #[command(after_help = "Tip: use --force to send SIGKILL instead of SIGTERM.")]
    Free {
        /// Port number to free.
        port: u16,

        /// Skip the confirmation prompt.
        #[arg(short, long)]
        yes: bool,

        /// Send SIGKILL instead of SIGTERM (Unix) / always terminates on Windows.
        #[arg(long)]
        force: bool,
    },

    /// Check if a port is available (exit 0 = free, exit 1 = occupied).
    ///
    /// Examples:
    ///   port check 3000
    ///   port check 8080 && echo "free!"
    #[command(
        after_help = "Tip: combine with && in scripts — exits 0 only when the port is free."
    )]
    Check {
        /// Port number to check.
        port: u16,
    },

    /// List all listening ports.
    ///
    /// Examples:
    ///   port list
    ///   port list --sort process
    ///   port list --json
    List {
        /// Sort column.
        #[arg(long, default_value = "port", value_enum)]
        sort: SortBy,
    },

    /// Find all ports used by a process name.
    ///
    /// Examples:
    ///   port search node
    ///   port search postgres
    #[command(name = "search")]
    Search {
        /// Process name to search for (case-insensitive substring match).
        process: String,
    },

    /// Find the next available port.
    ///
    /// Examples:
    ///   port next
    ///   port next 5000
    #[command(after_help = "Tip: use in scripts: PORT=$(port next 3000)")]
    Next {
        /// Start searching from this port (default: 3000).
        #[arg(default_value = "3000")]
        start: u16,
    },

    /// Scan a range of ports.
    ///
    /// Examples:
    ///   port scan 3000-3010
    ///   port scan 8000-9000 --json
    #[command(after_help = "Tip: ✓ = available, ✗ = in use.")]
    Scan {
        /// Port range in START-END format (e.g. 3000-3010).
        range: String,
    },

    /// Open a port in the system browser.
    ///
    /// Examples:
    ///   port open 3000
    ///   port open 8080
    Open {
        /// Port to open in the browser.
        port: u16,
    },

    /// Check if an HTTP server is responding on a port.
    ///
    /// Examples:
    ///   port ping 3000
    ///   port ping 8080
    #[command(after_help = "Tip: exit code is 0 for HTTP 2xx, 1 for errors.")]
    Ping {
        /// Port to ping.
        port: u16,
    },

    /// Show a reference table of well-known port assignments.
    ///
    /// Examples:
    ///   port services
    ///   port services redis
    ///   port services 5432
    Services {
        /// Optional filter string (name, description, or port number).
        filter: Option<String>,
    },

    /// Detect common port and process issues.
    ///
    /// Checks for:
    ///   • duplicate listeners
    ///   • common development port conflicts
    ///   • sensitive databases exposed on all interfaces
    ///   • suspicious high-numbered root processes
    ///
    /// Examples:
    ///   port doctor
    ///   port doctor --json
    Doctor,
}
