//! Platform abstraction layer.
//!
//! The [`Platform`] trait provides a single interface for querying and
//! managing network ports across macOS, Linux, and Windows.  Each target OS
//! has its own implementation module selected at compile-time via `#[cfg]`
//! attributes.

use anyhow::Result;
use serde::{Deserialize, Serialize};

// ── Per-OS implementations ────────────────────────────────────────────────

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;

// ── Shared data types ────────────────────────────────────────────────────

/// All information about a single port listener (or active connection).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortEntry {
    /// The local port number.
    pub port: u16,
    /// PID of the owning process.
    pub pid: u32,
    /// Short process name (e.g. `node`, `python`).
    pub name: String,
    /// Username that owns the process.
    pub user: String,
    /// Transport protocol: `TCP` or `UDP`.
    pub protocol: String,
    /// Socket state: `LISTEN`, `ESTABLISHED`, `TIME_WAIT`, …
    pub state: String,
    /// Local address string (e.g. `0.0.0.0:3000`, `127.0.0.1:5432`).
    pub local_addr: String,
    /// Full command line used to start the process.
    pub command: String,
    /// Human-readable process start timestamp, if available.
    pub start_time: Option<String>,
}

// ── Platform trait ────────────────────────────────────────────────────────

/// Abstraction over OS-specific networking and process APIs.
pub trait Platform: Send + Sync {
    /// Return all ports currently in the `LISTEN` / `LISTENING` state.
    fn list_listeners(&self) -> Result<Vec<PortEntry>>;

    /// Return information about what is listening on `port`, or `None` if the
    /// port is free.
    fn get_port_info(&self, port: u16) -> Result<Option<PortEntry>>;

    /// Send a graceful termination signal to `pid` (`SIGTERM` on Unix,
    /// `TerminateProcess` on Windows).
    ///
    /// When `force` is `true` the process receives `SIGKILL` on Unix instead.
    fn kill_process(&self, pid: u32, force: bool) -> Result<()>;
}

// ── Factory ───────────────────────────────────────────────────────────────

/// Return the platform implementation for the current OS.
#[cfg(target_os = "macos")]
pub fn get_platform() -> Box<dyn Platform> {
    Box::new(macos::MacOSPlatform::new())
}

#[cfg(target_os = "linux")]
pub fn get_platform() -> Box<dyn Platform> {
    Box::new(linux::LinuxPlatform::new())
}

#[cfg(target_os = "windows")]
pub fn get_platform() -> Box<dyn Platform> {
    Box::new(windows::WindowsPlatform::new())
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
pub fn get_platform() -> Box<dyn Platform> {
    panic!("Unsupported platform. port supports macOS, Linux, and Windows.");
}
