use crate::lexer::{self, Token, TokenKind};
use crate::lsp_references;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameEdit {
    pub line: usize,
    pub column: usize,
    pub old_name: String,
    pub new_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameResult {
    pub edits: Vec<RenameEdit>,
    pub updated_source: String,
}

pub fn rename_symbol(
    source: &str,
    line: usize,
    column: usize,
    new_name: &str,
) -> Result<RenameResult, String> {
    let edits = rename_edits(source, line, column, new_name)?;
    let updated_source = apply_rename_edits(source, &edits)?;
    Ok(RenameResult { edits, updated_source })
}

pub(crate) fn rename_edits(
    source: &str,
    line: usize,
    column: usize,
    new_name: &str,
) -> Result<Vec<RenameEdit>, String> {
    validate_identifier(new_name)?;

    let missing = || "No identifier found at cursor location".to_string();
    let tokens = lexer::tokenize(source).map_err(|_| missing())?;
    let (_, old_name) =
        lsp_references::identifier_at_cursor(&tokens, line, column).ok_or_else(missing)?;

    if old_name == new_name {
        return Ok(Vec::new());
    }

    let references = lsp_references::rename_references(&tokens, line, column, new_name)?;
    Ok(references
        .into_iter()
        .map(|reference| RenameEdit {
            line: reference.line,
            column: reference.column,
            old_name: old_name.to_string(),
            new_name: new_name.to_string(),
        })
        .collect())
}

fn validate_identifier(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("New symbol name must not be empty".to_string());
    }

    let mut chars = name.chars();
    let first_char = chars.next().unwrap();
    if !(first_char.is_alphabetic() || first_char == '_') {
        return Err("New symbol name must start with a letter or underscore".to_string());
    }

    if chars.any(|ch| !(ch.is_alphanumeric() || ch == '_')) {
        return Err(
            "New symbol name must contain only letters, numbers, or underscores".to_string()
        );
    }

    let lexed = lexer::tokenize(name)
        .map_err(|_| "New symbol name must be a valid identifier".to_string())?;
    let token_is_identifier = matches!(
        lexed.as_slice(),
        [Token { kind: TokenKind::Identifier(_), .. }, Token { kind: TokenKind::Eof, .. }]
    );
    if !token_is_identifier {
        return Err("New symbol name must not be a reserved keyword".to_string());
    }

    Ok(())
}

