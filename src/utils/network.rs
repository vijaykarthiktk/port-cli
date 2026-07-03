//! Network utility helpers.

use std::net::TcpListener;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::time::timeout;

/// Check whether a TCP port is available for binding (i.e., nothing is
/// listening on it) **synchronously**.
///
/// This works by attempting to bind a `TcpListener`; if it succeeds the port
/// is free, if it fails the port is occupied.
pub fn is_port_available(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

/// Asynchronously check whether a TCP port is reachable (i.e., *something*
/// is listening) within `timeout_ms` milliseconds.
///
/// Returns `true` when a connection can be established.
pub async fn is_port_open(port: u16, timeout_ms: u64) -> bool {
    let addr = format!("127.0.0.1:{}", port);
    timeout(Duration::from_millis(timeout_ms), TcpStream::connect(&addr))
        .await
        .map(|r| r.is_ok())
        .unwrap_or(false)
}

/// Validate that `port` is within the legal range 1–65535.
pub fn validate_port(port: u32) -> Result<u16, crate::error::PortError> {
    if port == 0 || port > 65535 {
        Err(crate::error::PortError::InvalidPort(port))
    } else {
        Ok(port as u16)
    }
}

/// Parse a range string such as `"3000-3010"` into `(start, end)`.
pub fn parse_range(s: &str) -> Result<(u16, u16), crate::error::PortError> {
    let parts: Vec<&str> = s.splitn(2, '-').collect();
    if parts.len() != 2 {
        return Err(crate::error::PortError::InvalidRange(s.to_string()));
    }
    let start: u16 = parts[0]
        .parse()
        .map_err(|_| crate::error::PortError::InvalidRange(s.to_string()))?;
    let end: u16 = parts[1]
        .parse()
        .map_err(|_| crate::error::PortError::InvalidRange(s.to_string()))?;
    if start > end {
        return Err(crate::error::PortError::InvalidRange(s.to_string()));
    }
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_valid() {
        let (s, e) = parse_range("3000-3010").unwrap();
        assert_eq!(s, 3000);
        assert_eq!(e, 3010);
    }

    #[test]
    fn range_invalid_reversed() {
        assert!(parse_range("3010-3000").is_err());
    }

    #[test]
    fn range_invalid_format() {
        assert!(parse_range("3000").is_err());
        assert!(parse_range("abc-def").is_err());
    }

    #[test]
    fn validate_port_valid() {
        assert_eq!(validate_port(3000).unwrap(), 3000);
    }

    #[test]
    fn validate_port_zero() {
        assert!(validate_port(0).is_err());
    }

    #[test]
    fn validate_port_too_large() {
        assert!(validate_port(70000).is_err());
    }
}
