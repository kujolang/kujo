use crate::lexer::{self, InterpolatedPart, Token, TokenKind};
use crate::lsp_definition::DefinitionKind;
use crate::parser::Parser;
use std::borrow::Cow;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceLocation {
    pub line: usize,
    pub column: usize,
    pub length: usize,
    pub is_definition: bool,
}

struct SymbolDeclaration {
    kind: DefinitionKind,
    token_index: usize,
    scope: usize,
}

pub fn find_references(
    source: &str,
    line: usize,
    column: usize,
    include_definition: bool,
) -> Vec<ReferenceLocation> {
    let tokens = match lexer::tokenize(source) {
        Ok(tokens) => tokens,
        Err(_) => return Vec::new(),
    };
    find_references_with_tokens(&tokens, line, column, include_definition)
}

pub(crate) fn find_references_with_tokens(
    tokens: &[Token],
    line: usize,
    column: usize,
    include_definition: bool,
) -> Vec<ReferenceLocation> {
    let Some(symbol) = resolve_symbol(tokens, line, column) else {
        return Vec::new();
    };
    matching_tokens(tokens, &symbol)
        .filter_map(|index| reference_location(tokens, &symbol, index, include_definition))
        .collect()
}

pub(crate) fn rename_references(
    tokens: &[Token],
    line: usize,
    column: usize,
    new_name: &str,
) -> Result<Vec<ReferenceLocation>, String> {
    let symbol = resolve_symbol(tokens, line, column)
        .ok_or_else(|| "No rename targets found for symbol under cursor".to_string())?;
    let new_spelling =
        |index| token_has_name(tokens, index, new_name) && !symbol.member_labels[index];
    let mut declarations =
        collect_symbol_declarations(tokens, &symbol.token_scopes, &symbol.scopes, new_spelling);
    let conflict = || format!("Renaming to '{}' would change an existing binding", new_name);
    if declarations.iter().any(|entry| entry.scope == symbol.definition.scope) {
        return Err(conflict());
    }

    let before = DeclarationIndex::new(&declarations, &symbol.scopes);
    let definition_index = symbol.definition.token_index;
    declarations.push(SymbolDeclaration {
        token_index: definition_index,
        scope: symbol.definition.scope,
        kind: symbol.definition.kind.clone(),
    });
    let after = DeclarationIndex::new(&declarations, &symbol.scopes);
    // Check both directions. The renamed references must keep their declaration,
    // and existing uses of the new spelling must keep theirs.
    let mut renamed = matching_tokens(tokens, &symbol).peekable();
    let mut references = Vec::new();
    for (index, scope) in symbol.token_scopes.iter().copied().enumerate() {
        if renamed.next_if(|entry| *entry == index).is_some() {
            if after.resolve(index, scope) != Some(definition_index) {
                return Err(conflict());
            }
            references.extend(reference_location(tokens, &symbol, index, true));
        } else if let TokenKind::InterpolatedString(parts) = &tokens[index].kind {
            let changes_old_binding = symbol.index.resolve(index, scope) == Some(definition_index)
                && interpolation_mentions(parts, symbol.name);
            let changes_new_binding = before.resolve(index, scope) != after.resolve(index, scope)
                && interpolation_mentions(parts, new_name);
            if changes_old_binding || changes_new_binding {
                return Err("Rename would affect a reference inside string interpolation".into());
            }
        } else if new_spelling(index)
            && !is_member_name(tokens, index)
            && before.resolve(index, scope) != after.resolve(index, scope)
        {
            return Err(conflict());
        }
    }
    Ok(references)
}

fn interpolation_mentions(parts: &[InterpolatedPart], name: &str) -> bool {
    let mut pending: Vec<Cow<'_, str>> = parts
        .iter()
        .filter_map(|part| match part {
            InterpolatedPart::Expression(expression) => Some(Cow::Borrowed(expression.as_str())),
            InterpolatedPart::Text(_) => None,
        })
        .collect();
    while let Some(expression) = pending.pop() {
        // Avoid tokenizing expressions with no occurrence of the requested name.
        if !expression.contains(name) {
            continue;
        }
        let tokens = lexer::tokenize_with_diagnostics(&expression).tokens;
        if (0..tokens.len())
            .any(|index| token_has_name(&tokens, index, name) && !is_member_name(&tokens, index))
        {
            return true;
        }
        for token in tokens {
            if let TokenKind::InterpolatedString(parts) = token.kind {
                pending.extend(parts.into_iter().filter_map(|part| match part {
                    InterpolatedPart::Expression(expression) => Some(Cow::Owned(expression)),
                    InterpolatedPart::Text(_) => None,
                }));
            }
        }
    }
    false
}

