use std::collections::BTreeSet;
use std::io::{BufRead, Write};

use crate::i18n::{Lang, Strings};
use crate::model::{Entry, Proto, State};
use crate::VERSION;

type Rgb = (u8, u8, u8);

const NEON: Rgb = (57, 255, 20);
const GREEN: Rgb = (0, 232, 140);
const PALE: Rgb = (205, 255, 220);
const DIM: Rgb = (92, 138, 112);
const GRID: Rgb = (38, 68, 54);
const CYAN: Rgb = (94, 234, 212);
const YELLOW: Rgb = (255, 214, 102);
const RED: Rgb = (255, 92, 112);
const WHITE: Rgb = (236, 255, 242);

const LOGO: [&str; 6] = [
    "██████╗  ██████╗ ██████╗ ████████╗██╗  ██╗ ██████╗ ███████╗",
    "██╔══██╗██╔═══██╗██╔══██╗╚══██╔══╝██║  ██║██╔═══██╗██╔════╝",
    "██████╔╝██║   ██║██████╔╝   ██║   ███████║██║   ██║███████╗",
    "██╔═══╝ ██║   ██║██╔══██╗   ██║   ██╔══██║██║   ██║╚════██║",
    "██║     ╚██████╔╝██║  ██║   ██║   ██║  ██║╚██████╔╝███████║",
    "╚═╝      ╚═════╝ ╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝ ╚═════╝ ╚══════╝",
];

pub struct Ui {
    color: bool,
    width: usize,
    s: &'static Strings,
}

impl Ui {
    pub fn new(color: bool, width: usize, lang: Lang) -> Self {
        Self {
            color,
            width,
            s: lang.strings(),
        }
    }

    fn paint(&self, s: &str, rgb: Rgb, bold: bool) -> String {
        if !self.color || s.is_empty() {
            return s.to_string();
        }
        let (r, g, b) = rgb;
        if bold {
            format!("\x1b[1;38;2;{r};{g};{b}m{s}\x1b[0m")
        } else {
            format!("\x1b[38;2;{r};{g};{b}m{s}\x1b[0m")
        }
    }

    pub fn error_line(&self, msg: &str) {
        eprintln!("  {} {}", self.paint("✗", RED, true), self.paint(msg, RED, false));
    }

    pub fn invalid_port_error(&self, raw: &str) -> String {
        format!(
            "{} '{}' ({})",
            self.s.err_invalid_port, raw, self.s.err_port_range
        )
    }

    pub fn usage_error(&self, msg: &str) {
        eprintln!(
            "  {} {}",
            self.paint("✗", RED, true),
            self.paint(msg, PALE, false)
        );
        eprintln!("  {}", self.paint(self.s.try_help, DIM, false));
    }

    pub fn not_found(&self, port: u16, for_kill: bool) {
        println!();
        if for_kill {
            println!(
                "  {} {} {}",
                self.paint("✗", RED, true),
                self.paint(self.s.not_found_kill, PALE, false),
                self.paint(&port.to_string(), NEON, true)
            );
        } else {
            println!(
                "  {} {} {}",
                self.paint("✗", YELLOW, true),
                self.paint(self.s.not_found_inspect, PALE, false),
                self.paint(&port.to_string(), NEON, true)
            );
            println!("  {}", self.paint(self.s.not_found_sub, DIM, false));
        }
    }

    fn banner(&self) {
        if self.width >= 72 {
            let last = (LOGO.len() - 1) as f32;
            for (i, line) in LOGO.iter().enumerate() {
                let t = i as f32 / last;
                let rgb = lerp(NEON, (0, 190, 132), t);
                println!("  {}", self.paint(line, rgb, true));
            }
        } else {
            println!("  {}", self.paint("PORTHOS", NEON, true));
        }
        println!();
        let tag = self.s.tagline;
        let ver = format!("v{VERSION}");
        let pad = self
            .width
            .saturating_sub(2 + tag.chars().count() + 2 + ver.len() + 2)
            .max(2);
        println!(
            "  {}{}{}",
            self.paint(tag, PALE, true),
            " ".repeat(pad),
            self.paint(&ver, DIM, false)
        );
    }

