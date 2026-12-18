mod model;
mod sys;
mod ui;

use std::process::ExitCode;
use std::time::Duration;

use model::{Entry, Proto, State};
use ui::Ui;

const VERSION: &str = "0.1.0";

#[derive(Default)]
struct Flags {
    json: bool,
    yes: bool,
    no_color: bool,
    force_color: bool,
    help: bool,
    version: bool,
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    run(raw)
}

fn run(raw: Vec<String>) -> ExitCode {
    let mut flags = Flags::default();
    let mut pos: Vec<String> = Vec::new();
    for a in &raw {
        match a.as_str() {
            "-h" | "--help" => flags.help = true,
            "-V" | "--version" => flags.version = true,
            "-y" | "--yes" => flags.yes = true,
            "--json" => flags.json = true,
            "--no-color" => flags.no_color = true,
            "--color" => flags.force_color = true,
            s if s.starts_with('-') && s != "-" => {
                eprintln!("  error: unknown option '{s}' (try: porthos --help)");
                return ExitCode::from(2);
            }
            _ => pos.push(a.clone()),
        }
    }

    let tty = sys::term_init();
    let color = if flags.no_color {
        false
    } else if flags.force_color {
        true
    } else {
        tty && std::env::var_os("NO_COLOR").is_none()
    };
    let width = sys::term_width().unwrap_or(100).clamp(48, 120);
    let ui = Ui::new(color, width);

    if flags.help || matches!(pos.first().map(String::as_str), Some("help")) {
        ui.help();
        return ExitCode::SUCCESS;
    }
    if flags.version || matches!(pos.first().map(String::as_str), Some("version")) {
        println!("porthos {VERSION}");
        return ExitCode::SUCCESS;
    }

    match pos.as_slice() {
        [] => cmd_list(&ui, &flags),
        [p] if p == "list" || p == "ls" => cmd_list(&ui, &flags),
        [cmd] if cmd == "kill" || cmd == "k" => {
            ui.usage_error("missing port — usage: porthos kill <port>");
            ExitCode::from(2)
        }
        [cmd, port] if cmd == "kill" || cmd == "k" => cmd_kill(&ui, &flags, port),
        [p] => match parse_port(p) {
            Ok(port) => cmd_inspect(&ui, port),
            Err(_) if p.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) => {
                ui.usage_error(&format!("invalid port '{p}' (expected 1-65535)"));
                ExitCode::from(2)
            }
            Err(_) => {
                ui.usage_error(&format!("unknown command '{p}'"));
                ExitCode::from(2)
            }
        },
        _ => {
            ui.usage_error("too many arguments");
            ExitCode::from(2)
        }
    }
}

fn parse_port(s: &str) -> Result<u16, ()> {
    s.parse::<u16>().ok().filter(|p| *p > 0).ok_or(())
}

fn listening(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.retain(|e| e.state == State::Listen || e.proto == Proto::Udp);
    entries.sort_by(|a, b| {
        a.port
            .cmp(&b.port)
            .then_with(|| a.proto.label().cmp(b.proto.label()))
            .then_with(|| a.addr.cmp(&b.addr))
            .then_with(|| a.pid.cmp(&b.pid))
    });
    entries
}

fn cmd_list(ui: &Ui, flags: &Flags) -> ExitCode {
    let entries = match sys::snapshot() {
        Ok(e) => listening(e),
        Err(e) => {
            ui.error_line(&e);
            return ExitCode::from(1);
        }
    };
    if flags.json {
        println!("{}", entries_json(&entries));
        return ExitCode::SUCCESS;
    }
    ui.render_list(&entries);
    ExitCode::SUCCESS
}

