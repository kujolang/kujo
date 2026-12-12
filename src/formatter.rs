use regex::Regex;
use std::borrow::Cow;
use std::fmt::Write;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct FormatterOptions {
    pub indent_width: usize,
    pub line_length: usize,
    pub sort_imports: bool,
}

impl Default for FormatterOptions {
    fn default() -> Self {
        Self { indent_width: 4, line_length: 100, sort_imports: true }
    }
}

pub fn format_source(source: &str, options: &FormatterOptions) -> String {
    try_format_source(source, options, usize::MAX).expect("formatted source length overflow")
}

pub(crate) fn try_format_source(
    source: &str,
    options: &FormatterOptions,
    max_bytes: usize,
) -> Result<String, &'static str> {
    const LIMIT: &str = "formatted source exceeds the output byte limit";
    let (masked, fragments) = protect_non_code(source);
    let source = if masked.contains('\r') {
        Cow::Owned(masked.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        masked
    };
    let trailing_newline = source.ends_with('\n');
    let mut lines: Vec<&str> = source.lines().map(str::trim_end).collect();

    if options.sort_imports {
        sort_leading_import_block(&mut lines, &fragments);
    }

    let mut output = String::with_capacity(source.len());
    let mut indent_level: usize = 0;

    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let normalized = normalize_spacing(trimmed);
        let leading_closes = normalized.bytes().take_while(|byte| *byte == b'}').count();
        indent_level = indent_level.saturating_sub(leading_closes);
        // Line wrapping stays disabled until it can respect syntax.
        let indent = options.indent_width.checked_mul(indent_level).ok_or(LIMIT)?;
        let text = normalized.trim();
        let available = max_bytes.saturating_sub(output.len());
        if indent > available || text.len() > available - indent {
            return Err(LIMIT);
        }
        output.extend(std::iter::repeat_n(' ', indent));
        output.push_str(text);

        let (opens, closes) = count_code_braces(&normalized);
        let remaining_closes = closes.saturating_sub(leading_closes);
        if opens > remaining_closes {
            indent_level += opens - remaining_closes;
        } else if remaining_closes > opens {
            indent_level = indent_level.saturating_sub(remaining_closes - opens);
        }
    }

    if trailing_newline {
        output.push('\n');
    }
    let formatted =
        restore_fragments(Cow::Owned(output), &fragments, ('\u{e000}', '\u{e001}')).into_owned();
    if formatted.len() > max_bytes {
        return Err(LIMIT);
    }
    Ok(formatted)
}

fn sort_leading_import_block(lines: &mut [&str], fragments: &[&str]) {
    let mut start_index: Option<usize> = None;
    let mut end_index: Option<usize> = None;

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if start_index.is_none() {
                continue;
            }
            break;
        }

        if trimmed.starts_with("import ") || trimmed.starts_with("from ") {
            if start_index.is_none() {
                start_index = Some(index);
            }
            end_index = Some(index + 1);
        } else {
            break;
        }
    }

    if let (Some(start), Some(end)) = (start_index, end_index) {
        lines[start..end].sort_by_cached_key(|line| {
            restore_fragments(Cow::Borrowed(line), fragments, ('\u{e000}', '\u{e001}'))
        });
    }
}

