//! Browser-open utility.

use anyhow::Result;

/// Open `url` in the system default browser.
///
/// On macOS this calls `open(1)`, on Linux `xdg-open(1)`, and on Windows
/// the `webbrowser` crate's built-in launcher.
pub fn open_url(url: &str) -> Result<()> {
    webbrowser::open(url).map_err(|e| anyhow::anyhow!("Failed to open browser: {}", e))
}
