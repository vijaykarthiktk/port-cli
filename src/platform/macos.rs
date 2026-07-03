//! macOS platform implementation.
//!
//! Uses `lsof -nP` to enumerate open network files and enriches the results
//! with `sysinfo` for process start-time and full command-line details.

use super::{Platform, PortEntry};
use anyhow::{Context, Result};
use chrono::{TimeZone, Utc};
use std::process::Command;
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, Signal, System, Users};

pub struct MacOSPlatform;

impl MacOSPlatform {
    pub fn new() -> Self {
        MacOSPlatform
    }

    // ── lsof helpers ──────────────────────────────────────────────────────

    fn run_lsof(&self, args: &[&str]) -> Result<String> {
        let out = Command::new("lsof")
            .args(args)
            .output()
            .context("Failed to execute `lsof`. Is it installed?")?;
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    // ── Parsing ───────────────────────────────────────────────────────────

    /// Parse the plain-text output of `lsof -nP …` into `PortEntry` values.
    ///
    /// lsof output columns (separated by runs of whitespace, NOT fixed-width):
    /// ```text
    /// COMMAND      PID          USER   FD   TYPE             DEVICE SIZE/OFF NODE NAME
    /// node        4182  vijaykarthik  23u  IPv4 0x96aea137de3bb488      0t0  TCP *:3000 (LISTEN)
    /// ```
    ///
    /// **Critical**: we use `split_whitespace()` (splits on whitespace *runs*), not
    /// `splitn(n, char::is_whitespace)` (splits on individual chars, burning quota
    /// on the multiple spaces lsof inserts between columns).
    fn parse_lsof_output(&self, stdout: &str) -> Vec<PortEntry> {
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();

        stdout
            .lines()
            .skip(1) // skip header
            .filter_map(|line| self.parse_line(line, &sys, &users))
            .collect()
    }

    fn parse_line(&self, line: &str, sys: &System, users: &Users) -> Option<PortEntry> {
        // Use split_whitespace() to split on RUNS of whitespace.
        // This is critical because lsof pads columns with multiple spaces, and
        // the long hex DEVICE field (e.g. 0x96aea137de3bb488) pushes everything
        // further right.
        //
        // Expected token positions (0-indexed):
        //   0=COMMAND  1=PID  2=USER  3=FD  4=TYPE  5=DEVICE  6=SIZE/OFF  7=NODE  8+=NAME
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() < 9 {
            return None;
        }

        let lsof_cmd = tokens[0];
        let pid: u32 = tokens[1].parse().ok()?;
        let lsof_user = tokens[2].to_string();
        // tokens[3] = FD
        // tokens[4] = TYPE (IPv4/IPv6)
        // tokens[5] = DEVICE
        // tokens[6] = SIZE/OFF
        let node = tokens[7]; // TCP or UDP

        // NAME field spans tokens[8..] — rejoin with spaces to reconstruct
        // strings like "*:3000 (LISTEN)" or "127.0.0.1:52794->10.0.0.1:443 (ESTABLISHED)"
        let name_field = tokens[8..].join(" ");

        let (port, state, local_addr) = Self::parse_name_field(&name_field)?;

        // Enrich via sysinfo
        let sys_pid = Pid::from(pid as usize);
        let (process_name, command, start_time) = match sys.process(sys_pid) {
            Some(proc) => {
                let pname = proc.name().to_string();
                let cmd = proc.cmd().join(" ");
                let ts = proc.start_time();
                let dt_str = Utc
                    .timestamp_opt(ts as i64, 0)
                    .single()
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string());
                (pname, cmd, dt_str)
            }
            None => (lsof_cmd.to_string(), String::new(), None),
        };

        // Prefer sysinfo user name when available
        let user = {
            let sys_user = sys
                .process(sys_pid)
                .and_then(|p| p.user_id())
                .and_then(|uid| users.get_user_by_id(uid))
                .map(|u| u.name().to_string());
            sys_user.unwrap_or(lsof_user)
        };

        Some(PortEntry {
            port,
            pid,
            name: process_name,
            user,
            protocol: node.to_uppercase(),
            state,
            local_addr,
            command,
            start_time,
        })
    }

    /// Extract `(port, state, local_addr)` from the lsof NAME field.
    ///
    /// Handled formats:
    /// - `*:3000 (LISTEN)`                          → port 3000, LISTEN
    /// - `127.0.0.1:5432 (LISTEN)`                  → port 5432, LISTEN
    /// - `[::]:6379 (LISTEN)`                       → port 6379, LISTEN
    /// - `192.168.1.5:52796->34.54.84.110:443 (ESTABLISHED)` → port 52796, ESTABLISHED
    /// - `127.0.0.1:52794` (no state)               → port 52794, UNKNOWN
    fn parse_name_field(name: &str) -> Option<(u16, String, String)> {
        let name = name.trim();

        // The first whitespace-delimited token is the local (or connection) address
        let addr_token = name.split_whitespace().next()?.trim();

        // State is in the second token, surrounded by parentheses
        let state = name
            .split_whitespace()
            .nth(1)
            .map(|s| {
                s.trim()
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .to_uppercase()
            })
            .unwrap_or_else(|| "UNKNOWN".to_string());

        // For connections shown as "local->remote", use only the local part
        let local_part = addr_token.split("->").next()?;

        // Port is after the last ':' (handles IPv6 addresses with brackets)
        let colon_pos = local_part.rfind(':')?;
        let port_str = &local_part[colon_pos + 1..];
        let port: u16 = port_str.parse().ok()?;

        Some((port, state, local_part.to_string()))
    }

