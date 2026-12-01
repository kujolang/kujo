use crate::lexer::{self, Token, TokenKind};
use regex::RegexSet;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LintSeverity {
    Warning,
    Error,
}

impl LintSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            LintSeverity::Warning => "warning",
            LintSeverity::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintFix {
    pub replacement_line: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintIssue {
    pub rule_id: String,
    pub line: usize,
    pub column: usize,
    pub severity: LintSeverity,
    pub message: String,
    pub fix: Option<LintFix>,
}

pub fn lint_source(source: &str) -> Vec<LintIssue> {
    let mut issues = Vec::new();
    match lexer::tokenize(source) {
        Ok(tokens) => {
            issues.extend(check_unused_variables(source, &tokens));
            issues.extend(check_unreachable_code(source, &tokens));
        }
        Err(diagnostics) => {
            issues.extend(diagnostics.into_iter().map(|diagnostic| LintIssue {
                rule_id: "lexer-error".to_string(),
                line: diagnostic.line,
                column: diagnostic.column,
                severity: LintSeverity::Error,
                message: diagnostic.message,
                fix: None,
            }));
        }
    }
    issues.extend(check_obvious_type_mismatches(source));
    issues.extend(check_missing_error_handling_patterns(source));
    issues.sort_by(|a, b| (a.line, a.column, &a.rule_id).cmp(&(b.line, b.column, &b.rule_id)));
    issues
}

pub fn apply_safe_fixes(source: &str, issues: &[LintIssue]) -> String {
    let mut replacement_by_line = HashMap::new();
    for issue in issues {
        if let Some(fix) = &issue.fix {
            replacement_by_line.entry(issue.line).or_insert(fix.replacement_line.as_str());
        }
    }

    let mut output = String::with_capacity(source.len());
    for (index, line) in source.lines().enumerate() {
        if index != 0 {
            output.push('\n');
        }
        output.push_str(replacement_by_line.get(&(index + 1)).copied().unwrap_or(line));
    }
    if source.ends_with('\n') {
        output.push('\n');
    }
    output
}

fn check_unused_variables(source: &str, tokens: &[Token]) -> Vec<LintIssue> {
    let mut source_lines = None;

    let mut usage_counts: HashMap<&str, usize> = HashMap::new();
    let mut declarations: Vec<(&str, usize, usize)> = Vec::new();

    for token in tokens.iter() {
        if let TokenKind::Identifier(name) = &token.kind {
            *usage_counts.entry(name.as_str()).or_insert(0) += 1;
        }
    }

    let mut index = 0;
    while index < tokens.len() {
        if matches!(&tokens[index].kind, TokenKind::Keyword(k) if k == "let") {
            let mut decl_index = index + 1;
            if matches!(tokens.get(decl_index).map(|t| &t.kind), Some(TokenKind::Keyword(k)) if k == "mut")
            {
                decl_index += 1;
            }
            if let Some(token) = tokens.get(decl_index) {
                if let TokenKind::Identifier(name) = &token.kind {
                    declarations.push((
                        name.as_str(),
                        token.line,
                        token.column.saturating_sub(name.chars().count()),
                    ));
                }
            }
        } else if matches!(&tokens[index].kind, TokenKind::Keyword(k) if k == "const") {
            if let Some(token) = tokens.get(index + 1) {
                if let TokenKind::Identifier(name) = &token.kind {
                    declarations.push((
                        name.as_str(),
                        token.line,
                        token.column.saturating_sub(name.chars().count()),
                    ));
                }
            }
        }
        index += 1;
    }

    let mut issues = Vec::new();
    for (name, line, column) in declarations.into_iter() {
        if name.starts_with('_') {
            continue;
        }

        if usage_counts.get(name).copied().unwrap_or(0) <= 1 {
            let replacement_line = source_lines
                .get_or_insert_with(|| source.lines().collect::<Vec<_>>())
                .get(line.saturating_sub(1))
                .map(|original| {
                    let needle = format!("let {}", name);
                    if original.contains(&needle) {
                        original.replacen(&needle, &format!("let _{}", name), 1)
                    } else {
                        original.to_string()
                    }
                })
                .unwrap_or_default();

            issues.push(LintIssue {
                rule_id: "unused-variable".to_string(),
                line,
                column,
                severity: LintSeverity::Warning,
                message: format!("Variable '{}' is declared but never used", name),
                fix: Some(LintFix {
                    replacement_line,
                    description: "Prefix unused variable with '_' to mark as intentional"
                        .to_string(),
                }),
            });
        }
    }

    issues
}

fn check_unreachable_code(source: &str, tokens: &[Token]) -> Vec<LintIssue> {
    #[derive(Clone, Default)]
    struct LineFacts {
        brace_opens: usize,
        brace_closes: usize,
        terminator: bool,
        multiline_expression_end: Option<usize>,
        saw_token: bool,
    }

    let mut facts_by_line: HashMap<usize, LineFacts> = HashMap::new();
    let mut delimiters: [Vec<Option<usize>>; 3] = Default::default();
    let mut preceding_terminator = None;
    for token in tokens {
        let terminator = preceding_terminator.take();
        let facts = facts_by_line.entry(token.line).or_default();
        let is_first_token = !facts.saw_token;
        facts.saw_token = true;
        match &token.kind {
            TokenKind::Punctuation('{') => {
                facts.brace_opens += 1;
                delimiters[0].push(terminator);
            }
            TokenKind::Punctuation('[') => delimiters[1].push(terminator),
            TokenKind::Punctuation('(') => delimiters[2].push(terminator),
            TokenKind::Punctuation(closing @ ('}' | ']' | ')')) => {
                let index = match closing {
                    '}' => {
                        facts.brace_closes += 1;
                        0
                    }
                    ']' => 1,
                    _ => 2,
                };
                // Each delimiter kind historically matched independently, including
                // malformed mixtures in an incomplete editor buffer.
                if let Some(line) = delimiters[index].pop().flatten() {
                    if token.line > line {
                        facts_by_line.entry(line).or_default().multiline_expression_end =
                            Some(token.line);
                    }
                }
            }
            TokenKind::Keyword(keyword)
                if is_first_token
                    && matches!(keyword.as_str(), "return" | "break" | "continue") =>
            {
                facts.terminator = true;
                preceding_terminator = Some(token.line);
            }
            _ => {}
        }
    }

    let mut issues = Vec::new();
    let mut nesting_depth: i64 = 0;
    let mut unreachable_at_depth: Option<i64> = None;
    let mut pending_expression: Option<(i64, usize)> = None;

    for (index, line) in source.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }

        let facts = facts_by_line.get(&line_number).cloned().unwrap_or_default();
        let old_depth = nesting_depth;
        let new_depth = old_depth + facts.brace_opens as i64 - facts.brace_closes as i64;

        let closes_unreachable_block =
            unreachable_at_depth.is_some_and(|base| facts.brace_closes > 0 && new_depth <= base);
        let inside_pending_expression =
            pending_expression.is_some_and(|(_, end_line)| line_number <= end_line);
        if unreachable_at_depth.is_some() && !closes_unreachable_block && !inside_pending_expression
        {
            issues.push(LintIssue {
                rule_id: "unreachable-code".to_string(),
                line: line_number,
                column: 1,
                severity: LintSeverity::Warning,
                message: "Statement appears unreachable after control-flow terminator".to_string(),
                fix: None,
            });
        }

        if let Some((base_depth, end_line)) = pending_expression {
            if line_number >= end_line {
                pending_expression = None;
                unreachable_at_depth = Some(base_depth);
            }
        } else if facts.terminator {
            if let Some(end_line) = facts.multiline_expression_end {
                if end_line > line_number {
                    pending_expression = Some((old_depth, end_line));
                } else {
                    unreachable_at_depth = Some(old_depth);
                }
            } else {
                unreachable_at_depth = Some(old_depth);
            }
        }

        nesting_depth = new_depth.max(0);
        if closes_unreachable_block {
            unreachable_at_depth = None;
        }
        if nesting_depth < 0 {
            nesting_depth = 0;
        }
    }

    issues
}

