use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::str::FromStr;

use termcolor::{Ansi, Color, ColorSpec, HyperlinkSpec, WriteColor};

#[derive(Debug)]
pub(super) struct Palette {
    pub(super) path: ColorSpec,
    pub(super) line: ColorSpec,
    pub(super) column: ColorSpec,
    pub(super) matched: ColorSpec,
    pub(super) highlight: ColorSpec,
}

impl Default for Palette {
    fn default() -> Self {
        let mut path = ColorSpec::new();
        if !cfg!(windows) {
            path.set_fg(Some(Color::Magenta));
        } else {
            path.set_fg(Some(Color::Cyan));
        }
        let mut line = ColorSpec::new();
        line.set_fg(Some(Color::Green));
        let mut matched = ColorSpec::new();
        matched.set_fg(Some(Color::Red)).set_bold(true);
        Self { path, line, column: ColorSpec::new(), matched, highlight: ColorSpec::new() }
    }
}

impl Palette {
    pub(super) fn apply(&mut self, value: &str) -> Result<(), String> {
        let invalid = || {
            format!(
            "invalid color spec format: '{value}'. Valid format is '(path|line|column|match|highlight):(fg|bg|style):(value)'."
        )
        };
        let mut fields = value.splitn(3, ':');
        let (Some(target), Some(attribute)) = (fields.next(), fields.next()) else {
            return Err(invalid());
        };
        let spec = match target {
            "path" => &mut self.path,
            "line" => &mut self.line,
            "column" => &mut self.column,
            "match" => &mut self.matched,
            "highlight" => &mut self.highlight,
            _ => return Err(format!("unrecognized output type '{target}'. Choose from: path, line, column, match, highlight.")),
        };
        let setting = fields.next();
        if attribute == "none" && setting.is_none() {
            spec.clear();
            return Ok(());
        }
        let setting = setting.ok_or_else(invalid)?;
        let color = || setting.parse::<Color>().map_err(|error| error.to_string());
        match attribute {
            "fg" => spec.set_fg(Some(color()?)),
            "bg" => spec.set_bg(Some(color()?)),
            "style" => match setting {
                "bold" | "nobold" => spec.set_bold(setting == "bold"),
                "intense" | "nointense" => spec.set_intense(setting == "intense"),
                "underline" | "nounderline" => spec.set_underline(setting == "underline"),
                "italic" | "noitalic" => spec.set_italic(setting == "italic"),
                _ => return Err(format!("unrecognized style attribute '{setting}'. Choose from: nobold, bold, nointense, intense, nounderline, underline, noitalic, italic.")),
            },
            _ => return Err(format!("unrecognized spec type '{attribute}'. Choose from: fg, bg, style, none.")),
        };
        Ok(())
    }
}

pub(super) fn paint(
    out: &mut impl Write,
    enabled: bool,
    spec: &ColorSpec,
    bytes: &[u8],
) -> io::Result<()> {
    if !enabled || bytes.is_empty() {
        return out.write_all(bytes);
    }
    let mut out = Ansi::new(out);
    out.set_color(spec)?;
    out.write_all(bytes)?;
    out.reset()
}

pub(super) fn paint_number(
    out: &mut impl Write,
    enabled: bool,
    spec: &ColorSpec,
    number: u64,
) -> io::Result<()> {
    if !enabled {
        return write!(out, "{number}");
    }
    let mut out = Ansi::new(out);
    out.set_color(spec)?;
    write!(out, "{number}")?;
    out.reset()
}

pub(super) fn set_color(out: &mut impl Write, spec: &ColorSpec) -> io::Result<()> {
    Ansi::new(out).set_color(spec)
}

pub(super) fn reset_color(out: &mut impl Write) -> io::Result<()> {
    Ansi::new(out).reset()
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) enum Diagnostics {
    #[default]
    Off,
    Debug,
    Trace,
}

impl Diagnostics {
    pub(super) fn enable(self) {
        let level = match self {
            Self::Off => return,
            Self::Debug => log::LevelFilter::Debug,
            Self::Trace => log::LevelFilter::Trace,
        };
        if log::set_logger(&SearchLogger).is_ok() {
            log::set_max_level(level);
        }
    }
}

struct SearchLogger;

impl log::Log for SearchLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            eprintln!(
                "rg: {}|{}| {}: {}",
                record.level(),
                record.target(),
                record.line().unwrap_or(0),
                record.args()
            );
        }
    }

    fn flush(&self) {}
}

