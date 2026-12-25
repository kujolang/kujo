use crate::analyzed_program::AnalyzedProgram;
use crate::errors::{Diagnostic, DiagnosticSeverity, DiagnosticSubsystem, DIAGNOSTIC_CODE_LSP};
use crate::lexer::{LexerDiagnostic, LexerDiagnosticKind, Token, TokenKind};
use crate::parser;
use crate::type_checker::ModuleAnalysisCache;
use std::sync::Arc;

pub fn diagnose(source: &str) -> Vec<Diagnostic> {
    let analysis = AnalyzedProgram::analyze(source, None, Arc::new(ModuleAnalysisCache::default()));
    diagnose_with_analysis(&analysis)
}

pub fn diagnose_with_analysis(analysis: &AnalyzedProgram) -> Vec<Diagnostic> {
    let tokens = &analysis.tokens;
    let mut diagnostics = Vec::new();

    diagnostics.extend(analysis.lexer_diagnostics.iter().map(to_lsp_diagnostic));
    diagnostics.extend(analysis.parser_diagnostics.iter().map(to_lsp_parse_diagnostic));
    diagnostics.extend(check_delimiter_balance(tokens));
    diagnostics.extend(check_type_annotation_syntax(tokens));
    diagnostics.extend(semantic_diagnostics(&analysis.semantic_diagnostics, tokens, None));
    diagnostics.sort_by_key(|diagnostic| (diagnostic.line, diagnostic.column));
    diagnostics
}

pub(crate) fn semantic_diagnostics(
    errors: &[crate::errors::KujoError],
    tokens: &[Token],
    strict_file: Option<&str>,
) -> Vec<Diagnostic> {
    let positions = std::cell::OnceCell::new();
    let mut results: Vec<_> = errors
        .iter()
        .filter(|error| {
            strict_file.is_none()
                || (matches!(error.kind, crate::errors::ErrorKind::TypeError)
                    && error.diagnostic_code != crate::type_checker::ADVISORY)
        })
        .map(|error| {
            let (line, column) = semantic_location(error, tokens, &positions);
            let mut diagnostic = Diagnostic::new(
                "KUJOLSP002",
                DiagnosticSeverity::Warning,
                DiagnosticSubsystem::Lsp,
                error.message.clone(),
            )
            .with_location(error.location.file.clone(), line, column);
            if let Some(help) = &error.help {
                diagnostic = diagnostic.with_help(help.clone());
            }
            if let Some(file) = strict_file {
                diagnostic.file = Some(file.to_owned());
                diagnostic.severity = DiagnosticSeverity::Error;
            }
            diagnostic
        })
        .collect();
    results.sort_by_key(|d| (d.line, d.column));
    results
}

type IdentifierPositions<'a> = std::cell::OnceCell<std::collections::HashMap<&'a str, &'a Token>>;
fn semantic_location<'a>(
    error: &crate::errors::KujoError,
    tokens: &'a [Token],
    positions: &IdentifierPositions<'a>,
) -> (usize, usize) {
    if error.location.line > 0 && error.location.column > 0 {
        return (error.location.line, error.location.column);
    }
    let quoted = error
        .message
        .split('\'')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1).then_some(value))
        .collect::<Vec<_>>();
    for name in quoted.into_iter().rev() {
        // Preserve the last occurrence used by the previous reverse scan.
        let index = positions.get_or_init(|| {
            tokens
                .iter()
                .filter_map(|token| match &token.kind {
                    TokenKind::Identifier(value) => Some((value.as_str(), token)),
                    _ => None,
                })
                .collect()
        });
        if let Some(token) = index.get(name) {
            return (token.line.max(1), token.column.saturating_sub(name.chars().count()).max(1));
        }
    }
    (1, 1)
}

fn to_lsp_diagnostic(diagnostic: &LexerDiagnostic) -> Diagnostic {
    let kind = match diagnostic.kind {
        LexerDiagnosticKind::InvalidCharacter => "Invalid character",
        LexerDiagnosticKind::NullByte => "Null byte",
        LexerDiagnosticKind::UnterminatedString => "Unterminated string",
        LexerDiagnosticKind::UnterminatedComment => "Unterminated comment",
        LexerDiagnosticKind::InvalidEscape => "Invalid escape sequence",
        LexerDiagnosticKind::NumericLiteralOverflow => "Numeric literal overflow",
        LexerDiagnosticKind::MalformedNumericLiteral => "Malformed numeric literal",
        LexerDiagnosticKind::IdentifierTooLong => "Identifier too long",
        LexerDiagnosticKind::StringLiteralTooLong => "String literal too long",
        LexerDiagnosticKind::NumericLiteralTooLong => "Numeric literal too long",
    };

    Diagnostic::new(
        diagnostic.diagnostic_code(),
        DiagnosticSeverity::Error,
        DiagnosticSubsystem::Lexer,
        format!("{}: {}", kind, diagnostic.message),
    )
    .with_location(diagnostic.file.clone(), diagnostic.line, diagnostic.column)
}