fn check_obvious_type_mismatches(source: &str) -> Vec<LintIssue> {
    static RULES: LazyLock<RegexSet> = LazyLock::new(|| {
        RegexSet::new([
            r#"let\s+[A-Za-z_][A-Za-z0-9_]*\s*:\s*int\s*:=\s*""#,
            r#"let\s+[A-Za-z_][A-Za-z0-9_]*\s*:\s*float\s*:=\s*""#,
            r"let\s+[A-Za-z_][A-Za-z0-9_]*\s*:\s*bool\s*:=\s*[0-9]",
        ])
        .expect("type mismatch rules must compile")
    });
    const MESSAGES: [&str; 3] = [
        "Obvious type mismatch: int annotation assigned a string literal",
        "Obvious type mismatch: float annotation assigned a string literal",
        "Obvious type mismatch: bool annotation assigned numeric literal",
    ];

    let mut issues = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if !line.contains("let") {
            continue;
        }
        for rule in RULES.matches(line).iter() {
            issues.push(LintIssue {
                rule_id: "obvious-type-mismatch".to_string(),
                line: index + 1,
                column: 1,
                severity: LintSeverity::Error,
                message: MESSAGES[rule].to_string(),
                fix: None,
            });
        }
    }

    issues
}

fn check_missing_error_handling_patterns(source: &str) -> Vec<LintIssue> {
    let mut issues = Vec::new();
    let mut brace_depth = 0_i32;
    let mut try_depths: Vec<i32> = Vec::new();
    let mut previous_starts_try = false;

    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let line_number = index + 1;

        if trimmed.starts_with("try") && trimmed.contains('{') {
            try_depths.push(brace_depth + 1);
        }

        let has_error_prone_call = trimmed.contains("read_file(")
            || trimmed.contains("http_get(")
            || trimmed.contains("parse_json(");
        if has_error_prone_call {
            let handled_inline =
                trimmed.starts_with("try") || trimmed.contains("?") || trimmed.contains("except");
            let handled_by_block = try_depths.first().is_some_and(|depth| brace_depth >= *depth);
            if !handled_inline && !handled_by_block && !previous_starts_try {
                issues.push(LintIssue {
                    rule_id: "missing-error-handling-pattern".to_string(),
                    line: line_number,
                    column: 1,
                    severity: LintSeverity::Warning,
                    message: "Potentially fallible call without explicit error-handling pattern"
                        .to_string(),
                    fix: None,
                });
            }
        }

        for byte in line.bytes() {
            match byte {
                b'{' => brace_depth += 1,
                b'}' => brace_depth -= 1,
                _ => {}
            }
        }
        // Every retained depth is at most the current depth at the start of
        // the next line, so new try depths append in increasing order.
        while try_depths.last().is_some_and(|depth| brace_depth < *depth) {
            try_depths.pop();
        }
        previous_starts_try = trimmed.starts_with("try");
    }

    issues
}