    pub fn render_list(&self, entries: &[Entry]) {
        self.banner();
        println!();

        if entries.is_empty() {
            println!("  {}", self.paint(self.s.empty_list, DIM, false));
            println!();
            self.footer();
            return;
        }

        let procs: BTreeSet<u32> = entries.iter().map(|e| e.pid).collect();
        println!(
            "  {} {} {} {} {} {}",
            self.paint("▸", NEON, true),
            self.paint(&entries.len().to_string(), PALE, true),
            self.paint(self.s.listening, DIM, false),
            self.paint("·", GRID, true),
            self.paint(&procs.len().to_string(), PALE, true),
            self.paint(self.s.processes, DIM, false)
        );
        println!();

        let h_port = self.s.col_port.chars().count();
        let h_proto = self.s.col_proto.chars().count();
        let h_pid = self.s.col_pid.chars().count();
        let h_proc = self.s.col_process.chars().count();

        let w_port = entries
            .iter()
            .map(|e| e.port.to_string().len())
            .max()
            .unwrap_or(4)
            .max(h_port);
        let w_proto = h_proto.max(5);
        let w_pid = entries
            .iter()
            .map(|e| e.pid.to_string().len())
            .max()
            .unwrap_or(3)
            .max(h_pid)
            .max(3);

        let mut w_bind = entries
            .iter()
            .map(|e| e.bind().chars().count())
            .max()
            .unwrap_or(4)
            .max(4);
        let fixed = 2 + w_port + 2 + w_proto + 2 + 2 + w_pid + 2;
        let min_proc = 12usize;
        if fixed + w_bind + min_proc > self.width {
            w_bind = self.width.saturating_sub(fixed + min_proc).max(10);
        }
        let max_proc = entries
            .iter()
            .map(|e| e.process.chars().count())
            .max()
            .unwrap_or(7)
            .max(h_proc)
            .max(8)
            .min(32);
        let avail_proc = self.width.saturating_sub(fixed + w_bind);
        let w_proc = max_proc.min(avail_proc).max(h_proc).max(8);

        let cell_right = |s: &str, w: usize, rgb: Rgb, bold: bool| -> String {
            let pad = w.saturating_sub(s.chars().count());
            format!("{}{}", " ".repeat(pad), self.paint(s, rgb, bold))
        };
        let cell_left = |s: &str, w: usize, rgb: Rgb, bold: bool| -> String {
            let t = fit(s, w);
            let pad = w.saturating_sub(t.chars().count());
            format!("{}{}", self.paint(&t, rgb, bold), " ".repeat(pad))
        };

        println!(
            "  {}  {}  {}  {}  {}",
            cell_right(self.s.col_port, w_port, GREEN, true),
            cell_left(self.s.col_proto, w_proto, GREEN, true),
            cell_left(self.s.col_bind, w_bind, GREEN, true),
            cell_right(self.s.col_pid, w_pid, GREEN, true),
            cell_left(self.s.col_process, w_proc, GREEN, true)
        );
        let rule = format!(
            "  {}  {}  {}  {}  {}",
            "─".repeat(w_port),
            "─".repeat(w_proto),
            "─".repeat(w_bind),
            "─".repeat(w_pid),
            "─".repeat(w_proc)
        );
        println!("{}", self.paint(&rule, GRID, false));

        for e in entries {
            let proto_rgb = if e.proto == Proto::Tcp { GREEN } else { CYAN };
            let pid_rgb = if e.pid == 0 || e.pid == 4 { DIM } else { PALE };
            let bind = e.bind();
            let pid_s = e.pid.to_string();
            println!(
                "  {}  {}  {}  {}  {}",
                cell_right(&e.port.to_string(), w_port, NEON, true),
                cell_left(e.proto.label(), w_proto, proto_rgb, true),
                cell_left(&bind, w_bind, PALE, false),
                cell_right(&pid_s, w_pid, pid_rgb, false),
                cell_left(&e.process, w_proc, WHITE, false)
            );
        }

        self.footer();
    }

    fn footer(&self) {
        println!();
        println!(
            "  {} {}  {}    {}  {}",
            self.paint("▸", NEON, true),
            self.paint("porthos <port>", GREEN, true),
            self.paint(self.s.footer_inspect, DIM, false),
            self.paint("porthos kill <port>", GREEN, true),
            self.paint(self.s.footer_free, DIM, false)
        );
    }

