# port

> A beautiful, cross-platform CLI tool to manage network ports.  
> Replace `lsof`, `netstat`, `ss`, `kill` — with one memorable command.

```
✓ Available         port check 3000
✗ Occupied by node  port who 3000
⚠ Port 3000 freed   port free 3000
```

---

## Installation

### macOS & Linux (One-line Install)
```bash
curl -fsSL https://raw.githubusercontent.com/vijaykarthiktk/port-cli/main/install.sh | sh
```
*Note: Installs to `/usr/local/bin` if run as root/sudo, or `$HOME/.local/bin` otherwise.*

### Windows (PowerShell)
To download and extract the latest executable to your current directory:
```powershell
irm https://github.com/vijaykarthiktk/port-cli/releases/latest/download/port-windows-x64.zip -OutFile port.zip; Expand-Archive port.zip -DestinationPath .; Remove-Item port.zip
```

### Via Cargo
```bash
cargo install port-cli
```

Or download pre-built binaries directly from the [Releases](https://github.com/vijaykarthiktk/port-cli/releases) page.

---

## Commands

### `port who <PORT>`

Show everything about what is using a port.

```
port who 3000

  Port:         3000
  ──────────────────────────────────────────────────
  PID           4182
  Process       node
  User          vijay
  Protocol      TCP
  State         LISTEN
  Address       0.0.0.0:3000
  Command       npm run dev
  Started       2024-01-15 10:23:45 UTC
```

---

### `port free <PORT>`

Interactively kill the process using a port.

```
port free 3000

  ⚠ Port 3000 is occupied

  Process:   node
  PID:       4182

Kill node (PID 4182)? [y/N] y
✓ Killed node (PID 4182) — port 3000 is now free
```

**Flags**

| Flag | Meaning |
|------|---------|
| `--yes` / `-y` | Skip the confirmation prompt |
| `--force` | Send `SIGKILL` instead of `SIGTERM` |

---

### `port check <PORT>`

CI-friendly availability check.

```bash
port check 3000 && echo "Port is free!"
```

- **Exit 0** → port is available  
- **Exit 1** → port is occupied

---

### `port list`

Display all listening ports.

```
port list

╭───────┬───────────┬──────┬──────────┬───────┬────────┬──────────────────╮
│ PORT  │ PROCESS   │ PID  │ USER     │ PROTO │ STATE  │ ADDRESS          │
├───────┼───────────┼──────┼──────────┼───────┼────────┼──────────────────┤
│ 3000  │ node      │ 4182 │ vijay    │ TCP   │ LISTEN │ 0.0.0.0:3000     │
│ 5432  │ postgres  │ 201  │ postgres │ TCP   │ LISTEN │ 127.0.0.1:5432   │
│ 6379  │ redis-ser │ 93   │ redis    │ TCP   │ LISTEN │ 0.0.0.0:6379     │
╰───────┴───────────┴──────┴──────────┴───────┴────────┴──────────────────╯
```

**Flags**

| Flag | Meaning |
|------|---------|
| `--sort port\|pid\|process\|user` | Sort column (default: `port`) |

---

### `port search <PROCESS>`

Find all ports used by a process name (case-insensitive).

```
port search node
```

---

### `port next [START]`

Return the first available port (great for scripts).

```bash
port next          # → 3001
port next 5000     # → 5003

# In a script:
PORT=$(port next 3000)
```

---

### `port scan <START>-<END>`

Scan a range of ports concurrently.

```
port scan 3000-3010

  3000  ✗  in use
  3001  ✓  available
  3002  ✓  available
  3003  ✗  in use
  ...

  → 8 available   2 in use
```

---

### `port open <PORT>`

Open `http://localhost:<PORT>` in the system browser.

```bash
port open 3000
```

---

### `port ping <PORT>`

Check if an HTTP server is responding.

```
port ping 3000

  ✓ HTTP 200  (42ms)
```

---

### `port services`

Reference table of well-known port assignments.

```
port services
port services redis     # filter by name
port services 5432      # filter by port number
```

---

### `port doctor`

Detect common port health issues with actionable suggestions.

```
port doctor

🔍 Running port doctor…

✗ Port 8080 has multiple listeners
  → Listeners: node (PID 4182), python (PID 5000)
  💡 Run `port who 8080` for details, then `port free 8080` to resolve

⚠ MySQL (port 3306) is exposed on all interfaces
  → Process `mysqld` (PID 301) is listening on 0.0.0.0:3306
  💡 Bind MySQL to 127.0.0.1:3306 in its configuration for security

  Summary: 1 error(s)  1 warning(s)  0 info
```

---

## Global Flags

| Flag | Meaning |
|------|---------|
| `--json` / `-j` | Output machine-readable JSON |
| `--verbose` / `-v` | Print extra diagnostic information |
| `--no-color` | Disable ANSI colors (also respects `NO_COLOR` env var) |

Every command supports `--json` for scripting:

```bash
port list --json | jq '.[] | select(.port < 5000)'
port who 3000 --json | jq '.pid'
port check 3000 --json
```

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success / port is free |
| `1` | Port is occupied / error found |
| `2` | Process not found |
| `3` | Invalid argument |
| `4` | Platform not supported |
| `5` | Network error |
| `6` | IO error |
| `7` | Kill failed |
| `13` | Permission denied |

---

## Platform Support

| OS | Method |
|----|--------|
| macOS | `lsof -nP` + `sysinfo` |
| Linux | `/proc/net/tcp*` + `/proc/<pid>/fd/` + `sysinfo` |
| Windows | `netstat -ano` + `sysinfo` |

---

## Development

```bash
# Build
cargo build

# Run tests
cargo test

# Lint
cargo clippy -- -D warnings

# Format
cargo fmt

# Install locally
cargo install --path .
```

---

## License

MIT
