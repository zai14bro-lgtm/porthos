#![allow(non_snake_case, dead_code)]

use std::collections::HashMap;
use std::ffi::c_void;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ptr;

use crate::model::{Entry, Proto, State};

type HANDLE = *mut c_void;
type BOOL = i32;
type DWORD = u32;
type ULONG = u32;
type PVOID = *mut c_void;

const AF_INET: u32 = 2;
const AF_INET6: u32 = 23;
const TCP_TABLE_OWNER_PID_ALL: u32 = 5;
const UDP_TABLE_OWNER_PID: u32 = 1;
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
const NO_ERROR: u32 = 0;
const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;

const STD_OUTPUT_HANDLE: u32 = 0xFFFF_FFF5;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

#[repr(C)]
#[derive(Clone, Copy)]
struct MibTcpRowOwnerPid {
    dwState: u32,
    dwLocalAddr: u32,
    dwLocalPort: u32,
    dwRemoteAddr: u32,
    dwRemotePort: u32,
    dwOwningPid: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MibTcp6RowOwnerPid {
    ucLocalAddr: [u8; 16],
    dwLocalScopeId: u32,
    dwLocalPort: u32,
    ucRemoteAddr: [u8; 16],
    dwRemoteScopeId: u32,
    dwRemotePort: u32,
    dwState: u32,
    dwOwningPid: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MibUdpRowOwnerPid {
    dwLocalAddr: u32,
    dwLocalPort: u32,
    dwOwningPid: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MibUdp6RowOwnerPid {
    ucLocalAddr: [u8; 16],
    dwLocalScopeId: u32,
    dwLocalPort: u32,
    dwOwningPid: u32,
}

#[repr(C)]
struct ProcessEntry32W {
    dwSize: u32,
    cntUsage: u32,
    th32ProcessID: u32,
    th32DefaultHeapID: usize,
    th32ModuleID: u32,
    cntThreads: u32,
    th32ParentProcessID: u32,
    pcPriClassBase: i32,
    dwFlags: u32,
    szExeFile: [u16; 260],
}

#[repr(C)]
struct Coord {
    x: i16,
    y: i16,
}

#[repr(C)]
struct SmallRect {
    left: i16,
    top: i16,
    right: i16,
    bottom: i16,
}

#[repr(C)]
struct ConsoleScreenBufferInfo {
    dwSize: Coord,
    dwCursorPosition: Coord,
    wAttributes: u16,
    srWindow: SmallRect,
    dwMaximumWindowSize: Coord,
}

#[link(name = "iphlpapi")]
extern "system" {
    fn GetExtendedTcpTable(
        pTcpTable: PVOID,
        pdwSize: *mut DWORD,
        bOrder: BOOL,
        ulAf: ULONG,
        tableClass: u32,
        reserved: ULONG,
    ) -> DWORD;
    fn GetExtendedUdpTable(
        pUdpTable: PVOID,
        pdwSize: *mut DWORD,
        bOrder: BOOL,
        ulAf: ULONG,
        tableClass: u32,
        reserved: ULONG,
    ) -> DWORD;
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> HANDLE;
    fn Process32FirstW(hSnapshot: HANDLE, lppe: *mut ProcessEntry32W) -> BOOL;
    fn Process32NextW(hSnapshot: HANDLE, lppe: *mut ProcessEntry32W) -> BOOL;
    fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: BOOL, dwProcessId: u32) -> HANDLE;
    fn TerminateProcess(hProcess: HANDLE, uExitCode: u32) -> BOOL;
    fn CloseHandle(hObject: HANDLE) -> BOOL;
    fn GetLastError() -> u32;
    fn QueryFullProcessImageNameW(
        hProcess: HANDLE,
        dwFlags: u32,
        lpExeName: *mut u16,
        lpdwSize: *mut u32,
    ) -> BOOL;
    fn SetConsoleOutputCP(wCodePageID: u32) -> BOOL;
    fn GetStdHandle(nStdHandle: DWORD) -> HANDLE;
    fn GetConsoleMode(hConsoleHandle: HANDLE, lpMode: *mut u32) -> BOOL;
    fn SetConsoleMode(hConsoleHandle: HANDLE, dwMode: u32) -> BOOL;
    fn GetConsoleScreenBufferInfo(
        hConsoleOutput: HANDLE,
        lpConsoleScreenBufferInfo: *mut ConsoleScreenBufferInfo,
    ) -> BOOL;
}

#[derive(Clone, Copy)]
enum Table {
    Tcp,
    Udp,
}

fn read_table(kind: Table, af: u32) -> Result<Vec<u64>, String> {
    unsafe {
        let call = |buf: PVOID, size: *mut DWORD| -> DWORD {
            match kind {
                Table::Tcp => {
                    GetExtendedTcpTable(buf, size, 0, af, TCP_TABLE_OWNER_PID_ALL, 0)
                }
                Table::Udp => GetExtendedUdpTable(buf, size, 0, af, UDP_TABLE_OWNER_PID, 0),
            }
        };

        let mut size: DWORD = 0;
        let mut rc = call(ptr::null_mut(), &mut size);
        if rc == NO_ERROR && size == 0 {
            return Ok(Vec::new());
        }
        if rc != ERROR_INSUFFICIENT_BUFFER && rc != NO_ERROR {
            return Err(format!("GetExtended*Table failed (error {rc})"));
        }

        for _ in 0..4 {
            let words = (size as usize + 7) / 8;
            let mut buf: Vec<u64> = vec![0; words.max(1)];
            let mut sz = size;
            rc = call(buf.as_mut_ptr() as PVOID, &mut sz);
            if rc == NO_ERROR {
                return Ok(buf);
            }
            if rc != ERROR_INSUFFICIENT_BUFFER {
                return Err(format!("GetExtended*Table failed (error {rc})"));
            }
            size = sz;
        }
        Err("GetExtended*Table kept growing".into())
    }
}

fn rows<T: Copy>(buf: &[u64]) -> Vec<T> {
    if buf.is_empty() {
        return Vec::new();
    }
    unsafe {
        let base = buf.as_ptr() as *const u8;
        let count = ptr::read_unaligned(base as *const u32) as usize;
        let row_size = std::mem::size_of::<T>();
        if 4usize.saturating_add(count.saturating_mul(row_size)) > buf.len() * 8 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count.min(4096));
        for i in 0..count {
            let p = base.add(4 + i * row_size) as *const T;
            out.push(ptr::read_unaligned(p));
        }
        out
    }
}

fn port_of(raw: u32) -> u16 {
    u16::from_be((raw & 0xFFFF) as u16)
}

fn ipv4_host(raw: u32) -> String {
    Ipv4Addr::from(u32::from_be(raw).to_ne_bytes()).to_string()
}

fn ipv6_host(bytes: [u8; 16], scope: u32) -> String {
    let a = Ipv6Addr::from(bytes).to_string();
    if scope != 0 {
        format!("{a}%{scope}")
    } else {
        a
    }
}

fn endpoint(addr: &str, port: u16) -> String {
    if addr.contains(':') {
        format!("[{addr}]:{port}")
    } else {
        format!("{addr}:{port}")
    }
}

fn tcp_state(code: u32) -> State {
    match code {
        2 => State::Listen,
        5 => State::Established,
        3 => State::Other("SYN_SENT"),
        4 => State::Other("SYN_RCVD"),
        6 => State::Other("FIN_WAIT1"),
        7 => State::Other("FIN_WAIT2"),
        8 => State::Other("CLOSE_WAIT"),
        9 => State::Other("CLOSING"),
        10 => State::Other("LAST_ACK"),
        11 => State::Other("TIME_WAIT"),
        12 => State::Other("DELETE_TCB"),
        _ => State::Other("CLOSED"),
    }
}

fn pick_name(procs: &HashMap<u32, String>, pid: u32) -> String {
    match procs.get(&pid) {
        Some(n) => n.clone(),
        None => match pid {
            0 => "System Idle Process".to_string(),
            4 => "System".to_string(),
            _ => "?".to_string(),
        },
    }
}

fn process_names() -> HashMap<u32, String> {
    let mut map = HashMap::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(0x0000_0002, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return map;
        }
        let mut pe: ProcessEntry32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe.szExeFile.iter().position(|&c| c == 0).unwrap_or(pe.szExeFile.len());
                let name = String::from_utf16_lossy(&pe.szExeFile[..len]);
                map.insert(pe.th32ProcessID, name);
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    map
}

pub fn snapshot() -> Result<Vec<Entry>, String> {
    let procs = process_names();
    let mut out = Vec::new();

    // TCP IPv4
    let buf = read_table(Table::Tcp, AF_INET)?;
    for row in rows::<MibTcpRowOwnerPid>(&buf) {
        let state = tcp_state(row.dwState);
        let addr = ipv4_host(row.dwLocalAddr);
        let remote = if state != State::Listen && row.dwRemotePort != 0 {
            Some(endpoint(&ipv4_host(row.dwRemoteAddr), port_of(row.dwRemotePort)))
        } else {
            None
        };
        out.push(Entry {
            proto: Proto::Tcp,
            addr,
            port: port_of(row.dwLocalPort),
            remote,
            pid: row.dwOwningPid,
            process: pick_name(&procs, row.dwOwningPid),
            state,
        });
    }

    // TCP IPv6
    let buf = read_table(Table::Tcp, AF_INET6)?;
    for row in rows::<MibTcp6RowOwnerPid>(&buf) {
        let state = tcp_state(row.dwState);
        let addr = ipv6_host(row.ucLocalAddr, row.dwLocalScopeId);
        let remote = if state != State::Listen && row.dwRemotePort != 0 {
            Some(endpoint(
                &ipv6_host(row.ucRemoteAddr, row.dwRemoteScopeId),
                port_of(row.dwRemotePort),
            ))
        } else {
            None
        };
        out.push(Entry {
            proto: Proto::Tcp,
            addr,
            port: port_of(row.dwLocalPort),
            remote,
            pid: row.dwOwningPid,
            process: pick_name(&procs, row.dwOwningPid),
            state,
        });
    }

    // UDP IPv4
    let buf = read_table(Table::Udp, AF_INET)?;
    for row in rows::<MibUdpRowOwnerPid>(&buf) {
        out.push(Entry {
            proto: Proto::Udp,
            addr: ipv4_host(row.dwLocalAddr),
            port: port_of(row.dwLocalPort),
            remote: None,
            pid: row.dwOwningPid,
            process: pick_name(&procs, row.dwOwningPid),
            state: State::Other("BOUND"),
        });
    }

    // UDP IPv6
    let buf = read_table(Table::Udp, AF_INET6)?;
    for row in rows::<MibUdp6RowOwnerPid>(&buf) {
        out.push(Entry {
            proto: Proto::Udp,
            addr: ipv6_host(row.ucLocalAddr, row.dwLocalScopeId),
            port: port_of(row.dwLocalPort),
            remote: None,
            pid: row.dwOwningPid,
            process: pick_name(&procs, row.dwOwningPid),
            state: State::Other("BOUND"),
        });
    }

    Ok(out)
}

pub fn kill(pid: u32) -> Result<(), String> {
    if pid == 0 || pid == 4 {
        return Err("refusing to kill a system process".into());
    }
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if h.is_null() {
            let e = GetLastError();
            return Err(match e {
                5 => "access denied — that process needs an elevated shell".into(),
                _ => format!("could not open process (error {e})"),
            });
        }
        let ok = TerminateProcess(h, 1);
        let err = if ok == 0 { Some(GetLastError()) } else { None };
        CloseHandle(h);
        match err {
            Some(e) => Err(format!("terminate failed (error {e})")),
            None => Ok(()),
        }
    }
}

pub fn process_path(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(h);
        if ok == 0 || size == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..size as usize]))
    }
}

pub fn term_init() -> bool {
    unsafe {
        SetConsoleOutputCP(65001);
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode: u32 = 0;
        if GetConsoleMode(h, &mut mode) == 0 {
            return false;
        }
        SetConsoleMode(h, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        true
    }
}

pub fn term_width() -> Option<usize> {
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut info: ConsoleScreenBufferInfo = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(h, &mut info) != 0 {
            let w = info.srWindow.right - info.srWindow.left + 1;
            if w > 20 {
                return Some(w as usize);
            }
        }
    }
    None
}