fn to_lsp_parse_diagnostic(diagnostic: &parser::ParseDiagnostic) -> Diagnostic {
    diagnostic.to_diagnostic(None)
}

fn check_delimiter_balance(tokens: &[Token]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut brace_stack: Vec<(usize, usize)> = Vec::new();
    let mut paren_stack: Vec<(usize, usize)> = Vec::new();
    let mut bracket_stack: Vec<(usize, usize)> = Vec::new();

    for token in tokens.iter() {
        match token.kind {
            TokenKind::Punctuation('{') => brace_stack.push((token.line, token.column)),
            TokenKind::Punctuation('}') => {
                if brace_stack.pop().is_none() {
                    diagnostics.push(
                        Diagnostic::new(
                            DIAGNOSTIC_CODE_LSP,
                            DiagnosticSeverity::Error,
                            DiagnosticSubsystem::Lsp,
                            "Unmatched closing brace '}'",
                        )
                        .with_location(None, token.line, token.column),
                    );
                }
            }
            TokenKind::Punctuation('(') => paren_stack.push((token.line, token.column)),
            TokenKind::Punctuation(')') => {
                if paren_stack.pop().is_none() {
                    diagnostics.push(
                        Diagnostic::new(
                            DIAGNOSTIC_CODE_LSP,
                            DiagnosticSeverity::Error,
                            DiagnosticSubsystem::Lsp,
                            "Unmatched closing parenthesis ')'",
                        )
                        .with_location(None, token.line, token.column),
                    );
                }
            }
            TokenKind::Punctuation('[') => bracket_stack.push((token.line, token.column)),
            TokenKind::Punctuation(']') => {
                if bracket_stack.pop().is_none() {
                    diagnostics.push(
                        Diagnostic::new(
                            DIAGNOSTIC_CODE_LSP,
                            DiagnosticSeverity::Error,
                            DiagnosticSubsystem::Lsp,
                            "Unmatched closing bracket ']'",
                        )
                        .with_location(None, token.line, token.column),
                    );
                }
            }
            _ => {}
        }
    }

    for (line, column) in brace_stack.into_iter() {
        diagnostics.push(
            Diagnostic::new(
                DIAGNOSTIC_CODE_LSP,
                DiagnosticSeverity::Error,
                DiagnosticSubsystem::Lsp,
                "Unclosed opening brace '{'",
            )
            .with_location(None, line, column),
        );
    }
    for (line, column) in paren_stack.into_iter() {
        diagnostics.push(
            Diagnostic::new(
                DIAGNOSTIC_CODE_LSP,
                DiagnosticSeverity::Error,
                DiagnosticSubsystem::Lsp,
                "Unclosed opening parenthesis '('",
            )
            .with_location(None, line, column),
        );
    }
    for (line, column) in bracket_stack.into_iter() {
        diagnostics.push(
            Diagnostic::new(
                DIAGNOSTIC_CODE_LSP,
                DiagnosticSeverity::Error,
                DiagnosticSubsystem::Lsp,
                "Unclosed opening bracket '['",
            )
            .with_location(None, line, column),
        );
    }

    diagnostics
}

fn check_type_annotation_syntax(tokens: &[Token]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let mut openings = Vec::new();
    for (previous, current) in tokens.iter().zip(tokens.iter().skip(1)) {
        match &current.kind {
            TokenKind::Operator(op) if op == "<" => {
                let annotation = (is_symbol(previous, "Result") || is_symbol(previous, "Option"))
                    .then_some(previous);
                if annotation.is_some() || !openings.is_empty() {
                    openings.push((annotation, false));
                }
            }
            TokenKind::Operator(op) if op == ">" => {
                if let Some((Some(annotation), saw_comma)) = openings.pop() {
                    diagnostics.extend(type_annotation_diagnostic(annotation, saw_comma, true));
                }
            }
            TokenKind::Punctuation(',') => {
                if let Some((_, saw_comma)) = openings.last_mut() {
                    *saw_comma = true;
                }
            }
            _ => {}
        }
    }
    for (annotation, saw_comma) in openings {
        if let Some(annotation) = annotation {
            diagnostics.extend(type_annotation_diagnostic(annotation, saw_comma, false));
        }
    }

    diagnostics
}

