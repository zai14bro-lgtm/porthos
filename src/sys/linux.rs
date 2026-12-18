#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::net::{Ipv4Addr, Ipv6Addr};

use crate::model::{Entry, Proto, State};

pub fn term_init() -> bool {
    true
}

pub fn term_width() -> Option<usize> {
    None
}

#[link(name = "c")]
extern "C" {
    #[link_name = "kill"]
    fn c_kill(pid: i32, sig: i32) -> i32;
}

pub fn snapshot() -> Result<Vec<Entry>, String> {
    let procs = socket_processes();
    let mut out = Vec::new();
    let files: [(&str, Proto, bool); 4] = [
        ("/proc/net/tcp", Proto::Tcp, false),
        ("/proc/net/tcp6", Proto::Tcp, true),
        ("/proc/net/udp", Proto::Udp, false),
        ("/proc/net/udp6", Proto::Udp, true),
    ];

    for (path, proto, v6) in files {
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        for line in text.lines().skip(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 {
                continue;
            }
            let Some((local, port_hex)) = f[1].split_once(':') else {
                continue;
            };
            let Ok(port) = u16::from_str_radix(port_hex, 16) else {
                continue;
            };
            let addr = host(local, v6);
            let state = match proto {
                Proto::Tcp => tcp_state(f[3]),
                Proto::Udp => State::Other("BOUND"),
            };
            let inode: u64 = f[9].parse().unwrap_or(0);
            let (pid, process) = procs.get(&inode).cloned().unwrap_or((0, "?".to_string()));

            let mut remote = None;
            if proto == Proto::Tcp && state != State::Listen {
                if let Some((rhost, rport_hex)) = f[2].split_once(':') {
                    if let Ok(rport) = u16::from_str_radix(rport_hex, 16) {
                        if rport != 0 {
                            let ra = host(rhost, v6);
                            remote = Some(endpoint(&ra, rport));
                        }
                    }
                }
            }

            out.push(Entry {
                proto,
                addr,
                port,
                remote,
                pid,
                process,
                state,
            });
        }
    }
    Ok(out)
}

pub fn kill(pid: u32) -> Result<(), String> {
    if pid == 0 || pid == 1 {
        return Err("refusing to kill a system process".into());
    }
    let rc = unsafe { c_kill(pid as i32, 9) };
    if rc == 0 {
        Ok(())
    } else {
        let errno = std::io::Error::last_os_error().raw_os_error().unwrap_or(-1);
        Err(match errno {
            1 => "access denied — that process needs root".into(),
            3 => "no such process".into(),
            _ => format!("kill failed (errno {errno})"),
        })
    }
}

pub fn process_path(pid: u32) -> Option<String> {
    fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

fn endpoint(addr: &str, port: u16) -> String {
    if addr.contains(':') {
        format!("[{addr}]:{port}")
    } else {
        format!("{addr}:{port}")
    }
}

fn host(hex: &str, v6: bool) -> String {
    if v6 {
        let mut bytes = [0u8; 16];
        for i in 0..4 {
            if let Some(chunk) = hex.get(i * 8..i * 8 + 8) {
                if let Ok(v) = u32::from_str_radix(chunk, 16) {
                    bytes[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
                }
            }
        }
        Ipv6Addr::from(bytes).to_string()
    } else {
        match u32::from_str_radix(hex, 16) {
            Ok(v) => Ipv4Addr::from(v.to_le_bytes()).to_string(),
            Err(_) => "?".to_string(),
        }
    }
}

fn tcp_state(code: &str) -> State {
    match code {
        "0A" => State::Listen,
        "01" => State::Established,
        "02" => State::Other("SYN_SENT"),
        "03" => State::Other("SYN_RECV"),
        "04" => State::Other("FIN_WAIT1"),
        "05" => State::Other("FIN_WAIT2"),
        "06" => State::Other("TIME_WAIT"),
        "08" => State::Other("CLOSE_WAIT"),
        "09" => State::Other("LAST_ACK"),
        "0B" => State::Other("CLOSING"),
        _ => State::Other("CLOSED"),
    }
}

fn socket_processes() -> HashMap<u64, (u32, String)> {
    let mut map = HashMap::new();
    let Ok(proc_dir) = fs::read_dir("/proc") else {
        return map;
    };
    for entry in proc_dir.flatten() {
        let fname = entry.file_name();
        let Some(pid) = fname.to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let name = fs::read_to_string(format!("/proc/{pid}/comm"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "?".to_string());
        let Ok(fds) = fs::read_dir(format!("/proc/{pid}/fd")) else {
            continue;
        };
        for fd in fds.flatten() {
            if let Ok(link) = fs::read_link(fd.path()) {
                let s = link.to_string_lossy();
                if let Some(rest) = s.strip_prefix("socket:[").and_then(|x| x.strip_suffix(']')) {
                    if let Ok(inode) = rest.parse::<u64>() {
                        map.insert(inode, (pid, name.clone()));
                    }
                }
            }
        }
    }
    map
}
