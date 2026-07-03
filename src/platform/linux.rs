//! Linux platform implementation.
//!
//! Reads `/proc/net/tcp`, `/proc/net/tcp6`, and `/proc/net/udp` directly to
//! enumerate socket state, then maps socket inodes to PIDs by scanning
//! `/proc/<pid>/fd/` symlinks.  Process metadata is retrieved via `sysinfo`.

use super::{Platform, PortEntry};
use anyhow::{Context, Result};
use chrono::{TimeZone, Utc};
use std::collections::HashMap;
use std::fs;
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, Signal, System, Users};

pub struct LinuxPlatform;

impl LinuxPlatform {
    pub fn new() -> Self {
        LinuxPlatform
    }

    // ── /proc/net parsing ─────────────────────────────────────────────────

    /// Read `/proc/net/tcp` (or tcp6/udp) and return
    /// `(local_addr, port, state_str, inode)` tuples.
    fn read_proc_net(path: &str) -> Result<Vec<(String, u16, String, u64)>> {
        let content = fs::read_to_string(path).with_context(|| format!("Cannot read {}", path))?;

        let mut rows = Vec::new();
        for line in content.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 10 {
                continue;
            }

            // field[1] = "local_hex_ip:hex_port"
            let local = fields[1];
            let state_hex = fields[3];
            // field[9] = inode
            let inode: u64 = fields[9].parse().unwrap_or(0);
            if inode == 0 {
                continue;
            }

            let state_code = u8::from_str_radix(state_hex, 16).unwrap_or(0);
            let state = tcp_state_name(state_code).to_string();

            // Parse IP:PORT
            if let Some((addr, port)) = Self::parse_hex_addr(local) {
                rows.push((addr, port, state, inode));
            }
        }
        Ok(rows)
    }

    /// Decode a hex address like `00000000:0BB8` into `("0.0.0.0", 3000)`.
    fn parse_hex_addr(hex: &str) -> Option<(String, u16)> {
        let (ip_hex, port_hex) = hex.split_once(':')?;
        let port = u16::from_str_radix(port_hex, 16).ok()?;

        // IPv4: 8 hex chars, little-endian uint32
        let addr = if ip_hex.len() == 8 {
            let n = u32::from_str_radix(ip_hex, 16).ok()?;
            let b = n.to_le_bytes();
            format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3])
        } else {
            // IPv6: 32 hex chars — represent as simplified string
            format!("[{ip_hex}]")
        };

        Some((addr, port))
    }

    // ── inode → PID mapping ───────────────────────────────────────────────

    /// Build a map from socket inode → PID by scanning `/proc/*/fd/`.
    fn build_inode_map() -> HashMap<u64, u32> {
        let mut map = HashMap::new();

        let proc_dir = match fs::read_dir("/proc") {
            Ok(d) => d,
            Err(_) => return map,
        };

        for entry in proc_dir.flatten() {
            let fname = entry.file_name();
            let pid_str = fname.to_string_lossy();
            let pid: u32 = match pid_str.parse() {
                Ok(p) => p,
                Err(_) => continue,
            };

            let fd_dir = format!("/proc/{}/fd", pid);
            let fds = match fs::read_dir(&fd_dir) {
                Ok(d) => d,
                Err(_) => continue, // permission denied – skip
            };

            for fd in fds.flatten() {
                if let Ok(link) = fs::read_link(fd.path()) {
                    let link_str = link.to_string_lossy();
                    // Socket symlinks look like "socket:[12345]"
                    if let Some(inode_str) = link_str
                        .strip_prefix("socket:[")
                        .and_then(|s| s.strip_suffix(']'))
                    {
                        if let Ok(inode) = inode_str.parse::<u64>() {
                            map.entry(inode).or_insert(pid);
                        }
                    }
                }
            }
        }
        map
    }

    // ── Entry enrichment ──────────────────────────────────────────────────

    fn enrich(
        pid: u32,
        port: u16,
        local_addr: String,
        protocol: &str,
        state: String,
        sys: &System,
        users: &Users,
    ) -> PortEntry {
        let sys_pid = Pid::from(pid as usize);
        let (name, user, command, start_time) = match sys.process(sys_pid) {
            Some(proc) => {
                let n = proc.name().to_string();
                let cmd = proc.cmd().join(" ");
                let u = proc
                    .user_id()
                    .and_then(|uid| users.get_user_by_id(uid))
                    .map(|u| u.name().to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                let ts = proc.start_time();
                let dt = Utc
                    .timestamp_opt(ts as i64, 0)
                    .single()
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string());
                (n, u, cmd, dt)
            }
            None => (
                format!("<pid:{}>", pid),
                "unknown".to_string(),
                String::new(),
                None,
            ),
        };

        PortEntry {
            port,
            pid,
            name,
            user,
            protocol: protocol.to_string(),
            state,
            local_addr: format!("{}:{}", local_addr, port),
            command,
            start_time,
        }
    }

    // ── Core query ────────────────────────────────────────────────────────

    fn query_all(&self, only_listen: bool) -> Result<Vec<PortEntry>> {
        let inode_map = Self::build_inode_map();
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();

        let mut results = Vec::new();

        for (path, proto) in &[
            ("/proc/net/tcp", "TCP"),
            ("/proc/net/tcp6", "TCP"),
            ("/proc/net/udp", "UDP"),
            ("/proc/net/udp6", "UDP"),
        ] {
            let rows = match Self::read_proc_net(path) {
                Ok(r) => r,
                Err(_) => continue,
            };

            for (addr, port, state, inode) in rows {
                if only_listen && state != "LISTEN" {
                    continue;
                }
                if let Some(&pid) = inode_map.get(&inode) {
                    results.push(Self::enrich(pid, port, addr, proto, state, &sys, &users));
                }
            }
        }

        results.sort_by_key(|e| e.port);
        results.dedup_by_key(|e| (e.port, e.pid, e.protocol.clone()));
        Ok(results)
    }
}

