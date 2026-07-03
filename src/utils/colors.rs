//! Color helpers and Unicode icon constants.
//!
//! All functions respect both the `--no-color` flag (set via
//! [`set_color_enabled`]) and the `NO_COLOR` environment variable (handled
//! automatically by the `colored` crate).

use colored::{ColoredString, Colorize};

// ── Icons ─────────────────────────────────────────────────────────────────

pub const ICON_OK: &str = "✓";
pub const ICON_ERR: &str = "✗";
pub const ICON_WARN: &str = "⚠";
pub const ICON_INFO: &str = "ℹ";
pub const ICON_ARROW: &str = "→";
pub const ICON_DOT: &str = "•";
pub const ICON_SEARCH: &str = "🔍";

// ── Color control ─────────────────────────────────────────────────────────

/// Disable ANSI colors globally (called when `--no-color` is passed).
pub fn set_color_enabled(enabled: bool) {
    colored::control::set_override(enabled);
}

// ── Styled text helpers ───────────────────────────────────────────────────

pub fn success(s: &str) -> ColoredString {
    s.bright_green().bold()
}

pub fn error(s: &str) -> ColoredString {
    s.bright_red().bold()
}

pub fn warn(s: &str) -> ColoredString {
    s.bright_yellow().bold()
}

pub fn info(s: &str) -> ColoredString {
    s.bright_cyan()
}

pub fn muted(s: &str) -> ColoredString {
    s.dimmed()
}

pub fn highlight(s: &str) -> ColoredString {
    s.bright_white().bold()
}

// ── Compound helpers ──────────────────────────────────────────────────────

/// `✓ <message>` in green.
pub fn ok_line(msg: &str) -> String {
    format!("{} {}", success(ICON_OK), success(msg))
}

/// `✗ <message>` in red.
pub fn err_line(msg: &str) -> String {
    format!("{} {}", error(ICON_ERR), error(msg))
}

/// `⚠ <message>` in yellow.
pub fn warn_line(msg: &str) -> String {
    format!("{} {}", warn(ICON_WARN), warn(msg))
}

/// `ℹ <message>` in cyan.
pub fn info_line(msg: &str) -> String {
    format!("{} {}", info(ICON_INFO), info(msg))
}

/// Print a section heading separator.
pub fn separator() -> String {
    "─".repeat(50).dimmed().to_string()
}

/// Print a thin divider.
pub fn divider() -> String {
    "·".repeat(50).dimmed().to_string()
}