fn apply_rename_edits(source: &str, edits: &[RenameEdit]) -> Result<String, String> {
    let mut result = String::with_capacity(source.len());
    // Reference edits are ordered by line and scalar column. Copy the original
    // byte spans so CRLF and all unchanged UTF-8 survive exactly.
    let mut edits = edits.iter().peekable();
    for (index, segment) in source.split_inclusive('\n').enumerate() {
        let line_number = index + 1;
        let line =
            segment.strip_suffix("\r\n").or_else(|| segment.strip_suffix('\n')).unwrap_or(segment);
        let mut byte_end = 0;
        let mut column_end = 1;
        while let Some(edit) = edits.next_if(|edit| edit.line == line_number) {
            let out_of_bounds =
                || format!("Rename target {}:{} is out of bounds", edit.line, edit.column);
            let distance = edit.column.checked_sub(column_end).ok_or_else(out_of_bounds)?;
            let start = line[byte_end..]
                .char_indices()
                .map(|(offset, _)| byte_end + offset)
                .chain(std::iter::once(line.len()))
                .nth(distance)
                .ok_or_else(out_of_bounds)?;
            if !line[start..].starts_with(&edit.old_name) {
                let found: String =
                    line[start..].chars().take(edit.old_name.chars().count()).collect();
                return Err(format!(
                    "Rename target {}:{} expected '{}' but found '{}'",
                    edit.line, edit.column, edit.old_name, found
                ));
            }
            result.push_str(&line[byte_end..start]);
            result.push_str(&edit.new_name);
            byte_end = start + edit.old_name.len();
            column_end = edit.column + edit.old_name.chars().count();
        }
        result.push_str(&segment[byte_end..]);
    }

    if let Some(edit) = edits.next() {
        return Err(format!("Rename target line {} is out of range", edit.line));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::rename_symbol;

    #[test]
    fn renames_function_definition_and_call_sites() {
        let source = [
            "func greet(name) {",
            "    return name",
            "}",
            "let first := greet(\"kujo\")",
            "let second := greet(\"lang\")",
            "",
        ]
        .join("\n");

        let result = rename_symbol(&source, 4, 16, "welcome").expect("expected rename to succeed");
        assert_eq!(result.edits.len(), 3);
        assert!(result.updated_source.contains("func welcome(name)"));
        assert!(result.updated_source.contains("first := welcome(\"kujo\")"));
        assert!(result.updated_source.contains("second := welcome(\"lang\")"));
    }

    #[test]
    fn rename_stays_within_selected_shadow_scope() {
        let source = [
            "let value := 1",
            "func show() {",
            "    let value := 2",
            "    print(value)",
            "}",
            "print(value)",
            "",
        ]
        .join("\n");

        let result = rename_symbol(&source, 4, 12, "inner_value")
            .expect("expected scoped rename to succeed");

        assert_eq!(result.edits.len(), 2);
        assert!(result.updated_source.contains("let inner_value := 2"));
        assert!(result.updated_source.contains("print(inner_value)"));
        assert!(result.updated_source.contains("let value := 1"));
        assert!(result.updated_source.contains("print(value)"));
    }

    #[test]
    fn renames_mutable_binding_and_uses() {
        let source = ["mut counter := 0", "counter += 1", "print(counter)", ""].join("\n");

        let result =
            rename_symbol(&source, 3, 8, "total").expect("expected mutable rename to succeed");

        assert_eq!(result.edits.len(), 3);
        assert!(result.updated_source.contains("mut total := 0"));
        assert!(result.updated_source.contains("total += 1"));
        assert!(result.updated_source.contains("print(total)"));
    }

    #[test]
    fn rejects_invalid_identifier_name() {
        let source = "let value := 1\nprint(value)\n";
        let error = rename_symbol(source, 1, 5, "123name").expect_err("expected invalid rename");
        assert!(error.contains("start with a letter or underscore"));
    }

    #[test]
    fn rejects_reserved_keyword_name() {
        let source = "let value := 1\nprint(value)\n";
        let error = rename_symbol(source, 1, 5, "if").expect_err("expected keyword rename error");
        assert!(error.contains("must not be a reserved keyword"));
    }

    #[test]
    fn accepts_unicode_identifier_name_supported_by_lexer() {
        let source = "let value := 1\nprint(value)\n";
        let result =
            rename_symbol(source, 2, 8, "café").expect("expected Unicode rename to succeed");

        assert!(result.updated_source.contains("let café := 1"));
        assert!(result.updated_source.contains("print(café)"));
    }

    #[test]
    fn rename_preserves_crlf_line_endings() {
        let source = "let value := 1\r\nprint(value)\r\n";
        let result = rename_symbol(source, 2, 8, "total").expect("expected CRLF rename to succeed");

        assert_eq!(result.updated_source, "let total := 1\r\nprint(total)\r\n");
    }

    #[test]
    fn does_not_rename_fields_or_method_names_as_local_bindings() {
        let source = "let size := 1\nprint(obj.size, obj?.size, obj.size(), Kind::size, size)\n";
        let result = rename_symbol(source, 1, 5, "length").unwrap();
        assert_eq!(result.edits.len(), 2);
        assert_eq!(
            result.updated_source,
            "let length := 1\nprint(obj.size, obj?.size, obj.size(), Kind::size, length)\n"
        );
        assert!(rename_symbol(source, 2, 11, "length").is_err());
    }

    #[test]
    fn keeps_struct_labels_and_renames_dictionary_key_expressions() {
        let source = concat!(
            "struct Product { size: int }\n",
            "let size := 7\n",
            "let product := Product { size: size }\n",
            "let sizes := {size: product.size}\n",
        );
        let renamed = rename_symbol(source, 2, 5, "length").unwrap();
        assert_eq!(renamed.edits.len(), 3);
        assert_eq!(
            renamed.updated_source,
            source
                .replace("let size :=", "let length :=")
                .replace("size: size", "size: length")
                .replace("{size: product", "{length: product")
        );
    }

    #[test]
    fn keeps_loop_and_exception_bindings_within_their_bodies() {
        let source = concat!(
            "let item := [1]\n",
            "for item in pick({\"label\": 1}, item) {\n",
            "    print(item)\n",
            "}\n",
            "try { fail() } except item { print(item) }\n",
            "print(item)\n",
        );
        let loop_binding = rename_symbol(source, 2, 5, "row").unwrap();
        assert_eq!(loop_binding.edits.len(), 2);
        assert_eq!(
            loop_binding.updated_source,
            source.replace("for item", "for row").replacen("print(item)", "print(row)", 1)
        );
        let exception_binding = rename_symbol(source, 5, 23, "failure").unwrap();
        assert_eq!(
            exception_binding.updated_source,
            source.replace("except item { print(item)", "except failure { print(failure)")
        );
        let outer = rename_symbol(source, 6, 7, "items").unwrap();
        assert_eq!(
            outer.updated_source,
            source
                .replace("let item", "let items")
                .replace(", item) {", ", items) {")
                .replace("}\nprint(item)\n", "}\nprint(items)\n")
        );
    }

    #[test]
    fn rejects_renames_that_capture_other_bindings() {
        let source = "let old := 1\nlet taken := 2\nprint(old, taken)";
        assert!(rename_symbol(source, 1, 5, "taken").unwrap_err().contains("existing binding"));
        let source = "let old := 1\nfunc f(taken) { return old }";
        assert!(rename_symbol(source, 1, 5, "taken").unwrap_err().contains("existing binding"));
        let source = "let taken := 1\nfunc f(old) { return taken }";
        assert!(rename_symbol(source, 2, 8, "taken").unwrap_err().contains("existing binding"));

        let source = "func f(old) { return old }\nfunc g(taken) { return taken }";
        assert_eq!(rename_symbol(source, 1, 8, "taken").unwrap().edits.len(), 2);
    }

    #[test]
    fn rejects_partial_renames_when_interpolation_references_the_binding() {
        let source = r#"let value := 7
print("value ${value}")"#;
        assert!(rename_symbol(source, 1, 5, "total").unwrap_err().contains("string interpolation"));

        let source = r#"let value := 7
func f(value) { print("value ${value}") }
print(value, "value ${record.value}")"#;
        let rename = rename_symbol(source, 1, 5, "total").unwrap();
        assert_eq!(rename.edits.len(), 2);
        assert!(rename.updated_source.contains(r#""value ${record.value}""#));
    }

    #[test]
    fn copies_untouched_utf8_and_mixed_line_endings_in_order() {
        let source = "let café := 1\r\nprint(\"🌱\", café, café)\nprint(café)";
        let result = rename_symbol(source, 1, 5, "x").unwrap();
        assert_eq!(result.edits.len(), 4);
        assert_eq!(result.updated_source, "let x := 1\r\nprint(\"🌱\", x, x)\nprint(x)");
    }

    #[test]
    fn returns_error_when_cursor_not_on_identifier() {
        let source = "let value := 1\nprint(value)\n";
        let error =
            rename_symbol(source, 1, 10, "renamed").expect_err("expected missing symbol error");
        assert!(error.contains("No identifier found"));
        let error =
            rename_symbol(source, 1, 11, "renamed").expect_err("expected missing symbol error");
        assert!(error.contains("No identifier found"));
    }
}