fn matching_tokens<'a>(
    tokens: &'a [Token],
    symbol: &'a SymbolResolution<'_>,
) -> impl Iterator<Item = usize> + 'a {
    tokens.iter().enumerate().filter_map(move |(index, token)| {
        if !matches!(&token.kind, TokenKind::Identifier(name) if name == symbol.name)
            || is_member_name(tokens, index)
            || symbol.member_labels[index]
        {
            return None;
        }
        let resolved = symbol.index.resolve(index, symbol.token_scopes[index]);
        (resolved == Some(symbol.definition.token_index)).then_some(index)
    })
}

fn reference_location(
    tokens: &[Token],
    symbol: &SymbolResolution<'_>,
    index: usize,
    include_definition: bool,
) -> Option<ReferenceLocation> {
    let token = &tokens[index];
    let column = identifier_start_column(token, symbol.name);
    let is_definition = index == symbol.definition.token_index;
    (column > 0 && (include_definition || !is_definition)).then_some(ReferenceLocation {
        line: token.line,
        column,
        length: symbol.name.chars().count(),
        is_definition,
    })
}

pub(crate) fn definition_at_cursor(
    tokens: &[Token],
    line: usize,
    column: usize,
) -> Option<crate::lsp_definition::DefinitionLocation> {
    let SymbolResolution { name, definition: declaration, .. } =
        resolve_symbol(tokens, line, column)?;
    let token = &tokens[declaration.token_index];
    Some(crate::lsp_definition::DefinitionLocation {
        name: name.to_string(),
        line: token.line,
        column: identifier_start_column(token, name),
        kind: declaration.kind,
    })
}

struct SymbolResolution<'a> {
    name: &'a str,
    token_scopes: Vec<usize>,
    member_labels: Vec<bool>,
    scopes: Vec<Scope>,
    index: DeclarationIndex,
    definition: SymbolDeclaration,
}

fn resolve_symbol(tokens: &[Token], line: usize, column: usize) -> Option<SymbolResolution<'_>> {
    let (target, name) = identifier_at_cursor(tokens, line, column)?;
    let (token_scopes, member_labels, scopes) = collect_scopes(tokens);
    if member_labels[target] {
        return None;
    }
    let declarations = collect_symbol_declarations(tokens, &token_scopes, &scopes, |index| {
        token_has_name(tokens, index, name) && !member_labels[index]
    });
    let index = DeclarationIndex::new(&declarations, &scopes);
    let definition = index.resolve(target, token_scopes[target])?;
    let definition = declarations.into_iter().find(|entry| entry.token_index == definition)?;
    Some(SymbolResolution { name, token_scopes, member_labels, scopes, index, definition })
}

pub(crate) fn identifier_at_cursor(
    tokens: &[Token],
    line: usize,
    column: usize,
) -> Option<(usize, &str)> {
    tokens.iter().enumerate().find_map(|(index, token)| {
        let TokenKind::Identifier(name) = &token.kind else {
            return None;
        };
        let start = identifier_start_column(token, name);
        (token.line == line
            && start > 0
            && start <= column
            && column < token.column
            && !is_member_name(tokens, index))
        .then_some((index, name.as_str()))
    })
}

fn identifier_start_column(token: &Token, name: &str) -> usize {
    token.column.saturating_sub(name.chars().count())
}

fn token_has_name(tokens: &[Token], index: usize, name: &str) -> bool {
    matches!(tokens.get(index), Some(Token { kind: TokenKind::Identifier(candidate), .. }) if candidate == name)
}

fn is_member_name(tokens: &[Token], index: usize) -> bool {
    index.checked_sub(1).is_some_and(|previous| match &tokens[previous].kind {
        TokenKind::Punctuation('.') => true,
        TokenKind::Operator(operator) => matches!(operator.as_str(), "?." | "::"),
        _ => false,
    })
}