    pub fn render_detail(
        &self,
        port: u16,
        hits: &[Entry],
        procs: &[(u32, String, Option<String>)],
    ) {
        let bw = self.width.saturating_sub(4).clamp(54, 88);
        let inner = bw - 2;
        let side = self.paint("│", GRID, false);
        let line = |plain_len: usize, content: &str| -> String {
            let pad = inner.saturating_sub(3 + plain_len);
            format!("  {side}  {content}{} {side}", " ".repeat(pad))
        };
        let blank = format!("  {side}{}{side}", " ".repeat(inner));

        let title = format!(" {} {port} ", self.s.col_port);
        let dash = bw.saturating_sub(3 + title.chars().count());
        println!(
            "  {}{}{}{}",
            self.paint("┌─", GRID, false),
            self.paint(&title, NEON, true),
            self.paint(&"─".repeat(dash), GRID, false),
            self.paint("┐", GRID, false)
        );
        println!("{blank}");

        let sec = self.paint(self.s.sockets, GREEN, true);
        println!("{}", line(self.s.sockets.chars().count(), &sec));

        let bind_w = hits
            .iter()
            .map(|e| e.bind().chars().count())
            .max()
            .unwrap_or(5)
            .min(26);
        let max_val = inner.saturating_sub(2 + 7 + 1 + 1).max(16);

        for e in hits {
            let bind = fit(&e.bind(), bind_w);
            let proto_rgb = if e.proto == Proto::Tcp { GREEN } else { CYAN };
            let state_rgb = match e.state {
                State::Listen => NEON,
                State::Established => CYAN,
                State::Other(_) => YELLOW,
            };
            let mut plain = 2 + bind_w + 2 + 5 + 2 + 11;
            let mut s = format!(
                "{} {}  {}  {}",
                self.paint("▸", NEON, true),
                self.paint(&pad_right(&bind, bind_w), PALE, true),
                self.paint(&pad_right(e.proto.label(), 5), proto_rgb, true),
                self.paint(&pad_right(e.state.label(), 11), state_rgb, false)
            );
            if let Some(r) = &e.remote {
                let r = fit(r, max_val);
                plain += 4 + r.chars().count();
                s.push_str(&format!(
                    "  {} {}",
                    self.paint("→", DIM, false),
                    self.paint(&r, DIM, false)
                ));
            }
            println!("{}", line(plain, &s));
        }

        println!("{blank}");
        let sec = self.paint(self.s.process_section, GREEN, true);
        println!("{}", line(self.s.process_section.chars().count(), &sec));

        for (i, (pid, name, path)) in procs.iter().enumerate() {
            if i > 0 {
                println!("{blank}");
            }
            let lbl = |l: &str| self.paint(&pad_right(l, 7), DIM, false);
            let pid_s = pid.to_string();
            let pid_v = self.paint(&pid_s, PALE, true);
            println!(
                "{}",
                line(
                    7 + 1 + pid_s.chars().count(),
                    &format!("{} {}", lbl(self.s.lbl_pid), pid_v)
                )
            );

            let name_f = fit(name, max_val);
            let name_v = self.paint(&name_f, PALE, false);
            println!(
                "{}",
                line(
                    7 + 1 + name_f.chars().count(),
                    &format!("{} {}", lbl(self.s.lbl_name), name_v)
                )
            );

            if let Some(p) = path {
                let pf = fit(p, max_val);
                let pv = self.paint(&pf, DIM, false);
                println!(
                    "{}",
                    line(
                        7 + 1 + pf.chars().count(),
                        &format!("{} {}", lbl(self.s.lbl_path), pv)
                    )
                );
            }
        }

        println!("{blank}");
        println!(
            "  {}{}{}",
            self.paint("└", GRID, false),
            self.paint(&"─".repeat(bw - 2), GRID, false),
            self.paint("┘", GRID, false)
        );
        println!();
        println!(
            "  {} {}  {}",
            self.paint("▸", NEON, true),
            self.paint(self.s.free_it, DIM, false),
            self.paint(&format!("porthos kill {port}"), GREEN, true)
        );
    }