// ── TCP state name ────────────────────────────────────────────────────────

fn tcp_state_name(code: u8) -> &'static str {
    match code {
        0x01 => "ESTABLISHED",
        0x02 => "SYN_SENT",
        0x03 => "SYN_RECV",
        0x04 => "FIN_WAIT1",
        0x05 => "FIN_WAIT2",
        0x06 => "TIME_WAIT",
        0x07 => "CLOSE",
        0x08 => "CLOSE_WAIT",
        0x09 => "LAST_ACK",
        0x0A => "LISTEN",
        0x0B => "CLOSING",
        _ => "UNKNOWN",
    }
}

// ── Platform impl ─────────────────────────────────────────────────────────

impl Platform for LinuxPlatform {
    fn list_listeners(&self) -> Result<Vec<PortEntry>> {
        self.query_all(true)
    }

    fn get_port_info(&self, port: u16) -> Result<Option<PortEntry>> {
        let entries = self.query_all(false)?;
        Ok(entries
            .into_iter()
            .find(|e| e.port == port && e.state == "LISTEN")
            .or_else(|| {
                // UDP fallback
                self.query_all(false).ok().and_then(|e| {
                    e.into_iter()
                        .find(|e| e.port == port && e.protocol == "UDP")
                })
            }))
    }

    fn kill_process(&self, pid: u32, force: bool) -> Result<()> {
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let sys_pid = Pid::from(pid as usize);
        match sys.process(sys_pid) {
            None => anyhow::bail!("Process {} not found", pid),
            Some(proc) => {
                if force {
                    proc.kill();
                } else {
                    let sent = proc.kill_with(Signal::Term).unwrap_or(false);
                    if !sent {
                        proc.kill();
                    }
                }
                Ok(())
            }
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_addr_ipv4() {
        let (addr, port) = LinuxPlatform::parse_hex_addr("00000000:0BB8").unwrap();
        assert_eq!(port, 3000);
        assert_eq!(addr, "0.0.0.0");
    }

    #[test]
    fn parse_hex_addr_localhost() {
        let (addr, port) = LinuxPlatform::parse_hex_addr("0101007F:1538").unwrap();
        assert_eq!(port, 5432);
        assert_eq!(addr, "127.0.1.1");
    }

    #[test]
    fn tcp_state_listen() {
        assert_eq!(tcp_state_name(0x0A), "LISTEN");
    }

    #[test]
    fn tcp_state_established() {
        assert_eq!(tcp_state_name(0x01), "ESTABLISHED");
    }
}
