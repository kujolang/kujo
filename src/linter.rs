use crate::lexer::{self, InterpolatedPart, Token, TokenKind};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LintFix {
    pub description: String,
    pub replacement_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LintIssue {
    pub column: usize,
    pub fix: Option<LintFix>,
    pub line: usize,
    pub message: String,
    pub rule_id: String,
    pub severity: LintSeverity,
}

pub fn lint_source(source: &str) -> Vec<LintIssue> {
    let mut issues = Vec::new();
    match lexer::tokenize(source) {
        Ok(tokens) => {
            issues.extend(check_unreachable_code(source, &tokens));
            issues.extend(check_obvious_type_mismatches(&tokens));
            issues.extend(check_missing_error_handling_patterns(&tokens));
            issues.extend(check_unused_variables(source, tokens));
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
    issues.sort_by(|a, b| (a.line, a.column, &a.rule_id).cmp(&(b.line, b.column, &b.rule_id)));
    issues
}

pub fn apply_safe_fixes(source: &str, issues: &[LintIssue]) -> String {
    let mut fixes_by_line = HashMap::<usize, Vec<_>>::new();
    for issue in issues {
        if let Some(fix) = &issue.fix {
            fixes_by_line.entry(issue.line).or_default().push((issue, fix));
        }
    }

    let mut output = String::with_capacity(source.len());
    for (index, (line, ending)) in lexer::source_lines(source).enumerate() {
        match fixes_by_line.get(&(index + 1)).map(Vec::as_slice) {
            Some([(_, fix)]) => output.push_str(&fix.replacement_line),
            Some(fixes @ [(_, first), ..]) => {
                if let Some(edits) = unused_prefix_offsets(line, fixes) {
                    let mut start = 0;
                    for offset in edits {
                        output.push_str(&line[start..offset]);
                        output.push('_');
                        start = offset;
                    }
                    output.push_str(&line[start..]);
                } else {
                    output.push_str(&first.replacement_line);
                }
            }
            _ => output.push_str(line),
        }
        output.push_str(ending);
    }
    output
}

fn unused_prefix_offsets(line: &str, fixes: &[(&LintIssue, &LintFix)]) -> Option<Vec<usize>> {
    let mut offsets = Vec::with_capacity(fixes.len());
    for (issue, fix) in fixes {
        if issue.rule_id != "unused-variable" {
            return None;
        }
        let (offset, _) = line.char_indices().nth(issue.column.checked_sub(1)?)?;
        let (prefix, tail) = line.split_at(offset);
        // Compose only verified insertions made against the original line.
        if fix.replacement_line.strip_prefix(prefix).and_then(|s| s.strip_prefix('_')) != Some(tail)
        {
            return None;
        }
        offsets.push(offset);
    }
    offsets.sort_unstable();
    offsets.dedup();
    Some(offsets)
}

fn interpolation_identifiers(tokens: &[Token]) -> HashSet<String> {
    fn expressions(parts: &[InterpolatedPart]) -> impl Iterator<Item = &str> {
        parts.iter().filter_map(|part| match part {
            InterpolatedPart::Expression(expression) => Some(expression.as_str()),
            InterpolatedPart::Text(_) => None,
        })
    }

    let mut pending: Vec<std::borrow::Cow<'_, str>> = tokens
        .iter()
        .filter_map(|token| match &token.kind {
            TokenKind::InterpolatedString(parts) => Some(parts),
            _ => None,
        })
        .flat_map(|parts| expressions(parts))
        .map(std::borrow::Cow::Borrowed)
        .collect();
    let mut names = HashSet::new();
    while let Some(expression) = pending.pop() {
        for token in lexer::tokenize_with_diagnostics(&expression).tokens {
            match token.kind {
                TokenKind::Identifier(name) => {
                    names.insert(name);
                }
                TokenKind::InterpolatedString(parts) => {
                    pending.extend(parts.into_iter().filter_map(|part| match part {
                        InterpolatedPart::Expression(expression) => {
                            Some(std::borrow::Cow::Owned(expression))
                        }
                        InterpolatedPart::Text(_) => None,
                    }));
                }
                _ => {}
            }
        }
    }
    names
}

fn check_unused_variables(source: &str, tokens: Vec<Token>) -> Vec<LintIssue> {
    struct UnusedBinding {
        name: String,
        line: usize,
        column: usize,
        byte_offset: usize,
        can_prefix: bool,
    }

    let mut usage_counts: HashMap<&str, usize> = HashMap::new();
    let mut has_exports = false;
    for token in &tokens {
        match &token.kind {
            TokenKind::Identifier(name) => *usage_counts.entry(name.as_str()).or_insert(0) += 1,
            TokenKind::Keyword(keyword) if keyword == "export" => has_exports = true,
            _ => {}
        }
    }
    let interpolated = interpolation_identifiers(&tokens);
    let mut candidates = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        let declaration = match &token.kind {
            TokenKind::Keyword(keyword) if matches!(keyword.as_str(), "let" | "mut" | "const") => {
                tokens.get(index + 1)
            }
            _ => continue,
        };
        let Some(Token { kind: TokenKind::Identifier(name), line, column, byte_offset }) =
            declaration
        else {
            continue;
        };
        if name.starts_with('_')
            || interpolated.contains(name)
            || usage_counts.get(name.as_str()).copied().unwrap_or(0) > 1
        {
            continue;
        }

        let name_length = name.chars().count();
        let replacement = format!("_{name}");
        candidates.push(UnusedBinding {
            name: name.clone(),
            line: *line,
            column: column.saturating_sub(name_length),
            byte_offset: *byte_offset,
            can_prefix: name_length < lexer::MAX_IDENTIFIER_LENGTH
                && !usage_counts.contains_key(replacement.as_str())
                && !interpolated.contains(&replacement),
        });
    }

    let (exported, syntax_valid) = if has_exports && !candidates.is_empty() {
        // Validate every statement with the runtime parser and retain only
        // the exports needed to protect externally visible names.
        let parsed = crate::parser::Parser::new(tokens).parse_export_statements();
        let exported = crate::module::ModuleLoader::collect_exported_symbol_names(&parsed.stmts)
            .into_iter()
            .collect::<HashSet<_>>();
        (exported, parsed.diagnostics.is_empty())
    } else {
        (HashSet::new(), true)
    };

    let mut source_lines = lexer::source_lines(source)
        .scan(0, |offset, (line, ending)| {
            let start = *offset;
            *offset += line.len() + ending.len();
            Some((start, line))
        })
        .enumerate()
        .peekable();
    candidates
        .into_iter()
        .filter(|binding| !exported.contains(&binding.name))
        .map(|binding| {
            // A recovered export may be missing from the parsed program.
            let fix = if syntax_valid && binding.can_prefix {
                // Candidate declarations arrive in source order. Retain one
                // line so several candidates on it can share the same scan.
                while source_lines.peek().is_some_and(|(index, _)| index + 1 < binding.line) {
                    source_lines.next();
                }
                source_lines.peek().filter(|(index, _)| index + 1 == binding.line).and_then(
                    |(_, (start, original))| {
                        let offset = binding.byte_offset.checked_sub(*start)?;
                        let prefix = original.get(..offset)?;
                        let tail = original.get(offset..)?;
                        Some(LintFix {
                            replacement_line: format!("{prefix}_{tail}"),
                            description: "Prefix unused variable with '_' to mark as intentional"
                                .to_string(),
                        })
                    },
                )
            } else {
                None
            };
            LintIssue {
                rule_id: "unused-variable".to_string(),
                line: binding.line,
                column: binding.column,
                severity: LintSeverity::Warning,
                message: format!("Variable '{}' is declared but never used", binding.name),
                fix,
            }
        })
        .collect()
}

fn check_unreachable_code(source: &str, tokens: &[Token]) -> Vec<LintIssue> {
    let mut previous_line = 0;
    let has_terminator = tokens.iter().any(|token| {
        let starts_line = token.line != previous_line;
        previous_line = token.line;
        starts_line
            && matches!(&token.kind, TokenKind::Keyword(keyword)
                if matches!(keyword.as_str(), "return" | "break" | "continue"))
    });
    if !has_terminator {
        return Vec::new();
    }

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

    for (index, (line, _)) in lexer::source_lines(source).enumerate() {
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

fn check_obvious_type_mismatches(tokens: &[Token]) -> Vec<LintIssue> {
    const MESSAGES: [&str; 3] = [
        "Obvious type mismatch: int annotation assigned a string literal",
        "Obvious type mismatch: float annotation assigned a string literal",
        "Obvious type mismatch: bool annotation assigned numeric literal",
    ];

    let mut issues = Vec::new();
    let mut flagged_line = 0;
    let mut seen = [false; MESSAGES.len()];
    for window in tokens.windows(7) {
        let [declaration, binding, colon, annotation, assignment, value, next] = window else {
            continue;
        };
        if !matches!(&declaration.kind, TokenKind::Keyword(keyword) if keyword == "let")
            || !matches!(binding.kind, TokenKind::Identifier(_))
            || !matches!(colon.kind, TokenKind::Punctuation(':'))
            || !matches!(&assignment.kind, TokenKind::Operator(operator) if operator == ":=")
            || value.line != declaration.line
            // These tokens may continue the initializer on this or the next line.
            || matches!(next.kind, TokenKind::Operator(_) | TokenKind::Punctuation('(' | '[' | '.'))
        {
            continue;
        }
        let TokenKind::Keyword(annotation) = &annotation.kind else {
            continue;
        };
        let rule = match (annotation.as_str(), &value.kind) {
            ("int", TokenKind::String(_) | TokenKind::InterpolatedString(_)) => 0,
            ("float", TokenKind::String(_) | TokenKind::InterpolatedString(_)) => 1,
            ("bool", TokenKind::Int(_) | TokenKind::Float(_)) => 2,
            _ => continue,
        };
        if flagged_line != declaration.line {
            flagged_line = declaration.line;
            seen.fill(false);
        }
        if !seen[rule] {
            seen[rule] = true;
            issues.push(LintIssue {
                rule_id: "obvious-type-mismatch".to_string(),
                line: flagged_line,
                column: 1,
                severity: LintSeverity::Error,
                message: MESSAGES[rule].to_string(),
                fix: None,
            });
        }
    }
    issues.sort_by_key(|issue| {
        (issue.line, MESSAGES.iter().position(|message| *message == issue.message))
    });
    issues
}

fn check_missing_error_handling_patterns(tokens: &[Token]) -> Vec<LintIssue> {
    let fallible_name = |token: &Token| {
        matches!(&token.kind, TokenKind::Identifier(name)
            if matches!(name.as_str(), "read_file" | "http_get" | "parse_json"))
    };
    if !tokens.iter().any(fallible_name) {
        return Vec::new();
    }

    let mut issues = Vec::new();
    let mut brace_depth = 0_i64;
    let mut try_depths = Vec::new();
    let mut previous_try_line = None;
    let mut remaining = tokens;

    while let Some(first) = remaining.first() {
        let line = first.line;
        let count = remaining.iter().take_while(|token| token.line == line).count();
        let (line_tokens, after_line) = remaining.split_at(count);
        remaining = after_line;

        let starts_try = matches!(&first.kind, TokenKind::Keyword(keyword) if keyword == "try");
        let handled_by_block = !try_depths.is_empty();
        let handled_inline = starts_try
            || line_tokens.iter().any(|token| {
                matches!(&token.kind,
                TokenKind::Operator(op) if matches!(op.as_str(), "?" | "??" | "?."))
                    || matches!(&token.kind, TokenKind::Keyword(keyword) if keyword == "except")
            });
        if !handled_by_block
            && !handled_inline
            && previous_try_line != line.checked_sub(1)
            && line_tokens.iter().enumerate().any(|(index, token)| {
                let previous = index.checked_sub(1).map(|index| &line_tokens[index].kind);
                fallible_name(token)
                    && matches!(
                        line_tokens
                            .get(index + 1)
                            .or_else(|| remaining.first())
                            .map(|token| &token.kind),
                        Some(TokenKind::Punctuation('('))
                    )
                    && !matches!(previous, Some(TokenKind::Punctuation('.')))
                    && !matches!(previous, Some(TokenKind::Keyword(keyword)) if keyword == "func")
            })
        {
            issues.push(LintIssue {
                rule_id: "missing-error-handling-pattern".to_string(),
                line,
                column: 1,
                severity: LintSeverity::Warning,
                message: "Potentially fallible call without explicit error-handling pattern"
                    .to_string(),
                fix: None,
            });
        }

        let mut opening_try = starts_try;
        for token in line_tokens {
            match token.kind {
                TokenKind::Punctuation('{') => {
                    brace_depth += 1;
                    if opening_try {
                        try_depths.push(brace_depth);
                        opening_try = false;
                    }
                }
                TokenKind::Punctuation('}') => {
                    brace_depth -= 1;
                    while try_depths.last().is_some_and(|depth| brace_depth < *depth) {
                        try_depths.pop();
                    }
                }
                _ => {}
            }
        }
        previous_try_line = starts_try.then_some(line);
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::{apply_safe_fixes, lint_source};

    #[test]
    fn lint_fixes_mixed_newlines_using_lexer_line_boundaries() {
        let source = "print(1)\rlet unused := 1\r\nlet kept := 2\nprint(kept)\r";
        let issues = lint_source(source);
        let unused = issues.iter().find(|issue| issue.rule_id == "unused-variable").unwrap();
        assert_eq!(unused.line, 2);
        assert!(unused.fix.is_some());
        assert_eq!(
            apply_safe_fixes(source, &issues),
            "print(1)\rlet _unused := 1\r\nlet kept := 2\nprint(kept)\r"
        );
    }

    #[test]
    fn lint_checks_complete_literal_initializers() {
        let source = concat!(
            "let comparison: bool := 1 == 1\n",
            "let multiline: bool := 1\n== 1\n",
            "let length: int := \"abc\".len()\n",
            "let mismatch: bool := 1\n",
        );
        let issues = lint_source(source);
        let mismatch: Vec<_> =
            issues.iter().filter(|issue| issue.rule_id == "obvious-type-mismatch").collect();
        assert_eq!(mismatch.len(), 1);
        assert_eq!(mismatch[0].line, 5);
    }

    #[test]
    fn lint_reports_unused_variable_and_offers_fix() {
        let source = "let value := 1\nprint(1)\n";
        let issues = lint_source(source);

        assert!(issues.iter().any(|issue| issue.rule_id == "unused-variable"));
        let fixed = apply_safe_fixes(source, &issues);
        assert!(fixed.contains("let _value := 1"));
    }

    #[test]
    fn autofix_edits_only_the_identifier_and_preserves_line_endings() {
        let source = concat!(
            "print(\"let value 🐕\"); let value := 1\r\n",
            "const extra := 2\n",
            "let   final_value := 3",
        );
        assert_eq!(
            apply_safe_fixes(source, &lint_source(source)),
            concat!(
                "print(\"let value 🐕\"); let _value := 1\r\n",
                "const _extra := 2\n",
                "let   _final_value := 3",
            )
        );
    }

    #[test]
    fn autofix_combines_several_unused_declarations_on_one_line() {
        let source = "export let public := 0; let café := 1; mut second := 2\r\n";
        let issues = lint_source(source);
        assert_eq!(issues.len(), 2, "{issues:?}");
        assert_eq!(
            apply_safe_fixes(source, &issues),
            "export let public := 0; let _café := 1; mut _second := 2\r\n",
        );
    }

    #[test]
    fn autofix_preserves_interpolated_and_exported_names_and_avoids_collisions() {
        let source = concat!(
            "let name := \"Ada\"\r\n",
            "print(\"${name}\")\r\n",
            "export let total := 1\r\n",
            "export const other := 2\r\n",
            "let _count := 2\r\n",
            "let count := 3\r\n",
        );
        let issues = lint_source(source);
        assert_eq!(apply_safe_fixes(source, &issues), source);
        let unused: Vec<_> =
            issues.iter().filter(|issue| issue.rule_id == "unused-variable").collect();
        assert_eq!(unused.len(), 1, "{issues:?}");
        assert!(unused[0].message.contains("'count'"));
        assert!(unused[0].fix.is_none());
    }

    #[test]
    fn autofix_validates_exports_and_keeps_private_mutable_bindings_fixable() {
        let source =
            "export mut amount := 3\r\nexport let [first, ...rest] := [1, 2]\r\nmut local := 4\r\n";
        let issues = lint_source(source);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert_eq!(
            apply_safe_fixes(source, &issues),
            "export mut amount := 3\r\nexport let [first, ...rest] := [1, 2]\r\nmut _local := 4\r\n",
        );

        let incomplete = "export func helper() {\n}\nmut local := 4\nlet broken :=\n";
        let issues = lint_source(incomplete);
        assert!(issues.iter().any(|issue| issue.message.contains("'local'")));
        assert_eq!(apply_safe_fixes(incomplete, &issues), incomplete);
    }

    #[test]
    fn lint_distinguishes_typed_declarations_from_comments_and_strings() {
        let source = concat!(
            "# let comment: int := \"ignored\"\n",
            "print(\"let text: int := \\\"ignored\\\"\")\n",
            "let actual: int := \"wrong\"\n",
        );
        let mismatches: Vec<_> = lint_source(source)
            .into_iter()
            .filter(|issue| issue.rule_id == "obvious-type-mismatch")
            .map(|issue| issue.line)
            .collect();
        assert_eq!(mismatches, [3]);
    }

    #[test]
    fn autofix_does_not_exceed_the_identifier_length_limit() {
        let name = "a".repeat(crate::lexer::MAX_IDENTIFIER_LENGTH);
        let source = format!("let {name} := 1\n");
        let issues = lint_source(&source);
        assert_eq!(issues.len(), 1);
        assert!(issues[0].fix.is_none());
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
    fn lint_uses_tokens_for_fallible_calls_and_braces() {
        let source = concat!(
            "# read_file(\"ignored\")\n",
            "print(\"http_get(\")\n",
            "try {\n",
            "    print(\"}\")\n",
            "    read_file(\"handled\")\n",
            "} except err { print(err) }\n",
            "parse_json (\"{}\");\n",
            "tools.read_file(\"method\")\n",
            "read_file(\"literal ? is not handling\")\n",
        );
        let lines: Vec<_> = lint_source(source)
            .into_iter()
            .filter(|issue| issue.rule_id == "missing-error-handling-pattern")
            .map(|issue| issue.line)
            .collect();
        assert_eq!(lines, [7, 9]);
    }

    #[test]
    fn lint_reports_missing_error_handling_pattern() {
        let source = "let content := read_file(\"missing.txt\")\n";
        let issues = lint_source(source);
        assert!(issues.iter().any(|issue| issue.rule_id == "missing-error-handling-pattern"));
    }
}