    // ── Core query ────────────────────────────────────────────────────────

    /// Run `lsof` with the given arguments and return parsed entries.
    fn query(&self, args: &[&str]) -> Vec<PortEntry> {
        self.run_lsof(args)
            .map(|out| self.parse_lsof_output(&out))
            .unwrap_or_default()
    }

    // ── sysinfo kill ──────────────────────────────────────────────────────

    fn sysinfo_kill(pid: u32, force: bool) -> Result<()> {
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

// ── Platform impl ─────────────────────────────────────────────────────────

impl Platform for MacOSPlatform {
    fn list_listeners(&self) -> Result<Vec<PortEntry>> {
        // Query all TCP sockets in LISTEN state
        let mut entries = self.query(&["-nP", "-iTCP", "-sTCP:LISTEN"]);

        // Also query UDP (UDP has no LISTEN state flag in lsof)
        entries.extend(self.query(&["-nP", "-iUDP"]));

        // If the -sTCP:LISTEN filter returned nothing (older lsof versions),
        // fall back to querying all TCP and filtering by state in code.
        if entries.is_empty() {
            let all_tcp = self.query(&["-nP", "-iTCP"]);
            entries.extend(
                all_tcp
                    .into_iter()
                    .filter(|e| e.state == "LISTEN" || e.state == "LISTENING"),
            );
        }

        entries.sort_by_key(|e| e.port);
        entries.dedup_by_key(|e| (e.port, e.pid, e.protocol.clone()));
        Ok(entries)
    }

    fn get_port_info(&self, port: u16) -> Result<Option<PortEntry>> {
        // Query all TCP/UDP on this specific port without a state filter so we
        // catch LISTEN, ESTABLISHED, TIME_WAIT, etc.
        let filter = format!("-i:{}", port);
        let entries = self.query(&["-nP", &filter]);

        // Prefer LISTEN entries (i.e., the actual server socket)
        if let Some(listen) = entries
            .iter()
            .find(|e| e.state == "LISTEN" || e.state == "LISTENING")
        {
            return Ok(Some(listen.clone()));
        }

        // Fall back to the first entry (connection, UDP, etc.)
        Ok(entries.into_iter().next())
    }

    fn kill_process(&self, pid: u32, force: bool) -> Result<()> {
        Self::sysinfo_kill(pid, force)
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_name_field_wildcard_listen() {
        let (port, state, addr) = MacOSPlatform::parse_name_field("*:3000 (LISTEN)").unwrap();
        assert_eq!(port, 3000);
        assert_eq!(state, "LISTEN");
        assert_eq!(addr, "*:3000");
    }

    #[test]
    fn parse_name_field_localhost_listen() {
        let (port, state, _) = MacOSPlatform::parse_name_field("127.0.0.1:5432 (LISTEN)").unwrap();
        assert_eq!(port, 5432);
        assert_eq!(state, "LISTEN");
    }

    #[test]
    fn parse_name_field_ipv6_listen() {
        let (port, state, _) = MacOSPlatform::parse_name_field("[::]:6379 (LISTEN)").unwrap();
        assert_eq!(port, 6379);
        assert_eq!(state, "LISTEN");
    }

    #[test]
    fn parse_name_field_no_state() {
        let (port, state, _) = MacOSPlatform::parse_name_field("127.0.0.1:52794").unwrap();
        assert_eq!(port, 52794);
        assert_eq!(state, "UNKNOWN");
    }

    #[test]
    fn parse_name_field_established_connection() {
        let (port, state, addr) =
            MacOSPlatform::parse_name_field("192.168.1.5:52796->34.54.84.110:443 (ESTABLISHED)")
                .unwrap();
        assert_eq!(port, 52796);
        assert_eq!(state, "ESTABLISHED");
        assert_eq!(addr, "192.168.1.5:52796");
    }

    #[test]
    fn parse_line_realistic_lsof_output() {
        // Simulate the real lsof output with long hex DEVICE field and
        // multiple spaces between columns — this is the case that broke
        // the old splitn(10, ...) approach.
        let plat = MacOSPlatform::new();
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();

        // Real-world line from macOS lsof (spaces compressed here but DEVICE
        // is 18 chars which shifts everything right)
        let line =
            "node        4182  vijaykarthik   23u  IPv4 0x96aea137de3bb488      0t0  TCP *:3000 (LISTEN)";
        let entry = plat.parse_line(line, &sys, &users);
        assert!(
            entry.is_some(),
            "parse_line must succeed for realistic lsof output"
        );
        let e = entry.unwrap();
        assert_eq!(e.port, 3000);
        assert_eq!(e.state, "LISTEN");
        assert_eq!(e.protocol, "TCP");
    }

    #[test]
    fn parse_line_short_line_returns_none() {
        let plat = MacOSPlatform::new();
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();
        // Fewer than 9 tokens → must return None, not panic
        let entry = plat.parse_line("node 4182 user 23u IPv4", &sys, &users);
        assert!(entry.is_none());
    }
}