fn cmd_inspect(ui: &Ui, port: u16) -> ExitCode {
    let raw = match sys::snapshot() {
        Ok(e) => e,
        Err(e) => {
            ui.error_line(&e);
            return ExitCode::from(1);
        }
    };
    let mut hits: Vec<Entry> = raw.into_iter().filter(|e| e.port == port).collect();
    hits.sort_by(|a, b| {
        (a.state != State::Listen)
            .cmp(&(b.state != State::Listen))
            .then_with(|| a.proto.label().cmp(b.proto.label()))
            .then_with(|| a.addr.cmp(&b.addr))
            .then_with(|| a.pid.cmp(&b.pid))
    });
    if hits.is_empty() {
        ui.not_found(port, false);
        return ExitCode::from(1);
    }
    let mut procs: Vec<(u32, String, Option<String>)> = Vec::new();
    for e in &hits {
        if !procs.iter().any(|(p, _, _)| *p == e.pid) {
            procs.push((e.pid, e.process.clone(), sys::process_path(e.pid)));
        }
    }
    ui.render_detail(port, &hits, &procs);
    ExitCode::SUCCESS
}

fn cmd_kill(ui: &Ui, flags: &Flags, port_raw: &str) -> ExitCode {
    let port = match parse_port(port_raw) {
        Ok(p) => p,
        Err(_) => {
            ui.usage_error(&format!("invalid port '{port_raw}' (expected 1-65535)"));
            return ExitCode::from(2);
        }
    };
    let before = match sys::snapshot() {
        Ok(e) => e,
        Err(e) => {
            ui.error_line(&e);
            return ExitCode::from(1);
        }
    };

    let mut targets: Vec<(u32, String)> = Vec::new();
    for e in before
        .iter()
        .filter(|e| e.port == port && (e.state == State::Listen || e.proto == Proto::Udp))
    {
        if !targets.iter().any(|(p, _)| *p == e.pid) {
            targets.push((e.pid, e.process.clone()));
        }
    }

    if targets.is_empty() {
        ui.not_found(port, true);
        return ExitCode::from(1);
    }

    ui.kill_preview(port, &targets);
    if !flags.yes && !ui.confirm("terminate? [y/N] ›") {
        ui.cancelled();
        return ExitCode::from(1);
    }

    let mut failures = 0u32;
    let mut killed_any = false;
    for (pid, name) in &targets {
        match sys::kill(*pid) {
            Ok(()) => {
                killed_any = true;
                ui.kill_ok(*pid, name);
            }
            Err(e) => {
                failures += 1;
                ui.kill_fail(*pid, name, &e);
            }
        }
    }

    if killed_any {
        let mut freed = false;
        for _ in 0..15 {
            std::thread::sleep(Duration::from_millis(100));
            if let Ok(after) = sys::snapshot() {
                let still = after.iter().any(|e| {
                    e.port == port
                        && (e.state == State::Listen || e.proto == Proto::Udp)
                        && targets.iter().any(|(p, _)| *p == e.pid)
                });
                if !still {
                    freed = true;
                    break;
                }
            }
        }
        ui.kill_epilogue(port, freed);
    }

    if failures > 0 || !killed_any {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn entries_json(entries: &[Entry]) -> String {
    let mut out = String::from("[\n");
    for (i, e) in entries.iter().enumerate() {
        out.push_str("  {\n");
        out.push_str(&format!("    \"port\": {},\n", e.port));
        out.push_str(&format!("    \"proto\": \"{}\",\n", e.proto.label()));
        out.push_str(&format!("    \"bind\": \"{}\",\n", json_escape(&e.bind())));
        out.push_str(&format!("    \"pid\": {},\n", e.pid));
        out.push_str(&format!(
            "    \"process\": \"{}\",\n",
            json_escape(&e.process)
        ));
        out.push_str(&format!("    \"state\": \"{}\"", e.state.label()));
        if let Some(r) = &e.remote {
            out.push_str(&format!(",\n    \"remote\": \"{}\"", json_escape(r)));
        }
        out.push_str("\n  }");
        if i + 1 < entries.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push(']');
    out
}