#[derive(Debug)]
enum Part {
    Text(String),
    Path,
    Host,
    Line,
    Column,
    Wsl,
}

#[derive(Debug, Default)]
pub(super) struct Hyperlink {
    parts: Vec<Part>,
    host: String,
    wsl: String,
}

impl FromStr for Hyperlink {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        // Alias values are part of the ripgrep 16.0.0 command contract.
        let mut text = match value {
            "none" | "" => return Ok(Self::default()),
            "default" if cfg!(windows) => "file://{path}",
            "default" | "file" => "file://{host}{path}",
            "cursor" => "cursor://file{path}:{line}:{column}",
            "grep+" => "grep+://{path}:{line}",
            "kitty" => "file://{host}{path}#{line}",
            "macvim" => "mvim://open?url=file://{path}&line={line}&column={column}",
            "textmate" => "txmt://open?url=file://{path}&line={line}&column={column}",
            "vscode" => "vscode://file{path}:{line}:{column}",
            "vscode-insiders" => "vscode-insiders://file{path}:{line}:{column}",
            "vscodium" => "vscodium://file{path}:{line}:{column}",
            "zed" => "zed://file{path}:{line}:{column}",
            _ => value,
        };
        if text.chars().any(char::is_control) {
            return Err("hyperlink format contains a control character".into());
        }
        let mut parts = Vec::new();
        let mut literal = String::new();
        while let Some(index) = text.find(['{', '}']) {
            literal.push_str(&text[..index]);
            let tail = &text[index..];
            if tail.starts_with("{{") || tail.starts_with("}}") {
                literal.push(tail.as_bytes()[0] as char);
                text = &tail[2..];
                continue;
            }
            let Some(field) = tail.strip_prefix('{').and_then(|tail| tail.split_once('}')) else {
                let issue = if tail.starts_with('}') {
                    "unopened variable: found '}' without a corresponding '{' preceding it"
                } else {
                    "unclosed variable: found '{' without a corresponding '}' following it"
                };
                return Err(issue.into());
            };
            if !literal.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut literal)));
            }
            let part = match field.0 {
                "path" => Part::Path,
                "host" => Part::Host,
                "line" => Part::Line,
                "column" => Part::Column,
                "wslprefix" => Part::Wsl,
                name => return Err(format!(
                    "invalid hyperlink format variable: '{name}', choose from: path, line, column, host, wslprefix"
                )),
            };
            parts.push(part);
            text = field.1;
        }
        literal.push_str(text);
        if !literal.is_empty() {
            parts.push(Part::Text(literal));
        }
        if parts.iter().all(|part| matches!(part, Part::Text(_))) {
            return Err("the hyperlink format is missing variables, is it an invalid alias?".into());
        }
        if !parts.iter().any(|part| matches!(part, Part::Path)) {
            return Err("the {path} variable is required in a hyperlink format".into());
        }
        if parts.iter().any(|part| matches!(part, Part::Column))
            && !parts.iter().any(|part| matches!(part, Part::Line))
        {
            return Err("the hyperlink format contains a {column} variable, but no {line} variable is present".into());
        }
        let scheme = match parts.first() {
            Some(Part::Text(prefix)) => prefix.split_once(':').map(|(scheme, _)| scheme),
            _ => None,
        };
        if !scheme.is_some_and(|scheme| {
            !scheme.is_empty()
                && scheme.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"+-.".contains(&byte))
        }) {
            return Err(
                "the hyperlink format must start with a valid URL scheme, i.e., [0-9A-Za-z+-.]+:"
                    .into(),
            );
        }
        Ok(Self { parts, ..Self::default() })
    }
}

impl Hyperlink {
    pub(super) fn configure(&mut self, hostname_bin: Option<&OsStr>) {
        if self.parts.iter().any(|part| matches!(part, Part::Host)) {
            self.host = hostname_bin
                .and_then(command_hostname)
                .or_else(system_hostname)
                .unwrap_or_default();
        }
        if cfg!(unix) && self.parts.iter().any(|part| matches!(part, Part::Wsl)) {
            if let Ok(distribution) = std::env::var("WSL_DISTRO_NAME") {
                self.wsl = distribution;
            }
        }
    }

