#![allow(dead_code)]

use std::process::Command;

use crate::model::{Entry, Proto, State};

pub fn term_init() -> bool {
    true
}

pub fn term_width() -> Option<usize> {
    None
}

pub fn snapshot() -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    out.extend(lsof(&["-nP", "-iTCP", "-sTCP:LISTEN"], Proto::Tcp, true).unwrap_or_default());
    out.extend(lsof(&["-nP", "-iUDP"], Proto::Udp, false).unwrap_or_default());
    Ok(out)
}

fn lsof(extra: &[&str], proto: Proto, listeners_only: bool) -> Result<Vec<Entry>, String> {
    let output = Command::new("lsof")
        .arg("-FpcPn")
        .args(extra)
        .output()
        .map_err(|e| format!("failed to run lsof: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut out = Vec::new();
    let mut pid: u32 = 0;
    let mut cmd = String::from("?");

    for line in text.lines() {
        let mut chars = line.chars();
        let Some(tag) = chars.next() else {
            continue;
        };
        let val: String = chars.collect();
        match tag {
            'p' => pid = val.parse().unwrap_or(0),
            'c' => cmd = val,
            'n' => {
                let local = val.split("->").next().unwrap_or(&val);
                let Some((addr, Some(port))) = split_endpoint(local) else {
                    continue;
                };
                let state = match proto {
                    Proto::Tcp if listeners_only => State::Listen,
                    Proto::Tcp => State::Established,
                    Proto::Udp => State::Other("BOUND"),
                };
                out.push(Entry {
                    proto,
                    addr,
                    port,
                    remote: None,
                    pid,
                    process: cmd.clone(),
                    state,
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

fn split_endpoint(s: &str) -> Option<(String, Option<u16>)> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix('[') {
        if let Some((addr, port)) = rest.split_once("]:") {
            return Some((addr.to_string(), port.parse().ok()));
        }
    }
    match s.rsplit_once(':') {
        Some((addr, port)) => {
            let a = if addr == "*" { "0.0.0.0" } else { addr };
            Some((a.to_string(), port.parse().ok()))
        }
        None => Some((s.to_string(), None)),
    }
}

pub fn kill(pid: u32) -> Result<(), String> {
    if pid == 0 || pid == 1 {
        return Err("refusing to kill a system process".into());
    }
    let status = Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status()
        .map_err(|e| format!("failed to run kill: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("kill failed — access denied or no such process".into())
    }
}

pub fn process_path(_pid: u32) -> Option<String> {
    None
}
