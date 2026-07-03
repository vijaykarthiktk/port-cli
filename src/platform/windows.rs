//! Windows platform implementation.
//!
//! Uses `netstat -ano` to enumerate connections, then resolves PIDs to process
//! names via `sysinfo`.

use super::{Platform, PortEntry};
use anyhow::{Context, Result};
use chrono::{TimeZone, Utc};
use std::process::Command;
use sysinfo::{Pid, ProcessRefreshKind, RefreshKind, System, Users};

pub struct WindowsPlatform;

impl WindowsPlatform {
    pub fn new() -> Self {
        WindowsPlatform
    }

    fn run_netstat() -> Result<String> {
        let out = Command::new("netstat")
            .args(["-ano"])
            .output()
            .context("Failed to execute `netstat`")?;
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Parse a single netstat line such as:
    /// ```text
    ///   TCP    0.0.0.0:3000    0.0.0.0:0    LISTENING    4182
    /// ```
    fn parse_netstat_line(line: &str, sys: &System, users: &Users) -> Option<PortEntry> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        // Minimum: Proto  LocalAddress  ForeignAddress  State  PID
        if parts.len() < 5 {
            return None;
        }

        let protocol = parts[0].to_uppercase();
        if protocol != "TCP" && protocol != "UDP" {
            return None;
        }

        let local = parts[1];

        // For UDP, netstat -ano doesn't show a state column
        let (state, pid_str) = if protocol == "UDP" {
            ("LISTEN", parts[4])
        } else {
            if parts.len() < 5 {
                return None;
            }
            (parts[3], parts[4])
        };

        let pid: u32 = pid_str.parse().ok()?;

        // local address format: "0.0.0.0:3000" or "[::]:3000"
        let colon_pos = local.rfind(':')?;
        let port: u16 = local[colon_pos + 1..].parse().ok()?;
        let local_addr = local.to_string();

        let sys_pid = Pid::from(pid as usize);
        let (name, user, command, start_time) = match sys.process(sys_pid) {
            Some(proc) => {
                let n = proc.name().to_string();
                let cmd = proc.cmd().join(" ");
                let u = proc
                    .user_id()
                    .and_then(|uid| users.get_user_by_id(uid))
                    .map(|u| u.name().to_string())
                    .unwrap_or_else(|| "SYSTEM".to_string());
                let ts = proc.start_time();
                let dt = Utc
                    .timestamp_opt(ts as i64, 0)
                    .single()
                    .map(|dt| dt.format("%Y-%m-%d %H:%M:%S UTC").to_string());
                (n, u, cmd, dt)
            }
            None => (
                format!("<pid:{}>", pid),
                "SYSTEM".to_string(),
                String::new(),
                None,
            ),
        };

        Some(PortEntry {
            port,
            pid,
            name,
            user,
            protocol,
            state: state.to_string(),
            local_addr,
            command,
            start_time,
        })
    }
}

impl Platform for WindowsPlatform {
    fn list_listeners(&self) -> Result<Vec<PortEntry>> {
        let stdout = Self::run_netstat()?;
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();

        let mut entries: Vec<PortEntry> = stdout
            .lines()
            .filter_map(|l| Self::parse_netstat_line(l, &sys, &users))
            .filter(|e| e.state == "LISTENING" || e.state == "LISTEN")
            .collect();

        entries.sort_by_key(|e| e.port);
        entries.dedup_by_key(|e| (e.port, e.pid, e.protocol.clone()));
        Ok(entries)
    }

    fn get_port_info(&self, port: u16) -> Result<Option<PortEntry>> {
        let entries = self.list_listeners()?;
        Ok(entries.into_iter().find(|e| e.port == port))
    }

    fn kill_process(&self, pid: u32, _force: bool) -> Result<()> {
        // On Windows there is no SIGTERM distinction; taskkill always hard-kills.
        let status = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/F"])
            .status()
            .context("Failed to run taskkill")?;

        if status.success() {
            Ok(())
        } else {
            anyhow::bail!("taskkill failed for PID {}", pid)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_netstat_tcp_line() {
        let sys = System::new_with_specifics(
            RefreshKind::new().with_processes(ProcessRefreshKind::everything()),
        );
        let users = Users::new_with_refreshed_list();
        // Simulate a line that references PID 0 (likely exists as idle process on Windows)
        let line = "  TCP    0.0.0.0:3000    0.0.0.0:0    LISTENING    0";
        if let Some(entry) = WindowsPlatform::parse_netstat_line(line, &sys, &users) {
            assert_eq!(entry.port, 3000);
            assert_eq!(entry.protocol, "TCP");
        }
    }
}