    pub fn kill_preview(&self, port: u16, targets: &[(u32, String)]) {
        let bw = self.width.saturating_sub(4).clamp(50, 68);
        let inner = bw - 2;
        let side = self.paint("│", GRID, false);
        let line = |plain_len: usize, content: &str| -> String {
            let pad = inner.saturating_sub(3 + plain_len);
            format!("  {side}  {content}{} {side}", " ".repeat(pad))
        };
        let blank = format!("  {side}{}{side}", " ".repeat(inner));
        let max_val = inner.saturating_sub(2 + 7 + 1 + 1).max(16);

        let title = self.s.target_title;
        let dash = bw.saturating_sub(3 + title.chars().count());
        println!(
            "  {}{}{}{}",
            self.paint("┌─", GRID, false),
            self.paint(title, RED, true),
            self.paint(&"─".repeat(dash), GRID, false),
            self.paint("┐", GRID, false)
        );
        println!("{blank}");

        for (i, (pid, name)) in targets.iter().enumerate() {
            if i > 0 {
                println!("{blank}");
            }
            let lbl = |l: &str| self.paint(&pad_right(l, 7), DIM, false);
            let port_s = port.to_string();
            println!(
                "{}",
                line(
                    7 + 1 + port_s.chars().count(),
                    &format!("{} {}", lbl(self.s.lbl_port), self.paint(&port_s, NEON, true))
                )
            );
            let pid_s = pid.to_string();
            println!(
                "{}",
                line(
                    7 + 1 + pid_s.chars().count(),
                    &format!("{} {}", lbl(self.s.lbl_pid), self.paint(&pid_s, PALE, true))
                )
            );
            let name_f = fit(name, max_val);
            println!(
                "{}",
                line(
                    7 + 1 + name_f.chars().count(),
                    &format!("{} {}", lbl(self.s.lbl_name), self.paint(&name_f, PALE, false))
                )
            );
        }

        println!("{blank}");
        println!(
            "  {}{}{}",
            self.paint("└", GRID, false),
            self.paint(&"─".repeat(bw - 2), GRID, false),
            self.paint("┘", GRID, false)
        );
    }

    pub fn confirm(&self) -> bool {
        print!(
            "  {} {} ",
            self.paint("?", NEON, true),
            self.paint(self.s.confirm_prompt, PALE, false)
        );
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            Ok(0) | Err(_) => false,
            Ok(_) => matches!(
                line.trim().to_lowercase().as_str(),
                "y" | "yes" | "s" | "si" | "sí"
            ),
        }
    }

    pub fn cancelled(&self) {
        println!(
            "  {} {}",
            self.paint("✗", RED, true),
            self.paint(self.s.aborted, DIM, false)
        );
    }

    pub fn kill_ok(&self, pid: u32, name: &str) {
        println!(
            "  {} pid {} ({}) {}",
            self.paint("✓", NEON, true),
            self.paint(&pid.to_string(), PALE, true),
            self.paint(name, PALE, false),
            self.paint(self.s.terminated, DIM, false)
        );
    }

    pub fn kill_fail(&self, pid: u32, name: &str, err: &str) {
        println!(
            "  {} pid {} ({}): {}",
            self.paint("✗", RED, true),
            self.paint(&pid.to_string(), PALE, true),
            self.paint(name, PALE, false),
            self.paint(err, RED, false)
        );
    }

    pub fn kill_epilogue(&self, port: u16, freed: bool) {
        if freed {
            println!(
                "  {} {} {} {}",
                self.paint("✓", NEON, true),
                self.paint(self.s.lbl_port, DIM, false),
                self.paint(&port.to_string(), NEON, true),
                self.paint(self.s.is_free, DIM, false)
            );
        } else {
            println!(
                "  {} {} {} {}",
                self.paint("!", YELLOW, true),
                self.paint(self.s.lbl_port, DIM, false),
                self.paint(&port.to_string(), YELLOW, true),
                self.paint(self.s.still_busy, DIM, false)
            );
        }
    }

    pub fn help(&self) {
        println!(
            "  {} {}  {}",
            self.paint("porthos", NEON, true),
            self.paint(&format!("v{VERSION}"), DIM, false),
            self.paint(self.s.help_title, PALE, false)
        );

        let section = |t: &str| {
            println!();
            println!("  {}", self.paint(t, GREEN, true));
        };
        let cmd = |c: &str, d: &str| {
            println!(
                "    {}  {}",
                self.paint(&pad_right(c, 22), NEON, true),
                self.paint(d, PALE, false)
            );
        };
        let opt = |c: &str, d: &str| {
            println!(
                "    {}  {}",
                self.paint(&pad_right(c, 22), GREEN, true),
                self.paint(d, DIM, false)
            );
        };

        section(self.s.help_usage);
        for &(c, d) in self.s.usage {
            cmd(c, d);
        }

        section(self.s.help_options);
        for &(c, d) in self.s.options {
            opt(c, d);
        }

        section(self.s.help_examples);
        for &(c, d) in self.s.examples {
            cmd(c, d);
        }
        println!();
    }
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

fn fit(s: &str, width: usize) -> String {
    let count = s.chars().count();
    if count <= width {
        return s.to_string();
    }
    if width == 0 {
        return String::new();
    }
    if width == 1 {
        return "…".to_string();
    }
    let mut t: String = s.chars().take(width - 1).collect();
    t.push('…');
    t
}

fn pad_right(s: &str, width: usize) -> String {
    let count = s.chars().count();
    if count >= width {
        return s.to_string();
    }
    format!("{}{}", s, " ".repeat(width - count))
}