#[derive(Clone, Copy)]
struct Scope {
    parent: usize,
    opener: usize,
    field_depth: Option<usize>,
    defines_struct: bool,
}

fn collect_scopes(tokens: &[Token]) -> (Vec<usize>, Vec<bool>, Vec<Scope>) {
    let mut token_scopes = Vec::with_capacity(tokens.len());
    let mut member_labels = vec![false; tokens.len()];
    let mut scopes = vec![Scope { parent: 0, opener: 0, field_depth: None, defines_struct: false }];
    let mut current = 0;
    let mut delimiter_depth = 0usize;
    for (index, token) in tokens.iter().enumerate() {
        token_scopes.push(current);
        let scope = scopes[current];
        if scope.field_depth == Some(delimiter_depth) {
            let starts_field = index.checked_sub(1).is_some_and(|previous| {
                matches!(tokens[previous].kind, TokenKind::Punctuation('{' | ','))
            });
            if starts_field
                && matches!(&token.kind, TokenKind::Identifier(_))
                && is_punctuation(tokens, index + 1, ':')
            {
                member_labels[index] = true;
            }
            if scope.defines_struct && is_keyword(tokens, index, "func") {
                let name = function_name_candidate(tokens, index);
                if matches!(tokens.get(name), Some(Token { kind: TokenKind::Identifier(_), .. })) {
                    member_labels[name] = true;
                }
            }
        }
        match token.kind {
            TokenKind::Punctuation('(' | '[') => delimiter_depth += 1,
            TokenKind::Punctuation(')' | ']') => {
                delimiter_depth = delimiter_depth.saturating_sub(1)
            }
            TokenKind::Punctuation('{') => {
                let after_identifier = index.checked_sub(1).is_some_and(|previous| {
                    matches!(tokens[previous].kind, TokenKind::Identifier(_))
                });
                let defines_struct = after_identifier
                    && index
                        .checked_sub(2)
                        .is_some_and(|keyword| is_keyword(tokens, keyword, "struct"));
                // The parser recognizes an identifier followed by a brace and
                // a 'field:' pair as a struct literal. Plain dictionary keys
                // are expressions, so only mark labels in the struct form.
                let has_fields = defines_struct
                    || (after_identifier
                        && matches!(
                            tokens.get(index + 1),
                            Some(Token { kind: TokenKind::Identifier(_), .. })
                        )
                        && is_punctuation(tokens, index + 2, ':'));
                let child = scopes.len();
                scopes.push(Scope {
                    parent: current,
                    opener: index,
                    field_depth: has_fields.then_some(delimiter_depth),
                    defines_struct,
                });
                current = child;
            }
            TokenKind::Punctuation('}') => current = scope.parent,
            _ => {}
        }
    }
    (token_scopes, member_labels, scopes)
}

fn is_punctuation(tokens: &[Token], index: usize, expected: char) -> bool {
    matches!(tokens.get(index), Some(Token { kind: TokenKind::Punctuation(ch), .. }) if *ch == expected)
}

fn body_scope(scopes: &[Scope], opener: usize) -> Option<usize> {
    scopes[1..].binary_search_by_key(&opener, |scope| scope.opener).ok().map(|index| index + 1)
}

fn collect_symbol_declarations(
    tokens: &[Token],
    token_scopes: &[usize],
    scopes: &[Scope],
    has_name: impl Fn(usize) -> bool,
) -> Vec<SymbolDeclaration> {
    let mut declarations = Vec::new();
    let mut iterable_parser = None;
    let mut add = |token_index, scope, kind| {
        if has_name(token_index) {
            declarations.push(SymbolDeclaration { token_index, scope, kind });
        }
    };

    for (index, token) in tokens.iter().enumerate() {
        let TokenKind::Keyword(keyword) = &token.kind else {
            continue;
        };
        match keyword.as_str() {
            "func" => {
                collect_function_declarations(tokens, index, token_scopes[index], scopes, &mut add)
            }
            "let" if is_keyword(tokens, index + 1, "mut") => {
                // The following 'mut' token handles the declaration.
            }
            "let" | "mut" | "const" => {
                add(index + 1, token_scopes[index], DefinitionKind::Variable);
            }
            "for" if has_name(index + 1) => {
                let parser = iterable_parser.get_or_insert_with(|| Parser::new(tokens.to_vec()));
                if let Some(scope) =
                    parser.for_body_opener(index).and_then(|opener| body_scope(scopes, opener))
                {
                    add(index + 1, scope, DefinitionKind::Variable);
                }
            }
            "except" => {
                if let Some(scope) = body_scope(scopes, index + 2) {
                    add(index + 1, scope, DefinitionKind::Variable);
                }
            }
            _ => {}
        }
    }

    declarations
}