fn type_annotation_diagnostic(token: &Token, saw_comma: bool, closed: bool) -> Option<Diagnostic> {
    let is_result = is_symbol(token, "Result");
    let message = match (is_result, saw_comma, closed) {
        (true, false, _) => "Expected ',' in Result<T, E> type",
        (true, true, false) => "Expected '>' in Result<T, E> type",
        (false, _, false) => "Expected '>' in Option<T> type",
        _ => return None,
    };
    Some(
        Diagnostic::new(
            DIAGNOSTIC_CODE_LSP,
            DiagnosticSeverity::Error,
            DiagnosticSubsystem::Lsp,
            message,
        )
        .with_location(None, token.line, token.column),
    )
}

fn is_symbol(token: &Token, name: &str) -> bool {
    matches!(&token.kind, TokenKind::Identifier(value) | TokenKind::Keyword(value) if value == name)
}

#[cfg(test)]
mod tests {
    use super::diagnose;
    use crate::errors::DiagnosticSeverity;

    #[test]
    fn diagnostics_empty_for_valid_program() {
        let source =
            ["func greet(name) {", "    return name", "}", "print(greet(\"kujo\"))"].join("\n");

        let diagnostics = diagnose(&source);
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn diagnostics_report_unmatched_closing_brace() {
        let diagnostics = diagnose("}\n");
        assert!(diagnostics.iter().any(|diagnostic| {
            DiagnosticSeverity::Error == diagnostic.severity
                && diagnostic.message.contains("Unmatched closing brace")
        }));
    }

    #[test]
    fn diagnostics_report_unclosed_opening_parenthesis() {
        let diagnostics = diagnose("print((1 + 2)\n");
        assert!(diagnostics.iter().any(|diagnostic| {
            DiagnosticSeverity::Error == diagnostic.severity
                && diagnostic.message.contains("Unclosed opening parenthesis")
        }));
    }

    #[test]
    fn diagnostics_include_lexer_failures() {
        let diagnostics = diagnose("let value := @\n");
        assert!(diagnostics.iter().any(|diagnostic| {
            DiagnosticSeverity::Error == diagnostic.severity
                && diagnostic.message.contains("Invalid character")
                && diagnostic.code.starts_with("KUJOLEX")
        }));
    }

    #[test]
    fn diagnostics_capture_parser_messages() {
        let diagnostics = diagnose("print((1 + 2\n");
        assert!(diagnostics.iter().any(|diagnostic| {
            DiagnosticSeverity::Error == diagnostic.severity
                && diagnostic.message.contains("Expected ')'")
                && diagnostic.code == "KUJOPARSE001"
        }));
    }

    #[test]
    fn nested_type_diagnostics_keep_commas_at_their_own_depth() {
        let source =
            "Result<Result<int, string> >\nOption<Result<int> >\nOption<Result<int, string";
        let diagnostics = diagnose(source);
        let messages: Vec<_> = diagnostics
            .iter()
            .filter(|diagnostic| {
                diagnostic.message.ends_with(" type")
                    && (diagnostic.message.starts_with("Expected ',' in Result")
                        || diagnostic.message.starts_with("Expected '>' in"))
            })
            .map(|diagnostic| (diagnostic.line, diagnostic.message.as_str()))
            .collect();
        assert_eq!(
            messages,
            [
                (1, "Expected ',' in Result<T, E> type"),
                (2, "Expected ',' in Result<T, E> type"),
                (3, "Expected '>' in Option<T> type"),
                (3, "Expected '>' in Result<T, E> type"),
            ]
        );
    }

    #[test]
    fn semantic_failures_are_non_blocking_editor_warnings() {
        let diagnostics = diagnose(
            "struct Profile { name: string }\nlet profile := Profile { name: \"Ada\" }\nprint(profile.missing)\n",
        );
        assert!(diagnostics.iter().any(|diagnostic| {
            DiagnosticSeverity::Warning == diagnostic.severity
                && diagnostic.message.contains("missing")
                && diagnostic.code == "KUJOLSP002"
                && diagnostic.line == 3
        }));
    }
}