#[cfg(test)]
mod tests {
    use super::{apply_safe_fixes, lint_source};

    #[test]
    fn lint_reports_unused_variable_and_offers_fix() {
        let source = "let value := 1\nprint(1)\n";
        let issues = lint_source(source);

        assert!(issues.iter().any(|issue| issue.rule_id == "unused-variable"));
        let fixed = apply_safe_fixes(source, &issues);
        assert!(fixed.contains("let _value := 1"));
    }

    #[test]
    fn lint_recognizes_fallible_calls_inside_multiline_try_blocks() {
        let source = "try {\n    let value := parse_json(read_file(\"data.json\"))\n    print(value)\n} except err {\n    print(err)\n}\n";
        let issues = lint_source(source);
        assert!(!issues.iter().any(|issue| issue.rule_id == "missing-error-handling-pattern"));
    }

    #[test]
    fn lint_reports_unreachable_code() {
        let source = ["func test() {", "    return 1", "    print(2)", "}"].join("\n");
        let issues = lint_source(&source);
        assert!(issues.iter().any(|issue| issue.rule_id == "unreachable-code"));
    }

    #[test]
    fn lint_does_not_report_returned_multiline_dictionary_as_unreachable() {
        let source = [
            "func make() {",
            "    return {",
            "        \"ok\": true,",
            "        \"value\": 1",
            "    }",
            "}",
        ]
        .join("\n");
        let issues = lint_source(&source);
        assert!(!issues.iter().any(|issue| issue.rule_id == "unreachable-code"));
    }

    #[test]
    fn lint_reports_obvious_type_mismatch() {
        let source = "let count: int := \"oops\"\n";
        let issues = lint_source(source);
        assert!(issues.iter().any(|issue| issue.rule_id == "obvious-type-mismatch"));
    }

    #[test]
    fn lint_preserves_line_order_and_the_previous_line_try_heuristic() {
        let source = concat!(
            "try\r\n",
            "read_file(\"first\")\r\n",
            "try\r\n",
            "\r\n",
            "read_file(\"second\")\r\n",
            "let a: int := \"x\"; let b: float := \"y\"; let c: bool := 1",
        );
        let issues = lint_source(source);
        let flagged_lines: Vec<_> = issues
            .iter()
            .filter(|issue| issue.rule_id == "missing-error-handling-pattern")
            .map(|issue| issue.line)
            .collect();
        assert_eq!(flagged_lines, [5]);
        let mismatches: Vec<_> = issues
            .iter()
            .filter(|issue| issue.rule_id == "obvious-type-mismatch")
            .map(|issue| issue.message.split_whitespace().nth(3).unwrap())
            .collect();
        assert_eq!(mismatches, ["int", "float", "bool"]);
    }

    #[test]
    fn lint_tracks_nested_delimiters_until_the_return_expression_closes() {
        let source = "func build() {\nreturn [\n{\"field\": (1)},\n[2]\n]\nprint(3)\n}\n";
        let issues = lint_source(source);
        let unreachable: Vec<_> = issues
            .iter()
            .filter(|issue| issue.rule_id == "unreachable-code")
            .map(|issue| issue.line)
            .collect();
        assert_eq!(unreachable, [6]);
    }

    #[test]
    fn lint_reports_missing_error_handling_pattern() {
        let source = "let content := read_file(\"missing.txt\")\n";
        let issues = lint_source(source);
        assert!(issues.iter().any(|issue| issue.rule_id == "missing-error-handling-pattern"));
    }
}
