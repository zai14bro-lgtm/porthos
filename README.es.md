<div align="center">

# porthos

**¿Qué se está comiendo tus puertos?**

Un inspector y asesino de puertos diminuto, hacker y minimalista para tu terminal.

Rust puro · un solo binario · cero dependencias · ~340 KB · **vibe coded**

[![vibe coded](https://img.shields.io/badge/vibe%20coded-yes-39FF14?style=flat-square)](https://github.com/zai14bro-lgtm/porthos) [![beta](https://img.shields.io/badge/status-beta-FFD666?style=flat-square)](https://github.com/zai14bro-lgtm/porthos) [![English](https://img.shields.io/badge/README-English-00e88c?style=flat-square)](README.md)

</div>

---

`porthos` te enseña qué está escuchando en tu máquina, de quién es y libera el puerto cuando lo necesitas.

Sin arqueología con `netstat`. Sin flags raras de `lsof`. Sin rabia por `EADDRINUSE`.

## Demo

![porthos --lang es](assets/discord-demo.png)

```text
$ porthos --lang es
```

```text
  ██████╗  ██████╗ ██████╗ ████████╗██╗  ██╗ ██████╗ ███████╗
  ██╔══██╗██╔═══██╗██╔══██╗╚══██╔══╝██║  ██║██╔═══██╗██╔════╝
  ██████╔╝██║   ██║██████╔╝   ██║   ███████║██║   ██║███████╗
  ██╔═══╝ ██║   ██║██╔══██╗   ██║   ██╔══██║██║   ██║╚════██║
  ██║     ╚██████╔╝██║  ██║   ██║   ██║  ██║╚██████╔╝███████║
  ╚═╝      ╚═════╝ ╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝ ╚═════╝ ╚══════╝

  ¿qué se está comiendo tus puertos?                                  v0.1.1

  ▸ 1 escuchando · 1 procesos

  PUERTO  PROTO  BIND        PID   PROCESO
  ──────  ─────  ─────────  ────  ───────
    3000  TCP    [::]:3000  2356  nc

  ▸ porthos <port>  inspecciona    porthos kill <port>  líbralo
```

```text
$ porthos --lang es 3000
```

```text
  ┌─ PUERTO 3000 ────────────────────────────────────────────────────────────────────────┐
  │                                                                                      │
  │  CONEXIONES                                                                          │
  │  ▸ [::]:3000  TCP    LISTEN                                                          │
  │                                                                                      │
  │  PROCESO                                                                             │
  │  pid     2356                                                                        │
  │  nombre  nc                                                                          │
  │  ruta    /bin/busybox                                                                │
  │                                                                                      │
  └──────────────────────────────────────────────────────────────────────────────────────┘

  ▸ líbralo:  porthos kill 3000
```

```text
$ porthos --lang es kill 3000 -y
```

```text
  ┌─ OBJETIVO ────────────────────────────────────────────────────────────────────────┐
  │                                                                                  │
  │  puerto  3000                                                                    │
  │  pid     2356                                                                    │
  │  nombre  nc                                                                      │
  │                                                                                  │
  └──────────────────────────────────────────────────────────────────────────────────┘
  ✓ pid 2356 (nc) terminado
  ✓ puerto 3000 está libre
```

## Características

- **Ve todo lo que escucha** — TCP y UDP, IPv4 e IPv6, con PID, nombre del proceso y dirección de escucha.
- **Inspecciona un puerto** — `porthos 3000` te da los sockets, el dueño, la ruta del ejecutable y conexiones activas.
- **Libera un puerto** — `porthos kill 3000` pregunta una vez, mata el proceso y comprueba que el puerto quedó libre de verdad.
- **Amigable con scripts** — `porthos list --json`, códigos de salida claros y colores que se apagan solos cuando pipeas.
- **En español y en inglés** — `--lang es` (o `PORTHOS_LANG=es`, o detecta `LANG=es_*`). Por defecto, inglés.
- **Diminuto de verdad** — cero dependencias, sin runtime async, sin bundles de 20 MB. Un binario de ~340 KB.
- **Interfaz hacker minimalista** — paleta neón, líneas finas, banner ASCII. Se ve brutal en capturas y no estorba.
- **Multiplataforma** — Windows (IP Helper API), Linux (`/proc`), macOS (`lsof`).
- **Sin administrador** (salvo que el proceso objetivo sea de otro usuario o del sistema).

## Instalación

### Binarios ya compilados

Descarga el archivo de tu sistema desde **Releases**:

| Sistema | Archivo |
| --- | --- |
| Windows x64 | `porthos-windows-x86_64.exe` |
| Linux x64 | `porthos-linux-x86_64` |
| macOS (Apple Silicon) | `porthos-macos-arm64` |
| macOS (Intel) | `porthos-macos-x86_64` |

En Linux/macOS:

```sh
chmod +x porthos-linux-x86_64
mv porthos-linux-x86_64 ~/.local/bin/porthos
```

En Windows, pon `porthos.exe` en una carpeta que esté en tu `PATH`.

> **Nota Alpine / musl:** el binario de Linux está compilado contra glibc. En Alpine, instala antes las librerías de compatibilidad: `apk add gcompat libgcc`.

> **Nota Windows:** los binarios no están firmados. Si Windows los bloquea, es Smart App Control / tu antivirus siendo precavido, no una detección. Puedes clic derecho → *Propiedades* → *Desbloquear*, o permitirlo en tu antivirus. Compilar desde el código siempre es una opción.

### Desde el código

```sh
git clone https://github.com/zai14bro-lgtm/porthos
cd porthos
cargo build --release
```

El binario queda en `target/release/porthos` (`porthos.exe` en Windows).

### Con `cargo install`

```sh
cargo install --git https://github.com/zai14bro-lgtm/porthos
```

## Uso

```text
porthos                     lista sockets TCP + UDP escuchando
porthos <puerto>            inspecciona quién tiene un puerto
porthos kill <puerto>       termina al proceso que tiene un puerto
porthos list --json         salida legible por máquina
```

### Idioma

```sh
porthos --lang es           interfaz en español
porthos --lang en           interfaz en inglés (por defecto)
PORTHOS_LANG=es porthos     también por variable de entorno
LANG=es_ES.UTF-8 porthos    o dejando que lo detecte solo
```

### Opciones

| Opción | Qué hace |
| --- | --- |
| `-y`, `--yes` | No pregunta antes de matar |
| `--json` | Salida JSON (usar con `list`) |
| `--no-color` | Desactiva colores ANSI (también respeta `NO_COLOR`) |
| `--color` | Fuerza colores ANSI aunque estés pipeando |
| `--lang <en\|es>` | Idioma de la interfaz (`-l` como atajo) |
| `-h`, `--help` | Muestra la ayuda |
| `-V`, `--version` | Muestra la versión |

### Códigos de salida

| Código | Significado |
| --- | --- |
| `0` | Todo bien (puerto encontrado / matado y liberado) |
| `1` | Puerto no encontrado, fallo al matar o no se mató nada |
| `2` | Uso incorrecto (comando desconocido, puerto inválido...) |

### Ejemplos

```sh
# ¿Qué está corriendo ahora mismo?
porthos

# ¿Quién me robó el puerto 3000? (en español)
porthos --lang es 3000

# Líbralo sin preguntas
porthos kill 3000 -y

# Buscar un proceso por puerto desde un script
porthos list --json | jq '.[] | select(.port == 5432)'
```

Ejemplo de entrada JSON:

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

## Cómo funciona

- **Windows:** llama a `GetExtendedTcpTable` / `GetExtendedUdpTable` de `iphlpapi.dll` (los mismos datos que usa `netstat -ano`, sin parsear texto) y resuelve nombres de proceso con una instantánea Toolhelp32. No lanza procesos externos.
- **Linux:** parsea `/proc/net/{tcp,tcp6,udp,udp6}` y relaciona los inodos de los sockets con PIDs vía `/proc/<pid>/fd`.
- **macOS:** usa `lsof -nP -FpcPn` y parsea su salida legible por máquina.

Ningún crate salió herido: solo `std` y FFI cruda donde hace falta.

## Roadmap

- [ ] `porthos watch` — vista en vivo que se refresca cuando abren y cierran puertos
- [ ] `porthos kill --all <proceso>` — matar todos los puertos de un proceso
- [ ] Columna de estado en `list --all`
- [ ] `--filter` por proceso o protocolo
- [ ] `--json` opcional para `inspeccionar`
- [x] Español (`--lang es`) e inglés (`--lang en`)

Las ideas y PRs son bienvenidos. Si quieres añadir una plataforma, que sea sin dependencias a ser posible.

## Licencia

MIT