fn normalize_spacing(line: &str) -> Cow<'_, str> {
    if line.starts_with('#') || line.starts_with("//") {
        return Cow::Borrowed(line);
    }

    let mut result = Cow::Borrowed(line);

    static COMMA_REGEX: OnceLock<Regex> = OnceLock::new();
    static SPACED_OPERATOR_REGEX: OnceLock<Regex> = OnceLock::new();
    static COMPACT_OPERATOR_REGEX: OnceLock<Regex> = OnceLock::new();
    static SINGLE_OPERATOR_REGEX: OnceLock<Regex> = OnceLock::new();
    static WHITESPACE_REGEX: OnceLock<Regex> = OnceLock::new();

    replace_regex(
        &mut result,
        COMMA_REGEX.get_or_init(|| Regex::new(r",\s*").expect("comma regex must compile")),
        ", ",
    );

    // Protect multi-character operators before normalizing single-character
    // operators. The previous implementation rewrote `->` as `- >` and
    // changed operators inside string literals and inline comments.
    let spaced_operators = [
        " := ", " == ", " != ", " >= ", " <= ", " -> ", " += ", " -= ", " *= ", " /= ", " %= ",
        " => ",
    ];
    let compact_operators = ["...", "??", "?.", "::", "&&", "||", "|>"];
    let single_operators =
        [" + ", " - ", " * ", " / ", " > ", " < ", " % ", " = ", " ! ", " ? ", " & ", " | "];
    let mut operator_fragments = Vec::new();
    protect_operator_group(
        &mut result,
        &spaced_operators,
        SPACED_OPERATOR_REGEX.get_or_init(|| {
            Regex::new(r"\s*(?::=|==|!=|>=|<=|->|\+=|-=|\*=|/=|%=|=>)\s*")
                .expect("spaced operator regex must compile")
        }),
        &mut operator_fragments,
    );
    protect_operator_group(
        &mut result,
        &compact_operators,
        COMPACT_OPERATOR_REGEX.get_or_init(|| {
            Regex::new(r"\s*(?:\.\.\.|\?\?|\?\.|::|&&|\|\||\|>)\s*")
                .expect("compact operator regex must compile")
        }),
        &mut operator_fragments,
    );
    protect_operator_group(
        &mut result,
        &single_operators,
        SINGLE_OPERATOR_REGEX.get_or_init(|| {
            Regex::new(r"\s*(?:\+|-|\*|/|>|<|%|=|!|\?|&|\|)\s*")
                .expect("single operator regex must compile")
        }),
        &mut operator_fragments,
    );

    for (from, to) in [("( ", "("), (" )", ")"), ("[ ", "["), (" ]", "]"), ("{ ", "{"), (" }", "}")]
    {
        if result.contains(from) {
            result = Cow::Owned(result.replace(from, to));
        }
    }

    if result.trim().len() != result.len() {
        result = Cow::Owned(result.trim().to_owned());
    }
    replace_regex(
        &mut result,
        WHITESPACE_REGEX.get_or_init(|| Regex::new(r"\s+").expect("whitespace regex must compile")),
        " ",
    );

    restore_fragments(result, &operator_fragments, ('\u{e100}', '\u{e101}'))
}

fn replace_regex(line: &mut Cow<'_, str>, regex: &Regex, replacement: &str) {
    if let Cow::Owned(replaced) = regex.replace_all(line, replacement) {
        *line = Cow::Owned(replaced);
    }
}

fn protect_non_code(source: &str) -> (Cow<'_, str>, Vec<&str>) {
    let mut output = String::new();
    let mut fragments = Vec::new();
    let mut copied_until = 0;
    let mut syntax = crate::lexer::formatting_spans(source).into_iter().peekable();
    let mut markers = source.match_indices(['\u{e000}', '\u{e100}']).peekable();

    loop {
        let range = match (syntax.peek(), markers.peek()) {
            (Some(span), marker) if marker.is_none_or(|(start, _)| *start >= span.start) => {
                let span = syntax.next().expect("peeked syntax span");
                while markers.next_if(|(start, _)| *start < span.end).is_some() {}
                span
            }
            (_, Some(_)) => {
                let (start, marker) = markers.next().expect("peeked marker");
                start..start + marker.len()
            }
            _ => break,
        };
        output.push_str(&source[copied_until..range.start]);
        write!(output, "\u{e000}{}\u{e001}", fragments.len()).expect("writing to a string");
        copied_until = range.end;
        fragments.push(&source[range]);
    }

    if fragments.is_empty() {
        (Cow::Borrowed(source), fragments)
    } else {
        output.push_str(&source[copied_until..]);
        (Cow::Owned(output), fragments)
    }
}

fn count_code_braces(line: &str) -> (usize, usize) {
    let mut opens = 0;
    let mut closes = 0;
    for byte in line.bytes() {
        opens += usize::from(byte == b'{');
        closes += usize::from(byte == b'}');
    }
    (opens, closes)
}

