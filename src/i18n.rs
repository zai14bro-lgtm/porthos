#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

pub struct Strings {
    pub tagline: &'static str,
    pub empty_list: &'static str,
    pub listening: &'static str,
    pub processes: &'static str,
    pub col_port: &'static str,
    pub col_proto: &'static str,
    pub col_bind: &'static str,
    pub col_pid: &'static str,
    pub col_process: &'static str,
    pub footer_inspect: &'static str,
    pub footer_free: &'static str,
    pub sockets: &'static str,
    pub process_section: &'static str,
    pub lbl_pid: &'static str,
    pub lbl_name: &'static str,
    pub lbl_path: &'static str,
    pub free_it: &'static str,
    pub target_title: &'static str,
    pub lbl_port: &'static str,
    pub confirm_prompt: &'static str,
    pub aborted: &'static str,
    pub terminated: &'static str,
    pub is_free: &'static str,
    pub still_busy: &'static str,
    pub try_help: &'static str,
    pub not_found_kill: &'static str,
    pub not_found_inspect: &'static str,
    pub not_found_sub: &'static str,
    pub err_unknown_option: &'static str,
    pub err_unknown_command: &'static str,
    pub err_invalid_port: &'static str,
    pub err_port_range: &'static str,
    pub err_missing_port: &'static str,
    pub err_too_many: &'static str,
    pub err_bad_lang: &'static str,
    pub help_title: &'static str,
    pub help_usage: &'static str,
    pub help_options: &'static str,
    pub help_examples: &'static str,
    pub usage: &'static [(&'static str, &'static str)],
    pub options: &'static [(&'static str, &'static str)],
    pub examples: &'static [(&'static str, &'static str)],
}

pub static EN: Strings = Strings {
    tagline: "what's eating your ports?",
    empty_list: "no ports listening. either you're safe, or nothing's running.",
    listening: "listening",
    processes: "processes",
    col_port: "PORT",
    col_proto: "PROTO",
    col_bind: "BIND",
    col_pid: "PID",
    col_process: "PROCESS",
    footer_inspect: "inspect",
    footer_free: "free it",
    sockets: "SOCKETS",
    process_section: "PROCESS",
    lbl_pid: "pid",
    lbl_name: "name",
    lbl_path: "path",
    free_it: "free it:",
    target_title: " TARGET ",
    lbl_port: "port",
    confirm_prompt: "terminate? [y/N] ›",
    aborted: "aborted — nothing was killed",
    terminated: "terminated",
    is_free: "is free",
    still_busy: "still looks busy",
    try_help: "try: porthos --help",
    not_found_kill: "nothing is listening on port",
    not_found_inspect: "nothing is camping on port",
    not_found_sub: "it's free. suspiciously free.",
    err_unknown_option: "unknown option",
    err_unknown_command: "unknown command",
    err_invalid_port: "invalid port",
    err_port_range: "expected 1-65535",
    err_missing_port: "missing port — usage: porthos kill <port>",
    err_too_many: "too many arguments",
    err_bad_lang: "unsupported language (use: en, es)",
    help_title: "— what's eating your ports?",
    help_usage: "USAGE",
    help_options: "OPTIONS",
    help_examples: "EXAMPLES",
    usage: &[
        ("porthos", "list listening TCP + UDP sockets"),
        ("porthos <port>", "inspect who's holding a port"),
        ("porthos kill <port>", "terminate whoever holds a port"),
    ],
    options: &[
        ("-y, --yes", "don't ask before killing"),
        ("--json", "machine-readable output (with list)"),
        ("--no-color", "disable ANSI colors (also honors NO_COLOR)"),
        ("--color", "force ANSI colors"),
        ("--lang <en|es>", "interface language (default: en)"),
        ("-h, --help", "show this help"),
        ("-V, --version", "show version"),
    ],
    examples: &[
        ("porthos", "what's on my ports?"),
        ("porthos 3000", "who's holding 3000?"),
        ("porthos kill 3000 -y", "free port 3000, no questions"),
        ("porthos list --json", "pipe it into jq"),
        ("porthos --lang es", "habla español"),
    ],
};

pub static ES: Strings = Strings {
    tagline: "¿qué se está comiendo tus puertos?",
    empty_list: "no hay puertos escuchando. o estás a salvo, o no hay nada corriendo.",
    listening: "escuchando",
    processes: "procesos",
    col_port: "PUERTO",
    col_proto: "PROTO",
    col_bind: "BIND",
    col_pid: "PID",
    col_process: "PROCESO",
    footer_inspect: "inspecciona",
    footer_free: "líbralo",
    sockets: "CONEXIONES",
    process_section: "PROCESO",
    lbl_pid: "pid",
    lbl_name: "nombre",
    lbl_path: "ruta",
    free_it: "líbralo:",
    target_title: " OBJETIVO ",
    lbl_port: "puerto",
    confirm_prompt: "¿terminar? [s/N] ›",
    aborted: "cancelado — no se mató nada",
    terminated: "terminado",
    is_free: "está libre",
    still_busy: "sigue ocupado",
    try_help: "prueba: porthos --help",
    not_found_kill: "no hay nada escuchando en el puerto",
    not_found_inspect: "no hay nada acampando en el puerto",
    not_found_sub: "está libre. sospechosamente libre.",
    err_unknown_option: "opción desconocida",
    err_unknown_command: "comando desconocido",
    err_invalid_port: "puerto inválido",
    err_port_range: "se esperaba 1-65535",
    err_missing_port: "falta el puerto — uso: porthos kill <puerto>",
    err_too_many: "demasiados argumentos",
    err_bad_lang: "idioma no soportado (usa: en, es)",
    help_title: "— ¿qué se está comiendo tus puertos?",
    help_usage: "USO",
    help_options: "OPCIONES",
    help_examples: "EJEMPLOS",
    usage: &[
        ("porthos", "lista sockets TCP + UDP escuchando"),
        ("porthos <puerto>", "inspecciona quién tiene un puerto"),
        ("porthos kill <puerto>", "termina al proceso que tiene un puerto"),
    ],
    options: &[
        ("-y, --yes", "no preguntar antes de matar"),
        ("--json", "salida legible por máquina (con list)"),
        ("--no-color", "desactiva colores ANSI (también respeta NO_COLOR)"),
        ("--color", "fuerza colores ANSI"),
        ("--lang <en|es>", "idioma de la interfaz (por defecto: en)"),
        ("-h, --help", "muestra esta ayuda"),
        ("-V, --version", "muestra la versión"),
    ],
    examples: &[
        ("porthos --lang es", "lo que hay en tus puertos"),
        ("porthos 3000", "¿quién tiene el 3000?"),
        ("porthos kill 3000 -y", "libera el 3000 sin preguntar"),
        ("porthos list --json", "pásalo a jq"),
        ("porthos --lang en", "switch back to English"),
    ],
};

impl Lang {
    pub fn parse(raw: &str) -> Option<Lang> {
        let s = raw.trim().to_ascii_lowercase();
        let base = s
            .split(|c| c == '-' || c == '_' || c == '.')
            .next()
            .unwrap_or("");
        match base {
            "en" | "english" | "ingles" | "inglés" => Some(Lang::En),
            "es" | "spanish" | "espanol" | "español" | "castellano" => Some(Lang::Es),
            _ => None,
        }
    }

    pub fn from_env() -> Lang {
        for key in ["PORTHOS_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(v) = std::env::var(key) {
                if let Some(l) = Lang::parse(&v) {
                    return l;
                }
            }
        }
        Lang::En
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &EN,
            Lang::Es => &ES,
        }
    }
}
