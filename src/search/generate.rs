use std::io::{self, Write};
use std::str::FromStr;

use serde_json::Value;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Generate {
    Man,
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Nushell,
}

impl FromStr for Generate {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "man" => Ok(Self::Man),
            "complete-bash" => Ok(Self::Bash),
            "complete-zsh" => Ok(Self::Zsh),
            "complete-fish" => Ok(Self::Fish),
            "complete-powershell" => Ok(Self::PowerShell),
            "complete-nushell" => Ok(Self::Nushell),
            _ => Err(format!("choice '{value}' is unrecognized")),
        }
    }
}

pub(super) fn write(mode: Generate, name: &str, out: &mut impl Write) -> io::Result<()> {
    // Only manual and completion generation need this inventory. Keep
    // its bytes out of the Linux launcher's anonymous startup constants.
    #[cfg_attr(kujo_deferred_cli, link_section = ".rodata.kujo.grep_inventory")]
    static INVENTORY: [u8; include_bytes!("../../docs/search/compatibility.json").len()] =
        *include_bytes!("../../docs/search/compatibility.json");
    let manifest: Value = serde_json::from_slice(&INVENTORY)?;
    let flags = manifest["options"]
        .as_array()
        .ok_or_else(|| io::Error::other("missing search option inventory"))?;
    let flags: Vec<_> =
        flags.iter().filter(|flag| flag["kujo"]["status"] != "unsupported").collect();
    let mut names = Vec::new();
    for flag in &flags {
        names.extend(
            flag["kujo"]["accepted_spellings"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str),
        );
    }
    let command = if name == "rg" { "rg" } else { "kujo" };
    let subcommand = command == "kujo";
    match mode {
        Generate::Man => {
            writeln!(out, ".TH \"{}\" 1\n.SH NAME\n{} \\- Kujo native text search\n.SH SYNOPSIS\n.B {}\n[OPTIONS] PATTERN [PATH ...]\n.SH OPTIONS", name.to_uppercase(), name, name)?;
            for flag in flags {
                let Some(long) = flag["long"].as_str() else { continue };
                writeln!(out, ".TP\n.B {}", long.replace('-', "\\-"))?;
                if let Some(value) = flag["accepted_values"]["metavar"].as_str() {
                    writeln!(out, "Argument: {}", value.replace('-', "\\-"))?;
                }
            }
            writeln!(out, ".SH EXIT STATUS\n0 indicates a match, 1 no match, and 2 an error.")?;
        }
        Generate::Bash => {
            writeln!(out, "_kujo_search_options() {{")?;
            if subcommand {
                writeln!(out, "  [[ ${{COMP_WORDS[1]}} == grep ]] || return 0")?;
            }
            writeln!(out, "  if [[ ${{COMP_WORDS[COMP_CWORD]}} == -* ]]; then")?;
            writeln!(
                out,
                "    COMPREPLY=( $(compgen -W '{}' -- \"${{COMP_WORDS[COMP_CWORD]}}\") )",
                names.join(" ")
            )?;
            writeln!(out, "  fi\n}}\ncomplete -o default -F _kujo_search_options {command}")?;
        }
        Generate::Zsh => {
            writeln!(out, "#compdef {command}\n_kujo_search_options() {{")?;
            if subcommand {
                writeln!(out, "  [[ $words[2] == grep ]] || return 0")?;
            }
            writeln!(out, "  if [[ $PREFIX == -* ]]; then\n    compadd -- {}\n  else\n    _files\n  fi\n}}\n_kujo_search_options \"$@\"", names.join(" "))?;
        }
        Generate::Fish => {
            for name in names {
                let mut option = if let Some(name) = name.strip_prefix("--") {
                    format!("-l '{name}'")
                } else {
                    format!("-s '{}'", name.trim_start_matches('-'))
                };
                if subcommand {
                    option.push_str(" -n '__fish_seen_subcommand_from grep'");
                }
                writeln!(out, "complete -c {command} {option}")?;
            }
        }
        Generate::PowerShell => {
            writeln!(
                out,
                "Register-ArgumentCompleter -Native -CommandName {command} -ScriptBlock {{"
            )?;
            writeln!(out, "  param($wordToComplete, $commandAst, $cursorPosition)")?;
            if subcommand {
                writeln!(
                    out,
                    "  if ($commandAst.CommandElements[1].Value -ne 'grep') {{ return }}"
                )?;
            }
            writeln!(
                out,
                "  @({}) | Where-Object {{ $_ -like \"${{wordToComplete}}*\" }}",
                names.iter().map(|name| format!("'{name}'")).collect::<Vec<_>>().join(", ")
            )?;
            writeln!(out, "}}")?;
        }
        Generate::Nushell => {
            writeln!(out, "export extern \"{name}\" [")?;
            for flag in flags {
                let Some(long) = flag["long"].as_str() else { continue };
                if !names.contains(&long) {
                    continue;
                }
                let argument =
                    if flag["accepted_values"]["kind"] == "argument" { ": string" } else { "" };
                writeln!(out, "  {long}{argument}")?;
            }
            writeln!(out, "  ...paths: path\n]")?;
        }
    }
    Ok(())
}