fn restore_fragments<'a>(
    line: Cow<'a, str>,
    fragments: &[impl AsRef<str>],
    delimiters: (char, char),
) -> Cow<'a, str> {
    if fragments.is_empty() {
        return line;
    }
    let (open, close) = delimiters;
    let mut restored = String::with_capacity(line.len());
    let mut parts = line.split(open);
    restored.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let (marker, tail) = part.split_once(close).expect("generated placeholder terminator");
        let index: usize = marker.parse().expect("generated placeholder index");
        restored.push_str(fragments[index].as_ref());
        restored.push_str(tail);
    }
    Cow::Owned(restored)
}

fn protect_operator_group(
    line: &mut Cow<'_, str>,
    operators: &[&'static str],
    operator_regex: &Regex,
    fragments: &mut Vec<&'static str>,
) {
    let mut matches = operator_regex.find_iter(line).peekable();
    if matches.peek().is_none() {
        return;
    }
    let mut replaced = String::with_capacity(line.len());
    let mut end = 0;
    for matched in matches {
        replaced.push_str(&line[end..matched.start()]);
        write!(replaced, "\u{e100}{}\u{e101}", fragments.len()).expect("writing to a string");
        let operator = operators
            .iter()
            .copied()
            .find(|operator| matched.as_str().contains(operator.trim()))
            .expect("operator regex must contain an operator");
        fragments.push(operator);
        end = matched.end();
    }
    replaced.push_str(&line[end..]);
    *line = Cow::Owned(replaced);
}

#[cfg(test)]
mod tests {
    use super::{format_source, FormatterOptions};
    use crate::lexer::{self, TokenKind};

    #[test]
    fn formatter_preserves_quoted_unicode_comment_braces_and_fragment_order() {
        let arguments = r##""é#}",a+b,"🙂\"//{",c??d,"#""##;
        let formatted = r##""é#}", a + b, "🙂\"//{", c??d, "#""##;
        let input = format!("if true {{\r\nprint({arguments}) # {{ }}\r\n}}\r\n");
        let expected = format!("if true {{\n    print({formatted}) # {{ }}\n}}\n");
        assert_eq!(format_source(&input, &FormatterOptions::default()), expected);
    }

    #[test]
    fn literal_private_use_markers_survive_formatting() {
        let input = "a\u{e100}0\u{e101}b+\u{e000}0\u{e001}+\"last\"";
        assert_eq!(
            format_source(input, &FormatterOptions::default()),
            "a\u{e100}0\u{e101}b + \u{e000}0\u{e001} + \"last\""
        );
        assert_eq!(
            format_source("print(\"\u{e000}1\u{e001}\",\"second\")", &FormatterOptions::default()),
            "print(\"\u{e000}1\u{e001}\", \"second\")"
        );
    }

    #[test]
    fn formatter_preserves_block_comments_and_interpolation_bytes() {
        let source = concat!(
            "func run(){\r\n",
            "/* {  block\r\n  a+b } */\r\n",
            "let greeting:=\"outer ${\"a+b\"} ${(1+\r\n  2)} end\"\r\n",
            "print(greeting) /* trailing   */\r\n",
            "}\r\n",
        );
        let expected = concat!(
            "func run(){\n",
            "    /* {  block\r\n  a+b } */\n",
            "    let greeting := \"outer ${\"a+b\"} ${(1+\r\n  2)} end\"\n",
            "    print(greeting) /* trailing   */\n",
            "}\n",
        );
        let formatted = format_source(source, &FormatterOptions::default());
        assert_eq!(formatted, expected);
        let kinds = |source: &str| {
            lexer::tokenize(source).unwrap().into_iter().map(|t| t.kind).collect::<Vec<_>>()
        };
        assert_eq!(kinds(source), kinds(&formatted));
        assert_eq!(format_source(&formatted, &FormatterOptions::default()), formatted);
    }

    #[test]
    fn formatter_sorts_quoted_import_paths_by_their_source_spelling() {
        let source = "import \"z.kujo\"\rimport \"a.kujo\"\r";
        assert_eq!(
            format_source(source, &FormatterOptions::default()),
            "import \"a.kujo\"\nimport \"z.kujo\"\n"
        );
    }

    #[test]
    fn formatter_normalizes_spacing_and_indentation() {
        let source = [
            "func greet(name){",
            "let result:=name+\"!\"",
            "if(result==name){",
            "print(result)",
            "}",
            "}",
            "",
        ]
        .join("\n");

        let formatted = format_source(
            &source,
            &FormatterOptions { indent_width: 2, line_length: 120, sort_imports: true },
        );

        assert!(formatted.contains("func greet(name){"));
        assert!(formatted.contains("let result := name + \"!\""));
        assert!(formatted.contains("if(result == name){"));
        assert!(formatted.contains("  print(result)"));
    }

    #[test]
    fn formatter_sorts_leading_import_block() {
        let source =
            ["import zeta", "from beta import b", "import alpha", "", "print(1)", ""].join("\n");
        let formatted = format_source(&source, &FormatterOptions::default());
        let lines: Vec<&str> = formatted.lines().collect();

        assert_eq!(lines[0], "from beta import b");
        assert_eq!(lines[1], "import alpha");
        assert_eq!(lines[2], "import zeta");
    }

    #[test]
    fn formatter_keeps_long_nested_comma_expressions_intact() {
        let source = "print(a, b, c, d, e, f, g, h)\n";
        let formatted = format_source(
            source,
            &FormatterOptions { indent_width: 2, line_length: 20, sort_imports: false },
        );

        assert_eq!(formatted.lines().count(), 1);
        assert!(formatted.contains("a, b, c"));
    }

    #[test]
    fn formatter_preserves_strings_comments_and_operator_tokens() {
        let source = r#"func run(value){
let command:=["sh","-lc","printf 'a/b --flag >= x\n'"] # path / flag >= text
if(value>=2){
print(command)
}
}
"#;
        let formatted = format_source(source, &FormatterOptions::default());
        let original_tokens = lexer::tokenize(source).expect("source should lex");
        let formatted_tokens = lexer::tokenize(&formatted).expect("formatted source should lex");
        let original_kinds: Vec<TokenKind> =
            original_tokens.into_iter().map(|token| token.kind).collect();
        let formatted_kinds: Vec<TokenKind> =
            formatted_tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(original_kinds, formatted_kinds);
        assert!(formatted.contains("a/b --flag >= x\\n"));
        assert!(formatted.contains("# path / flag >= text"));
        assert!(formatted.contains("value >= 2"));
    }

    #[test]
    fn formatter_does_not_split_nested_comma_expressions() {
        let source = "let value := contains(lower, \"/.aws\") == 1\n";
        let formatted = format_source(
            source,
            &FormatterOptions { indent_width: 4, line_length: 20, sort_imports: true },
        );
        let original_tokens = lexer::tokenize(source).expect("source should lex");
        let formatted_tokens = lexer::tokenize(&formatted).expect("formatted source should lex");
        let original_kinds: Vec<TokenKind> =
            original_tokens.into_iter().map(|token| token.kind).collect();
        let formatted_kinds: Vec<TokenKind> =
            formatted_tokens.into_iter().map(|token| token.kind).collect();

        assert_eq!(original_kinds, formatted_kinds);
        assert_eq!(formatted.lines().count(), 1);
    }

    #[test]
    fn formatter_keeps_outer_indent_after_closing_nested_block() {
        let source = ["func run(){", "if(true){", "print(1)", "}", "print(2)", "}", ""].join("\n");

        let formatted = format_source(
            &source,
            &FormatterOptions { indent_width: 2, line_length: 100, sort_imports: false },
        );

        assert!(formatted.contains("\n  print(2)\n}"));
    }

    #[test]
    fn formatter_ignores_braces_inside_strings_and_comments_for_indentation() {
        let source =
            ["func run(){", "print(\"{\") # }", "print(1)", "}", "print(2)", ""].join("\n");

        let formatted = format_source(
            &source,
            &FormatterOptions { indent_width: 2, line_length: 100, sort_imports: false },
        );

        assert!(formatted.contains("\n  print(1)\n}"));
        assert!(formatted.contains("\nprint(2)\n"));
    }
}
