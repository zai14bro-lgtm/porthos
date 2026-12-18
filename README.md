<div align="center">

# porthos

**What's eating your ports?**

A tiny, hacker-minimalist port inspector & killer for your terminal.

> ¡The First CLI PROJECT FOR KILLING PORTS IN RUST Vibecoded in spanish and english Version: 0.1 beta

Pure Rust · single binary · zero dependencies · ~330 KB · **vibe coded**

[![vibe coded](https://img.shields.io/badge/vibe%20coded-yes-39FF14?style=flat-square)](https://github.com/zai14bro-lgtm/porthos) [![beta](https://img.shields.io/badge/status-beta-FFD666?style=flat-square)](https://github.com/zai14bro-lgtm/porthos)

</div>

---

`porthos` shows what is listening on your machine, who owns it, and frees the port when you need it.

No `netstat` archaeology. No `lsof` flags. No `EADDRINUSE` rage.

## Demo

```text
$ porthos
```

```text
  ██████╗  ██████╗ ██████╗ ████████╗██╗  ██╗ ██████╗ ███████╗
  ██╔══██╗██╔═══██╗██╔══██╗╚══██╔══╝██║  ██║██╔═══██╗██╔════╝
  ██████╔╝██║   ██║██████╔╝   ██║   ███████║██║   ██║███████╗
  ██╔═══╝ ██║   ██║██╔══██╗   ██║   ██╔══██║██║   ██║╚════██║
  ██║     ╚██████╔╝██║  ██║   ██║   ██║  ██║╚██████╔╝███████║
  ╚═╝      ╚═════╝ ╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝ ╚═════╝ ╚══════╝

  what's eating your ports?                                  v0.1.0

  ▸ 8 listening · 5 processes

  PORT   PROTO  BIND                    PID   PROCESS
  ─────  ─────  ─────────────────────  ─────  ──────────────
   3000  TCP    0.0.0.0:3000            8421  node.exe
   5173  TCP    127.0.0.1:5173          7712  node.exe
   5432  TCP    127.0.0.1:5432          4210  postgres.exe
   8080  TCP    [::]:8080               9930  demo.exe
   5353  UDP    0.0.0.0:5353            2812  svchost.exe

  ▸ porthos <port>  inspect    porthos kill <port>  free it
```

```text
$ porthos 3000
```

```text
  ┌─ PORT 3000 ────────────────────────────────────────────────┐
  │                                                            │
  │  SOCKETS                                                   │
  │  ▸ 0.0.0.0:3000  TCP    LISTEN                             │
  │                                                            │
  │  PROCESS                                                   │
  │  pid     8421                                              │
  │  name    node.exe                                          │
  │  path    C:\dev\my-app\node.exe                            │
  │                                                            │
  └────────────────────────────────────────────────────────────┘

  ▸ free it: porthos kill 3000
```

```text
$ porthos kill 3000 -y
```

```text
  ┌─ TARGET ──────────────────────────────────────────────┐
  │                                                        │
  │  port    3000                                          │
  │  pid     8421                                          │
  │  name    node.exe                                      │
  │                                                        │
  └────────────────────────────────────────────────────────┘
  ✓ pid 8421 (node.exe) terminated
  ✓ port 3000 is free
```

## Features

- **See everything that listens** — TCP and UDP, IPv4 and IPv6, with PID, process name and bind address.
- **Inspect a port** — `porthos 3000` gives you the sockets, owner, executable path and any live connections.
- **Free a port** — `porthos kill 3000` asks once, kills cleanly, and verifies that the port is actually free.
- **Script friendly** — `porthos list --json`, sane exit codes, and colors turn themselves off when piped.
- **Actually tiny** — zero dependencies, no async runtime, no 20 MB bundle. One ~330 KB binary.
- **Hacker minimalist UI** — neon palette, thin rules, ASCII banner. Looks great in screenshots, stays out of your way.
- **Cross-platform** — Windows (IP Helper API), Linux (`/proc`), macOS (`lsof`).
- **No admin required** (unless the target process belongs to another user or the system).

## Install

### Prebuilt binaries

Grab the file for your OS from **Releases**:

| OS | File |
| --- | --- |
| Windows x64 | `porthos-windows-x86_64.exe` |
| Linux x64 | `porthos-linux-x86_64` |
| macOS (Apple Silicon) | `porthos-macos-arm64` |
| macOS (Intel) | `porthos-macos-x86_64` |

On Linux/macOS:

```sh
chmod +x porthos-linux-x86_64
mv porthos-linux-x86_64 ~/.local/bin/porthos
```

On Windows, drop `porthos.exe` in a folder that is on your `PATH`.

> **Windows note:** the binaries are unsigned. If Windows blocks the file, it is Smart App Control / your antivirus being cautious, not a detection. You can right-click the file → *Properties* → *Unblock*, or allow it in your security tool. Building from source is always an option.

### From source

```sh
git clone https://github.com/zai14bro-lgtm/porthos
cd porthos
cargo build --release
```

The binary lands in `target/release/porthos` (`porthos.exe` on Windows).

### With `cargo install`

```sh
cargo install --git https://github.com/zai14bro-lgtm/porthos
```

## Usage

```text
porthos                  list listening TCP + UDP sockets
porthos <port>           inspect who's holding a port
porthos kill <port>      terminate whoever holds a port
porthos list --json      machine-readable output
```

### Options

| Flag | What it does |
| --- | --- |
| `-y`, `--yes` | Don't ask before killing |
| `--json` | JSON output (use with `list`) |
| `--no-color` | Disable ANSI colors (also honors `NO_COLOR`) |
| `--color` | Force ANSI colors even when piped |
| `-h`, `--help` | Show help |
| `-V`, `--version` | Show version |

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success (or port found / killed and freed) |
| `1` | Port not found, kill failed, or nothing killed |
| `2` | Bad usage (unknown command, invalid port...) |

### Examples

```sh
# What is running right now?
porthos

# Who stole port 3000?
porthos 3000

# Free it, no questions asked
porthos kill 3000 -y

# Find a process listening on a port, from a script
porthos list --json | jq '.[] | select(.port == 5432)'
```

Example JSON entry:

```json
{
  "port": 3000,
  "proto": "TCP",
  "bind": "0.0.0.0:3000",
  "pid": 8421,
  "process": "node.exe",
  "state": "LISTEN"
}
```

## How it works

- **Windows:** calls `GetExtendedTcpTable` / `GetExtendedUdpTable` from `iphlpapi.dll` (the same data `netstat -ano` uses, minus the parsing) and resolves process names with a Toolhelp32 snapshot. No external tools spawned.
- **Linux:** parses `/proc/net/{tcp,tcp6,udp,udp6}` and maps socket inodes to PIDs via `/proc/<pid>/fd`.
- **macOS:** asks `lsof -nP -FpcPn` and parses its machine-readable output.

No crates were harmed in the making of this binary: `std` only, raw FFI where needed.

## Roadmap

- [ ] `porthos watch` — live view that refreshes when ports open and close
- [ ] `porthos kill --all <process>` — kill every port a process holds
- [ ] State column in `list --all`
- [ ] `--filter` by process or protocol
- [ ] Optional `--json` for `inspect`

Ideas and PRs are welcome. If you want to add a platform, keep it dependency-free if you can.

## License

MIT