    pub(super) fn start(
        &self,
        out: &mut impl Write,
        enabled: bool,
        path: &Path,
        line: u64,
        column: u64,
    ) -> io::Result<bool> {
        if !enabled || self.parts.is_empty() || path.as_os_str() == "-" {
            return Ok(false);
        }
        let Some(path) = uri_path(path) else { return Ok(false) };
        let mut uri = Vec::new();
        for part in &self.parts {
            match part {
                Part::Text(text) => uri.extend_from_slice(text.as_bytes()),
                Part::Path => uri.extend_from_slice(&path),
                Part::Host => encode(self.host.as_bytes(), &mut uri),
                Part::Wsl if !self.wsl.is_empty() => {
                    uri.extend_from_slice(b"wsl$/");
                    encode(self.wsl.as_bytes(), &mut uri);
                }
                Part::Wsl => {}
                Part::Line => write!(uri, "{line}")?,
                Part::Column => write!(uri, "{column}")?,
            }
        }
        Ansi::new(out).set_hyperlink(&HyperlinkSpec::open(&uri))?;
        Ok(true)
    }

    pub(super) fn finish(out: &mut impl Write, started: bool) -> io::Result<()> {
        if started {
            Ansi::new(out).set_hyperlink(&HyperlinkSpec::close())?;
        }
        Ok(())
    }
}

fn uri_path(path: &Path) -> Option<Vec<u8>> {
    #[cfg(unix)]
    let absolute = path.canonicalize().ok()?;
    #[cfg(not(unix))]
    let absolute = std::path::absolute(path).ok()?;
    #[cfg(windows)]
    let bytes = {
        let name = absolute.to_str()?;
        let name = if let Some(network) = name.strip_prefix(r"\\?\UNC\") {
            format!("//{network}")
        } else {
            let ordinary = name.strip_prefix(r"\\?\").unwrap_or(name);
            if ordinary.starts_with(r"\\") || ordinary.starts_with("//") {
                ordinary.to_owned()
            } else {
                format!("/{ordinary}")
            }
        };
        name.replace('\\', "/").into_bytes()
    };
    #[cfg(not(windows))]
    let bytes = absolute.as_os_str().as_encoded_bytes();
    let mut encoded = Vec::with_capacity(bytes.len());
    encode(bytes.as_ref(), &mut encoded);
    Some(encoded)
}

fn encode(bytes: &[u8], out: &mut Vec<u8>) {
    fn escaped(byte: u8, out: &mut Vec<u8>) {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        out.extend_from_slice(&[b'%', HEX[(byte >> 4) as usize], HEX[(byte & 15) as usize]]);
    }

    for chunk in bytes.utf8_chunks() {
        let mut buffer = [0_u8; 4];
        for character in chunk.valid().chars() {
            if character.is_control()
                || (character.is_ascii()
                    && !character.is_ascii_alphanumeric()
                    && !"/:-._~".contains(character))
            {
                for &byte in character.encode_utf8(&mut buffer).as_bytes() {
                    escaped(byte, out);
                }
            } else {
                out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
            }
        }
        for &byte in chunk.invalid() {
            escaped(byte, out);
        }
    }
}

fn command_hostname(program: &OsStr) -> Option<String> {
    let program = super::input::resolve_program(program).ok()?;
    let mut command = Command::new(program);
    command.stdin(Stdio::null());
    let mut process = super::input::ProcessInput::spawn(command, "hostname command").ok()?;
    let mut output = Vec::new();
    process.by_ref().take(4097).read_to_end(&mut output).ok()?;
    if output.len() > 4096 {
        return None;
    }
    let host = String::from_utf8(output).ok()?;
    (!host.trim().is_empty()).then(|| host.trim().to_owned())
}

#[cfg(unix)]
fn system_hostname() -> Option<String> {
    Some(rustix::system::uname().nodename().to_str().ok()?.to_owned())
}

#[cfg(windows)]
fn system_hostname() -> Option<String> {
    use windows_sys::Win32::System::SystemInformation::{
        ComputerNamePhysicalDnsHostname, GetComputerNameExW,
    };
    let mut name = [0_u16; 256];
    let mut size = name.len() as u32;
    // SAFETY: both pointers refer to live writable storage and size is in UTF-16 units.
    let success = unsafe {
        GetComputerNameExW(ComputerNamePhysicalDnsHostname, name.as_mut_ptr(), &mut size)
    };
    if success == 0 {
        return None;
    }
    String::from_utf16(name.get(..size as usize)?).ok()
}

#[cfg(not(any(windows, unix)))]
fn system_hostname() -> Option<String> {
    None
}
