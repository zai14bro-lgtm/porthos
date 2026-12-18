#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proto {
    Tcp,
    Udp,
}

impl Proto {
    pub fn label(self) -> &'static str {
        match self {
            Proto::Tcp => "TCP",
            Proto::Udp => "UDP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Listen,
    Established,
    Other(&'static str),
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Listen => "LISTEN",
            State::Established => "ESTABLISHED",
            State::Other(s) => s,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub proto: Proto,
    pub addr: String,
    pub port: u16,
    pub remote: Option<String>,
    pub pid: u32,
    pub process: String,
    pub state: State,
}

impl Entry {
    pub fn bind(&self) -> String {
        if self.addr.contains(':') {
            format!("[{}]:{}", self.addr, self.port)
        } else {
            format!("{}:{}", self.addr, self.port)
        }
    }
}