fn function_name_candidate(tokens: &[Token], keyword: usize) -> usize {
    let next = keyword + 1;
    if matches!(tokens.get(next), Some(Token { kind: TokenKind::Operator(op), .. }) if op == "*") {
        next + 1
    } else {
        next
    }
}

fn collect_function_declarations(
    tokens: &[Token],
    function_keyword: usize,
    outer_scope: usize,
    scopes: &[Scope],
    add: &mut impl FnMut(usize, usize, DefinitionKind),
) {
    let mut index = function_name_candidate(tokens, function_keyword);
    if matches!(tokens.get(index), Some(Token { kind: TokenKind::Identifier(_), .. })) {
        add(index, outer_scope, DefinitionKind::Function);
        index += 1;
    }
    if !matches!(tokens.get(index), Some(Token { kind: TokenKind::Punctuation('('), .. })) {
        return;
    }

    let mut parameters = Vec::new();
    let mut expects_parameter = true;
    let mut type_depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(index + 1) {
        match &token.kind {
            TokenKind::Operator(op) if op == "<" => type_depth += 1,
            TokenKind::Operator(op) if op == ">" => type_depth = type_depth.saturating_sub(1),
            TokenKind::Punctuation(',') if type_depth == 0 => expects_parameter = true,
            TokenKind::Identifier(_) if expects_parameter => {
                parameters.push(index);
                expects_parameter = false;
            }
            TokenKind::Keyword(keyword) if keyword == "self" => expects_parameter = false,
            TokenKind::Punctuation(')') => {
                // The grammar allows a single return type token after '->'.
                let mut opener = index + 1;
                if matches!(tokens.get(opener), Some(Token { kind: TokenKind::Operator(op), .. }) if op == "->")
                {
                    opener += 2;
                }
                if let Some(scope) = body_scope(scopes, opener) {
                    for parameter in parameters {
                        add(parameter, scope, DefinitionKind::Parameter);
                    }
                }
                break;
            }
            TokenKind::Punctuation('(' | '{' | '}') => break,
            _ => {}
        }
    }
}

// Index just the selected spelling. Once a child scope opens, the last
// preceding declaration in its ancestors stays constant throughout the child.
struct DeclarationIndex {
    by_scope: Vec<Vec<usize>>,
    inherited_previous: Vec<Option<usize>>,
    fallback: Vec<Option<usize>>,
    definitions: Vec<usize>,
}

impl DeclarationIndex {
    fn new(declarations: &[SymbolDeclaration], scopes: &[Scope]) -> Self {
        let mut by_scope = vec![Vec::new(); scopes.len()];
        let mut definitions = Vec::with_capacity(declarations.len());
        for declaration in declarations {
            by_scope[declaration.scope].push(declaration.token_index);
            definitions.push(declaration.token_index);
        }
        // Parameters are collected before the body and can share a spelling with
        // other declarations. Keep each scope's lookup ordered by token index.
        for entries in &mut by_scope {
            entries.sort_unstable();
        }
        definitions.sort_unstable();

        let mut inherited_previous = vec![None; scopes.len()];
        let mut fallback = vec![None; scopes.len()];
        fallback[0] = by_scope[0].first().copied();
        for (scope, entry) in scopes.iter().enumerate().skip(1) {
            inherited_previous[scope] = Self::preceding(&by_scope[entry.parent], entry.opener)
                .or(inherited_previous[entry.parent]);
            fallback[scope] = match (by_scope[scope].first().copied(), fallback[entry.parent]) {
                (Some(local), Some(outer)) => Some(local.min(outer)),
                (local, outer) => local.or(outer),
            };
        }
        Self { by_scope, inherited_previous, fallback, definitions }
    }

