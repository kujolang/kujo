use crate::lexer::{self, Token};
use crate::lsp_references;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinitionKind {
    Function,
    Variable,
    Parameter,
}

impl DefinitionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            DefinitionKind::Function => "function",
            DefinitionKind::Variable => "variable",
            DefinitionKind::Parameter => "parameter",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionLocation {
    pub name: String,
    pub line: usize,
    pub column: usize,
    pub kind: DefinitionKind,
}

pub fn find_definition(source: &str, line: usize, column: usize) -> Option<DefinitionLocation> {
    if line == 0 || column == 0 {
        return None;
    }

    let tokens = lexer::tokenize(source).ok()?;
    find_definition_with_tokens(&tokens, line, column)
}

pub(crate) fn find_definition_with_tokens(
    tokens: &[Token],
    line: usize,
    column: usize,
) -> Option<DefinitionLocation> {
    lsp_references::definition_at_cursor(tokens, line, column)
}

#[cfg(test)]
mod tests {
    use super::{find_definition, DefinitionKind};

    #[test]
    fn recognizes_generator_names_and_anonymous_function_parameters() {
        let generator = "func* countdown(value) { yield value }\nlet output := countdown(3)";
        let definition = find_definition(generator, 2, 15).unwrap();
        assert_eq!(
            (definition.line, definition.column, definition.kind),
            (1, 7, DefinitionKind::Function)
        );

        let anonymous =
            "let fn_value := async func(value: Result<int, string>) {\n    return value\n}";
        let definition = find_definition(anonymous, 2, 12).unwrap();
        assert_eq!(
            (definition.line, definition.column, definition.kind),
            (1, 28, DefinitionKind::Parameter)
        );
    }

    #[test]
    fn finds_function_definition_for_call_site() {
        let source =
            ["func greet(name) {", "    return name", "}", "let result := greet(\"kujo\")"]
                .join("\n");

        let definition = find_definition(&source, 4, 19).expect("expected function definition");
        assert_eq!(definition.name, "greet");
        assert_eq!(definition.line, 1);
        assert_eq!(definition.column, 6);
        assert_eq!(definition.kind, DefinitionKind::Function);
    }

    #[test]
    fn prefers_nearest_previous_definition_for_shadowed_variables() {
        let source =
            ["let value := 1", "func demo() {", "    let value := 2", "    print(value)", "}"]
                .join("\n");

        let definition =
            find_definition(&source, 4, 14).expect("expected nearest variable definition");
        assert_eq!(definition.name, "value");
        assert_eq!(definition.line, 3);
        assert_eq!(definition.column, 9);
        assert_eq!(definition.kind, DefinitionKind::Variable);
    }

    #[test]
    fn ignores_inner_scope_definition_after_scope_closes() {
        let source = [
            "let value := 1",
            "func show() {",
            "    let value := 2",
            "    print(value)",
            "}",
            "print(value)",
        ]
        .join("\n");

        let definition =
            find_definition(&source, 6, 8).expect("expected outer variable definition");
        assert_eq!(definition.line, 1);
        assert_eq!(definition.column, 5);
    }

    #[test]
    fn resolves_parameter_definition_from_function_body_usage() {
        let source = ["func square(value) {", "    return value * value", "}"].join("\n");

        let definition =
            find_definition(&source, 2, 14).expect("expected parameter definition location");
        assert_eq!(definition.name, "value");
        assert_eq!(definition.line, 1);
        assert_eq!(definition.column, 13);
        assert_eq!(definition.kind, DefinitionKind::Parameter);
    }

    #[test]
    fn resolves_mutable_binding_definition() {
        let source = ["mut counter := 0", "counter += 1", "print(counter)"].join("\n");

        let definition =
            find_definition(&source, 3, 8).expect("expected mutable binding definition");
        assert_eq!(definition.name, "counter");
        assert_eq!(definition.line, 1);
        assert_eq!(definition.column, 5);
        assert_eq!(definition.kind, DefinitionKind::Variable);
    }

    #[test]
    fn falls_back_to_future_definition_when_no_previous_match_exists() {
        let source = ["print(run_later())", "func run_later() { return 1 }"].join("\n");

        let definition = find_definition(&source, 1, 8).expect("expected fallback definition");
        assert_eq!(definition.name, "run_later");
        assert_eq!(definition.line, 2);
        assert_eq!(definition.column, 6);
        assert_eq!(definition.kind, DefinitionKind::Function);
    }

    #[test]
    fn returns_none_when_cursor_is_not_on_identifier() {
        let source = "let value := 1\nprint(value)\n";
        assert!(find_definition(source, 1, 10).is_none());
        assert!(find_definition(source, 2, 1).is_none());
    }
}