    fn preceding(entries: &[usize], token_index: usize) -> Option<usize> {
        let count = entries.partition_point(|entry| *entry < token_index);
        count.checked_sub(1).map(|index| entries[index])
    }

    fn resolve(&self, token_index: usize, scope: usize) -> Option<usize> {
        // Signature declarations belong to their body scope, but selecting the
        // declaration itself must work from its position in the outer scope.
        if self.definitions.binary_search(&token_index).is_ok() {
            return Some(token_index);
        }
        Self::preceding(&self.by_scope[scope], token_index)
            .or(self.inherited_previous[scope])
            .or(self.fallback[scope])
    }
}

fn is_keyword(tokens: &[Token], token_index: usize, keyword: &str) -> bool {
    match tokens.get(token_index) {
        Some(Token { kind: TokenKind::Keyword(current_keyword), .. }) => current_keyword == keyword,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::find_references;

    #[test]
    fn finds_all_function_references_including_definition() {
        let source = [
            "func greet(name) {",
            "    return name",
            "}",
            "let first := greet(\"kujo\")",
            "let second := greet(\"lang\")",
        ]
        .join("\n");

        let references = find_references(&source, 4, 16, true);
        let positions: Vec<(usize, usize, bool)> = references
            .iter()
            .map(|location| (location.line, location.column, location.is_definition))
            .collect();

        assert_eq!(positions, vec![(1, 6, true), (4, 14, false), (5, 15, false)]);
    }

    #[test]
    fn excludes_definition_when_requested() {
        let source = [
            "func greet(name) {",
            "    return name",
            "}",
            "let first := greet(\"kujo\")",
            "let second := greet(\"lang\")",
        ]
        .join("\n");

        let references = find_references(&source, 4, 16, false);
        let positions: Vec<(usize, usize, bool)> = references
            .iter()
            .map(|location| (location.line, location.column, location.is_definition))
            .collect();

        assert_eq!(positions, vec![(4, 14, false), (5, 15, false)]);
    }

    #[test]
    fn keeps_shadowed_variables_scoped_to_selected_definition() {
        let source = [
            "let value := 1",
            "func show() {",
            "    let value := 2",
            "    print(value)",
            "}",
            "print(value)",
        ]
        .join("\n");

        let inner_references = find_references(&source, 4, 12, true);
        let inner_positions: Vec<(usize, usize, bool)> = inner_references
            .iter()
            .map(|location| (location.line, location.column, location.is_definition))
            .collect();
        assert_eq!(inner_positions, vec![(3, 9, true), (4, 11, false)]);

        let outer_references = find_references(&source, 6, 7, true);
        let outer_positions: Vec<(usize, usize, bool)> = outer_references
            .iter()
            .map(|location| (location.line, location.column, location.is_definition))
            .collect();
        assert_eq!(outer_positions, vec![(1, 5, true), (6, 7, false)]);
    }

    #[test]
    fn parameter_references_include_the_signature_definition() {
        let source = ["func greet(name) {", "    return name", "}"].join("\n");

        let references = find_references(&source, 2, 12, true);
        let positions: Vec<(usize, usize, bool)> = references
            .iter()
            .map(|location| (location.line, location.column, location.is_definition))
            .collect();

        assert_eq!(positions, vec![(1, 12, true), (2, 12, false)]);
    }

    #[test]
    fn resolves_outer_bindings_across_many_nested_scopes() {
        let depth = 512;
        let source = format!(
            "let value := 1\n{}print(value)\n{}print(value)",
            "{\n".repeat(depth),
            "}\n".repeat(depth),
        );
        let references = find_references(&source, depth + 2, 7, true);
        let lines: Vec<_> = references.iter().map(|reference| reference.line).collect();
        assert_eq!(lines, [1, depth + 2, depth * 2 + 3]);
    }

    #[test]
    fn returns_empty_when_cursor_is_not_symbol_reference() {
        let source = "let value := 1\nprint(value)\n";
        assert!(find_references(source, 1, 10, true).is_empty());
        assert!(find_references(source, 2, 1, true).is_empty());
    }
}
