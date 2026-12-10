// File: src/interpreter/native_functions/schema.rs
//
// Native JSON Schema subset validation.

use crate::interpreter::{DictMap, Value};
use regex::Regex;
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

const MAX_SCHEMA_DEPTH: usize = 64;
const MAX_VALIDATION_NODES: usize = 100_000;
const MAX_DIAGNOSTICS: usize = 10_000;
const MAX_DIAGNOSTIC_BYTES: usize = 4 * 1024 * 1024;
const MAX_PATTERN_BYTES: usize = 1024;
const MAX_INSTANCE_ARRAY_ITEMS: usize = 100_000;

const ALLOWED_SCHEMA_KEYS: &[&str] = &[
    "$comment",
    "$defs",
    "$id",
    "$ref",
    "$schema",
    "additionalProperties",
    "allOf",
    "anyOf",
    "const",
    "default",
    "definitions",
    "description",
    "deprecated",
    "enum",
    "examples",
    "exclusiveMaximum",
    "exclusiveMinimum",
    "format",
    "items",
    "maximum",
    "maxItems",
    "maxLength",
    "minimum",
    "minItems",
    "minLength",
    "oneOf",
    "pattern",
    "properties",
    "required",
    "readOnly",
    "title",
    "type",
    "writeOnly",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct ValidationError {
    path: String,
    message: String,
    keyword: String,
}

#[derive(Debug, Clone, Copy)]
enum NumericValue {
    Int(i64),
    Float(f64),
}

impl std::fmt::Display for NumericValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Int(value) => value.fmt(formatter),
            Self::Float(value) => value.fmt(formatter),
        }
    }
}

#[derive(Default)]
struct ValidationState {
    visited_nodes: usize,
    diagnostic_count: usize,
    diagnostic_bytes: usize,
    ref_stack: Vec<String>,
    schema_nodes: usize,
    patterns: HashMap<String, Arc<Regex>>,
}

pub fn handle(name: &str, arg_values: &[Value]) -> Option<Value> {
    match name {
        "json_schema_validate" => Some(handle_json_schema_validate(arg_values)),
        _ => None,
    }
}

fn handle_json_schema_validate(arg_values: &[Value]) -> Value {
    if arg_values.len() != 2 {
        return Value::Error(format!(
            "json_schema_validate() expects 2 arguments (value, schema), got {}",
            arg_values.len()
        ));
    }

    match json_schema_validate(&arg_values[0], &arg_values[1]) {
        Ok(errors) => validation_result(errors),
        Err(message) => Value::Error(format!("json_schema_validate() {}", message)),
    }
}

fn json_schema_validate(value: &Value, schema: &Value) -> Result<Vec<ValidationError>, String> {
    let mut state = ValidationState::default();
    check_schema(schema, schema, 0, &mut state)?;
    let mut errors = Vec::new();
    validate_schema(value, schema, schema, "", 0, &mut state, &mut errors)?;
    Ok(errors)
}

// Validate the schema independently of the instance. Otherwise malformed
// keywords and absent property/item schemas can silently bypass validation.
fn check_schema(
    schema: &Value,
    root: &Value,
    depth: usize,
    state: &mut ValidationState,
) -> Result<(), String> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(format!("exceeded schema recursion depth limit ({MAX_SCHEMA_DEPTH})"));
    }
    state.schema_nodes += 1;
    if state.schema_nodes > MAX_VALIDATION_NODES {
        return Err(format!("exceeded schema node limit ({MAX_VALIDATION_NODES})"));
    }
    let entries =
        object_entries(schema).ok_or_else(|| "requires schema to be a dictionary".to_string())?;
    reject_unknown_keywords(&entries)?;
    for (key, value) in entries {
        match key.as_ref() {
            "type" => {
                schema_types(value)?;
            }
            "enum" => {
                if !matches!(value, Value::Array(_)) {
                    return Err("requires 'enum' to be an array".to_string());
                }
            }
            "minimum" | "maximum" | "exclusiveMinimum" | "exclusiveMaximum" => {
                numeric_schema_value(value, &key)?;
            }
            "minLength" | "maxLength" | "minItems" | "maxItems" => {
                non_negative_i64_schema_value(value, &key)?;
            }
            "pattern" => {
                schema_pattern(value, state)?;
            }
            "required" => {
                let Value::Array(names) = value else {
                    return Err("requires 'required' to be an array of strings".to_string());
                };
                for name in names.iter() {
                    string_schema_value(name, "required")?;
                }
            }
            "properties" | "$defs" | "definitions" => {
                let children = object_entries(value)
                    .ok_or_else(|| format!("requires '{key}' to be a dictionary"))?;
                for (_, child) in children {
                    check_schema(child, root, depth + 1, state)?;
                }
            }
            "items" => {
                if !is_object_like(value) {
                    return Err("requires 'items' to be a dictionary schema".to_string());
                }
                check_schema(value, root, depth + 1, state)?;
            }
            "additionalProperties" => {
                if !matches!(value, Value::Bool(_)) {
                    if !is_object_like(value) {
                        return Err(
                            "requires 'additionalProperties' to be boolean or a dictionary schema"
                                .to_string(),
                        );
                    }
                    check_schema(value, root, depth + 1, state)?;
                }
            }
            "allOf" | "anyOf" | "oneOf" => {
                for child in schema_array(value, &key)? {
                    check_schema(child, root, depth + 1, state)?;
                }
            }
            "$ref" => {
                let reference = string_schema_value(value, "$ref")?;
                if !reference.starts_with('#') {
                    return Err(format!("unsupported remote $ref '{reference}'"));
                }
                let target = resolve_local_ref(root, reference)
                    .ok_or_else(|| format!("could not resolve local $ref '{reference}'"))?;
                if !is_object_like(target) {
                    return Err("requires schema to be a dictionary".to_string());
                }
            }
            _ => {}
        }
    }
    Ok(())
}

// Per-call bounded reuse: no global cache, stale schemas, or unbounded retained
// regexes. Uncached patterns still receive the same validation and execution.
fn schema_pattern(value: &Value, state: &mut ValidationState) -> Result<Arc<Regex>, String> {
    let pattern = string_schema_value(value, "pattern")?;
    if pattern.len() > MAX_PATTERN_BYTES {
        return Err(format!("pattern exceeds {MAX_PATTERN_BYTES} bytes"));
    }
    if let Some(regex) = state.patterns.get(pattern) {
        return Ok(regex.clone());
    }
    let regex =
        Regex::new(pattern).map_err(|error| format!("invalid pattern for 'pattern': {error}"))?;
    let regex = Arc::new(regex);
    if state.patterns.len() < 32 {
        state.patterns.insert(pattern.to_string(), regex.clone());
    }
    Ok(regex)
}

fn validation_result(errors: Vec<ValidationError>) -> Value {
    let mut result = DictMap::default();
    result.insert(Arc::<str>::from("valid"), Value::Bool(errors.is_empty()));
    result.insert(
        Arc::<str>::from("errors"),
        Value::Array(Arc::new(errors.into_iter().map(validation_error_value).collect())),
    );
    Value::Dict(Arc::new(result))
}

fn validation_error_value(error: ValidationError) -> Value {
    let mut map = DictMap::default();
    map.insert(Arc::<str>::from("path"), Value::Str(Arc::new(error.path)));
    map.insert(Arc::<str>::from("message"), Value::Str(Arc::new(error.message)));
    map.insert(Arc::<str>::from("keyword"), Value::Str(Arc::new(error.keyword)));
    Value::Dict(Arc::new(map))
}

fn validate_schema(
    value: &Value,
    schema: &Value,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    if depth > MAX_SCHEMA_DEPTH {
        return Err(format!("exceeded schema recursion depth limit ({MAX_SCHEMA_DEPTH})"));
    }
    state.visited_nodes += 1;
    if state.visited_nodes > MAX_VALIDATION_NODES {
        return Err(format!("exceeded validation node limit ({MAX_VALIDATION_NODES})"));
    }

    let normalized = value.integer_dictionary_as_dict();
    let value = normalized.as_ref().unwrap_or(value);
    check_instance_schema_keywords(schema)?;

    if let Some(reference) = get_key(schema, "$ref") {
        let reference = string_schema_value(reference, "$ref")?;
        validate_ref(value, reference, root_schema, instance_path, depth, state, errors)?;
    }

    if let Some(type_schema) = get_key(schema, "type") {
        validate_type_keyword(value, type_schema, instance_path, state, errors)?;
    }

    if let Some(enum_schema) = get_key(schema, "enum") {
        validate_enum_keyword(value, enum_schema, instance_path, state, errors)?;
    }

    if let Some(const_schema) = get_key(schema, "const") {
        if !json_values_equal(value, const_schema, state)? {
            push_error(state, errors, instance_path, "const", "value does not match const")?;
        }
    }

    validate_number_keywords(value, schema, instance_path, state, errors)?;
    validate_string_keywords(value, schema, instance_path, state, errors)?;
    validate_array_keywords(value, schema, root_schema, instance_path, depth, state, errors)?;
    validate_object_keywords(value, schema, root_schema, instance_path, depth, state, errors)?;
    validate_combinators(value, schema, root_schema, instance_path, depth, state, errors)?;

    Ok(())
}

fn validate_ref(
    value: &Value,
    reference: &str,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    if !reference.starts_with('#') {
        return Err(format!("unsupported remote $ref '{reference}'"));
    }
    if state.ref_stack.iter().any(|entry| entry == reference) {
        return Err(format!("detected cyclic $ref '{reference}'"));
    }

    let referenced_schema = resolve_local_ref(root_schema, reference)
        .ok_or_else(|| format!("could not resolve local $ref '{reference}'"))?;

    state.ref_stack.push(reference.to_string());
    let result = validate_schema(
        value,
        referenced_schema,
        root_schema,
        instance_path,
        depth + 1,
        state,
        errors,
    );
    state.ref_stack.pop();
    result
}

enum SchemaTypes<'a> {
    Single(&'a str),
    Multiple(Vec<&'a str>),
}

impl<'a> SchemaTypes<'a> {
    fn as_slice(&self) -> &[&'a str] {
        match self {
            Self::Single(name) => std::slice::from_ref(name),
            Self::Multiple(names) => names,
        }
    }
}

fn schema_types(type_schema: &Value) -> Result<SchemaTypes<'_>, String> {
    let accepted_types = match type_schema {
        Value::Str(expected) => SchemaTypes::Single(expected),
        Value::Array(values) => {
            let mut types = Vec::with_capacity(values.len());
            for item in values.iter() {
                types.push(string_schema_value(item, "type")?);
            }
            SchemaTypes::Multiple(types)
        }
        _ => return Err("requires 'type' to be a string or array of strings".to_string()),
    };

    if accepted_types.as_slice().is_empty() {
        return Err("requires 'type' to be non-empty".to_string());
    }

    for expected in accepted_types.as_slice() {
        if !is_supported_type_name(expected) {
            return Err(format!("unsupported type '{expected}'"));
        }
    }

    Ok(accepted_types)
}

fn validate_type_keyword(
    value: &Value,
    type_schema: &Value,
    instance_path: &str,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    let accepted_types = schema_types(type_schema)?;
    let accepted_types = accepted_types.as_slice();

    if !accepted_types.iter().any(|expected| value_matches_type(value, expected)) {
        let name_bytes = accepted_types
            .iter()
            .try_fold(0usize, |sum, name| {
                sum.checked_add(name.len()).and_then(|n| n.checked_add(4))
            })
            .ok_or("exceeded diagnostic byte limit")?
            .saturating_sub(4);
        reserve_diagnostic(state, &[instance_path.len(), 4, "expected type ".len(), name_bytes])?;
        errors.push(ValidationError {
            path: instance_path.to_string(),
            keyword: "type".to_string(),
            message: format!("expected type {}", accepted_types.join(" or ")),
        });
    }

    Ok(())
}

fn validate_enum_keyword(
    value: &Value,
    enum_schema: &Value,
    instance_path: &str,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    let Value::Array(cases) = enum_schema else {
        return Err("requires 'enum' to be an array".to_string());
    };

    for case in cases.iter() {
        if json_values_equal(value, case, state)? {
            return Ok(());
        }
    }
    push_error(state, errors, instance_path, "enum", "value is not one of the allowed enum cases")?;
    Ok(())
}

fn validate_number_keywords(
    value: &Value,
    schema: &Value,
    instance_path: &str,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    let Some(number) = numeric_value(value) else {
        return Ok(());
    };

    if let Some(minimum) = get_key(schema, "minimum") {
        let minimum = numeric_schema_value(minimum, "minimum")?;
        if compare_numeric(number, minimum) == Ordering::Less {
            push_error(
                state,
                errors,
                instance_path,
                "minimum",
                &format!("number is less than {minimum}"),
            )?;
        }
    }

    if let Some(maximum) = get_key(schema, "maximum") {
        let maximum = numeric_schema_value(maximum, "maximum")?;
        if compare_numeric(number, maximum) == Ordering::Greater {
            push_error(
                state,
                errors,
                instance_path,
                "maximum",
                &format!("number is greater than {maximum}"),
            )?;
        }
    }

    if let Some(minimum) = get_key(schema, "exclusiveMinimum") {
        let minimum = numeric_schema_value(minimum, "exclusiveMinimum")?;
        if compare_numeric(number, minimum) != Ordering::Greater {
            push_error(
                state,
                errors,
                instance_path,
                "exclusiveMinimum",
                &format!("number is not greater than {minimum}"),
            )?;
        }
    }

    if let Some(maximum) = get_key(schema, "exclusiveMaximum") {
        let maximum = numeric_schema_value(maximum, "exclusiveMaximum")?;
        if compare_numeric(number, maximum) != Ordering::Less {
            push_error(
                state,
                errors,
                instance_path,
                "exclusiveMaximum",
                &format!("number is not less than {maximum}"),
            )?;
        }
    }

    Ok(())
}

fn validate_string_keywords(
    value: &Value,
    schema: &Value,
    instance_path: &str,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    let Value::Str(text) = value else {
        return Ok(());
    };
    let char_count = text.chars().count() as i64;

    if let Some(min_length) = get_key(schema, "minLength") {
        let min_length = non_negative_i64_schema_value(min_length, "minLength")?;
        if char_count < min_length {
            push_error(
                state,
                errors,
                instance_path,
                "minLength",
                &format!("string length is less than {min_length}"),
            )?;
        }
    }

    if let Some(max_length) = get_key(schema, "maxLength") {
        let max_length = non_negative_i64_schema_value(max_length, "maxLength")?;
        if char_count > max_length {
            push_error(
                state,
                errors,
                instance_path,
                "maxLength",
                &format!("string length is greater than {max_length}"),
            )?;
        }
    }

    if let Some(pattern) = get_key(schema, "pattern") {
        let regex = schema_pattern(pattern, state)?;
        if !regex.is_match(text.as_ref()) {
            push_error(state, errors, instance_path, "pattern", "string does not match pattern")?;
        }
    }

    Ok(())
}

fn validate_array_keywords(
    value: &Value,
    schema: &Value,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    let Value::Array(items) = value else {
        return Ok(());
    };

    if items.len() > MAX_INSTANCE_ARRAY_ITEMS {
        return Err(format!("array exceeds item limit ({MAX_INSTANCE_ARRAY_ITEMS})"));
    }

    if let Some(min_items) = get_key(schema, "minItems") {
        let min_items = non_negative_i64_schema_value(min_items, "minItems")? as usize;
        if items.len() < min_items {
            push_error(
                state,
                errors,
                instance_path,
                "minItems",
                &format!("array has fewer than {min_items} items"),
            )?;
        }
    }

    if let Some(max_items) = get_key(schema, "maxItems") {
        let max_items = non_negative_i64_schema_value(max_items, "maxItems")? as usize;
        if items.len() > max_items {
            push_error(
                state,
                errors,
                instance_path,
                "maxItems",
                &format!("array has more than {max_items} items"),
            )?;
        }
    }

    if let Some(item_schema) = get_key(schema, "items") {
        if !is_object_like(item_schema) {
            return Err("requires 'items' to be a dictionary schema".to_string());
        }

        let mut child_path = String::new();
        for (index, item) in items.iter().enumerate() {
            child_path.push_str(instance_path);
            write!(child_path, "/{index}").expect("writing to a string");
            validate_schema(item, item_schema, root_schema, &child_path, depth + 1, state, errors)?;
            child_path.clear();
        }
    }

    Ok(())
}

fn validate_object_keywords(
    value: &Value,
    schema: &Value,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    if value.dictionary_len().is_none() {
        return Ok(());
    }

    if let Some(required) = get_key(schema, "required") {
        let Value::Array(required_names) = required else {
            return Err("requires 'required' to be an array of strings".to_string());
        };
        for required_name in required_names.iter() {
            let required_name = string_schema_value(required_name, "required")?;
            if get_key(value, required_name).is_none() {
                push_property_error(
                    state,
                    errors,
                    instance_path,
                    required_name,
                    "required",
                    ("required property '", "' is missing"),
                )?;
            }
        }
    }

    let properties = match get_key(schema, "properties") {
        Some(properties) => {
            if !is_object_like(properties) {
                return Err("requires 'properties' to be a dictionary".to_string());
            }
            Some(properties)
        }
        None => None,
    };

    if let Some(properties) = properties {
        for (property_name, property_schema) in object_entries(properties).unwrap() {
            if !is_object_like(property_schema) {
                return Err(format!(
                    "requires schema for property '{property_name}' to be a dictionary"
                ));
            }
            if let Some(child_value) = get_key(value, &property_name) {
                let child_path = join_path(instance_path, &property_name);
                validate_schema(
                    child_value,
                    property_schema,
                    root_schema,
                    &child_path,
                    depth + 1,
                    state,
                    errors,
                )?;
            }
        }
    }

    if let Some(additional) = get_key(schema, "additionalProperties") {
        if matches!(additional, Value::Bool(true)) {
            return Ok(());
        }
        if !matches!(additional, Value::Bool(false)) && !is_object_like(additional) {
            return Err(
                "requires 'additionalProperties' to be boolean or a dictionary schema".to_string()
            );
        }
        let mut keys = value.dictionary_keys().expect("instance dictionary checked");
        keys.sort_unstable();
        for key in keys {
            if properties.and_then(|properties| get_key(properties, &key)).is_some() {
                continue;
            }
            if matches!(additional, Value::Bool(false)) {
                push_property_error(
                    state,
                    errors,
                    instance_path,
                    &key,
                    "additionalProperties",
                    ("additional property '", "' is not allowed"),
                )?;
            } else {
                let child = get_key(value, &key).expect("instance key exists");
                let child_path = join_path(instance_path, &key);
                validate_schema(
                    child,
                    additional,
                    root_schema,
                    &child_path,
                    depth + 1,
                    state,
                    errors,
                )?;
            }
        }
    }

    Ok(())
}

fn validate_combinators(
    value: &Value,
    schema: &Value,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
) -> Result<(), String> {
    if let Some(all_of) = get_key(schema, "allOf") {
        for sub_schema in schema_array(all_of, "allOf")? {
            validate_schema(
                value,
                sub_schema,
                root_schema,
                instance_path,
                depth + 1,
                state,
                errors,
            )?;
        }
    }

    if let Some(any_of) = get_key(schema, "anyOf") {
        let sub_schemas = schema_array(any_of, "anyOf")?;
        let mut matches = 0;
        for sub_schema in sub_schemas {
            if validate_for_match(value, sub_schema, root_schema, instance_path, depth, state)? {
                matches += 1;
            }
        }
        if matches == 0 {
            push_error(
                state,
                errors,
                instance_path,
                "anyOf",
                "value does not match any allowed schema",
            )?;
        }
    }

    if let Some(one_of) = get_key(schema, "oneOf") {
        let sub_schemas = schema_array(one_of, "oneOf")?;
        let mut matches = 0;
        for sub_schema in sub_schemas {
            if validate_for_match(value, sub_schema, root_schema, instance_path, depth, state)? {
                matches += 1;
            }
        }
        if matches != 1 {
            push_error(
                state,
                errors,
                instance_path,
                "oneOf",
                &format!("value matches {matches} schemas; expected exactly one"),
            )?;
        }
    }

    Ok(())
}

fn validate_for_match(
    value: &Value,
    schema: &Value,
    root_schema: &Value,
    instance_path: &str,
    depth: usize,
    state: &mut ValidationState,
) -> Result<bool, String> {
    let mut nested_errors = Vec::new();
    validate_schema(
        value,
        schema,
        root_schema,
        instance_path,
        depth + 1,
        state,
        &mut nested_errors,
    )?;
    Ok(nested_errors.is_empty())
}

fn reject_unknown_keywords(schema_entries: &[(Cow<'_, str>, &Value)]) -> Result<(), String> {
    for (key, _) in schema_entries {
        if !ALLOWED_SCHEMA_KEYS.contains(&key.as_ref()) {
            return Err(format!("unsupported schema keyword '{key}'"));
        }
    }
    Ok(())
}

fn check_instance_schema_keywords(schema: &Value) -> Result<(), String> {
    // A local $ref can point into annotation data skipped by check_schema.
    // Check its keywords here too, preserving the first lexical error.
    let unknown = match schema {
        Value::Dict(map) => {
            map.keys().map(AsRef::as_ref).filter(|key| !ALLOWED_SCHEMA_KEYS.contains(key)).min()
        }
        Value::FixedDict { keys, values } => keys
            .iter()
            .take(values.len())
            .map(AsRef::as_ref)
            .filter(|key| !ALLOWED_SCHEMA_KEYS.contains(key))
            .min(),
        _ => {
            let entries = object_entries(schema)
                .ok_or_else(|| "requires schema to be a dictionary".to_string())?;
            return reject_unknown_keywords(&entries);
        }
    };
    match unknown {
        Some(key) => Err(format!("unsupported schema keyword '{key}'")),
        None => Ok(()),
    }
}

fn schema_array<'a>(schema: &'a Value, keyword: &str) -> Result<&'a [Value], String> {
    match schema {
        Value::Array(items) => {
            if items.is_empty() {
                return Err(format!("requires '{keyword}' to be a non-empty array"));
            }
            for item in items.iter() {
                if !is_object_like(item) {
                    return Err(format!("requires '{keyword}' entries to be dictionary schemas"));
                }
            }
            Ok(items.as_slice())
        }
        _ => Err(format!("requires '{keyword}' to be an array of schemas")),
    }
}

fn resolve_local_ref<'a>(root: &'a Value, reference: &str) -> Option<&'a Value> {
    if reference == "#" {
        return Some(root);
    }

    let pointer = reference.strip_prefix("#/")?;
    let mut current = root;
    for raw_segment in pointer.split('/') {
        let segment = unescape_json_pointer_segment(raw_segment);
        current = match current {
            Value::Array(items) => {
                let index = segment.parse::<usize>().ok()?;
                if index.to_string() != segment {
                    return None;
                }
                items.get(index)?
            }
            _ => get_key(current, &segment)?,
        };
    }
    Some(current)
}

fn unescape_json_pointer_segment(segment: &str) -> String {
    segment.replace("~1", "/").replace("~0", "~")
}

fn object_entries(value: &Value) -> Option<Vec<(Cow<'_, str>, &Value)>> {
    let mut entries: Vec<(_, _)> = match value {
        Value::Dict(map) => {
            Some(map.iter().map(|(key, value)| (Cow::Borrowed(key.as_ref()), value)).collect())
        }
        Value::FixedDict { keys, values } => Some(
            keys.iter()
                .zip(values.iter())
                .map(|(key, value)| (Cow::Borrowed(key.as_ref()), value))
                .collect(),
        ),
        Value::IntDict(map) => {
            Some(map.iter().map(|(key, value)| (Cow::Owned(key.to_string()), value)).collect())
        }
        Value::DenseIntDict(values) => Some(
            values
                .iter()
                .enumerate()
                .map(|(key, value)| (Cow::Owned(key.to_string()), value))
                .collect(),
        ),
        // Nonempty integer-only maps cannot contain dictionary subschemas or
        // recognized keyword names. Empty maps are valid empty schemas/maps.
        Value::DenseIntDictInt(values) if values.is_empty() => Some(Vec::new()),
        Value::DenseIntDictIntFull(values) if values.is_empty() => Some(Vec::new()),
        _ => None,
    }?;
    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    Some(entries)
}

fn get_key<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Dict(map) => map.get(key),
        Value::FixedDict { keys, values } => keys
            .iter()
            .position(|candidate| candidate.as_ref() == key)
            .and_then(|index| values.get(index)),
        Value::IntDict(map) => Value::dict_index(key).ok().and_then(|key| map.get(&key)),
        Value::DenseIntDict(values) => Value::dict_index(key)
            .ok()
            .and_then(|key| usize::try_from(key).ok())
            .and_then(|key| values.get(key)),
        _ => None,
    }
}

fn is_object_like(value: &Value) -> bool {
    match value {
        Value::Dict(_) | Value::FixedDict { .. } | Value::IntDict(_) | Value::DenseIntDict(_) => {
            true
        }
        Value::DenseIntDictInt(values) => values.is_empty(),
        Value::DenseIntDictIntFull(values) => values.is_empty(),
        _ => false,
    }
}

fn value_matches_type(value: &Value, expected: &str) -> bool {
    match expected {
        "null" => matches!(value, Value::Null),
        "boolean" => matches!(value, Value::Bool(_)),
        "object" => value.dictionary_len().is_some(),
        "array" => matches!(value, Value::Array(_)),
        "number" => numeric_value(value).is_some(),
        "integer" => {
            matches!(value, Value::Int(_))
                || matches!(value, Value::Float(n) if n.is_finite() && n.fract() == 0.0)
        }
        "string" => matches!(value, Value::Str(_)),
        _ => false,
    }
}

fn is_supported_type_name(name: &str) -> bool {
    matches!(name, "null" | "boolean" | "object" | "array" | "number" | "integer" | "string")
}

fn numeric_value(value: &Value) -> Option<NumericValue> {
    match value {
        Value::Int(n) => Some(NumericValue::Int(*n)),
        Value::Float(n) if n.is_finite() => Some(NumericValue::Float(*n)),
        _ => None,
    }
}

fn compare_numeric(left: NumericValue, right: NumericValue) -> Ordering {
    match (left, right) {
        (NumericValue::Int(left), NumericValue::Int(right)) => left.cmp(&right),
        (NumericValue::Float(left), NumericValue::Float(right)) => {
            left.partial_cmp(&right).expect("numeric values are finite")
        }
        (NumericValue::Int(left), NumericValue::Float(right)) => {
            Value::compare_int_float(left, right).expect("numeric values are finite")
        }
        (NumericValue::Float(left), NumericValue::Int(right)) => {
            Value::compare_int_float(right, left).expect("numeric values are finite").reverse()
        }
    }
}

// JSON numbers compare mathematically, not with the language's legacy epsilon
// equality. Walk containers explicitly and charge the existing validation budget.
fn json_values_equal(
    left: &Value,
    right: &Value,
    state: &mut ValidationState,
) -> Result<bool, String> {
    json_values_equal_at_depth(left, right, state, 0, 0)
}

fn json_values_equal_at_depth(
    left: &Value,
    right: &Value,
    state: &mut ValidationState,
    initial_depth: usize,
    ancestor_pending: usize,
) -> Result<bool, String> {
    let mut pending = vec![(left, right, initial_depth)];
    while let Some((left, right, depth)) = pending.pop() {
        if depth > MAX_SCHEMA_DEPTH {
            return Err(format!("exceeded schema recursion depth limit ({MAX_SCHEMA_DEPTH})"));
        }
        if let (Some(left_len), Some(right_len)) = (left.dictionary_len(), right.dictionary_len()) {
            if left_len != right_len {
                return Ok(false);
            }
            let remaining = MAX_VALIDATION_NODES
                .saturating_sub(state.visited_nodes + pending.len() + ancestor_pending + 1);
            if left_len > remaining {
                return Err(format!("exceeded validation node limit ({MAX_VALIDATION_NODES})"));
            }
        } else if left.dictionary_len().is_some() || right.dictionary_len().is_some() {
            return Ok(false);
        }
        let normalized_left = left.integer_dictionary_as_dict();
        let normalized_right = right.integer_dictionary_as_dict();
        if normalized_left.is_some() || normalized_right.is_some() {
            if !json_values_equal_at_depth(
                normalized_left.as_ref().unwrap_or(left),
                normalized_right.as_ref().unwrap_or(right),
                state,
                depth,
                ancestor_pending + pending.len(),
            )? {
                return Ok(false);
            }
            continue;
        }
        state.visited_nodes += 1;
        if state.visited_nodes > MAX_VALIDATION_NODES {
            return Err(format!("exceeded validation node limit ({MAX_VALIDATION_NODES})"));
        }
        if let (Some(a), Some(b)) = (numeric_value(left), numeric_value(right)) {
            if compare_numeric(a, b) != Ordering::Equal {
                return Ok(false);
            }
            continue;
        }
        match (left, right) {
            (Value::Array(a), Value::Array(b)) => {
                if a.len() != b.len() {
                    return Ok(false);
                }
                if a.len()
                    > MAX_VALIDATION_NODES
                        .saturating_sub(state.visited_nodes + pending.len() + ancestor_pending)
                {
                    return Err(format!("exceeded validation node limit ({MAX_VALIDATION_NODES})"));
                }
                pending.extend(a.iter().zip(b.iter()).map(|(a, b)| (a, b, depth + 1)));
            }
            (a, b) if is_object_like(a) && is_object_like(b) => {
                let entries = object_entries(a).expect("object checked");
                let fixed_index = match b {
                    Value::FixedDict { keys, values } if entries.len() > 8 => {
                        let mut index = HashMap::with_capacity(keys.len().min(values.len()));
                        for (key, value) in keys.iter().zip(values.iter()) {
                            index.entry(key.as_ref()).or_insert(value);
                        }
                        Some(index)
                    }
                    _ => None,
                };
                for (key, value) in entries.into_iter().rev() {
                    let other = match &fixed_index {
                        Some(index) => index.get(key.as_ref()).copied(),
                        None => get_key(b, &key),
                    };
                    let Some(other) = other else {
                        return Ok(false);
                    };
                    pending.push((value, other, depth + 1));
                }
            }
            _ if !Value::equals(left, right) => return Ok(false),
            _ => {}
        }
    }
    Ok(true)
}

fn numeric_schema_value(value: &Value, keyword: &str) -> Result<NumericValue, String> {
    match numeric_value(value) {
        Some(number) => Ok(number),
        None => Err(format!("requires '{keyword}' to be a finite number")),
    }
}

fn non_negative_i64_schema_value(value: &Value, keyword: &str) -> Result<i64, String> {
    let number = numeric_schema_value(value, keyword)?;
    match number {
        NumericValue::Int(number) if number >= 0 => Ok(number),
        NumericValue::Float(number) if number >= 0.0 && number.fract() == 0.0 => Ok(number as i64),
        _ => Err(format!("requires '{keyword}' to be a non-negative integer")),
    }
}

fn string_schema_value<'a>(value: &'a Value, keyword: &str) -> Result<&'a str, String> {
    match value {
        Value::Str(text) => Ok(text.as_ref()),
        _ => Err(format!("requires '{keyword}' to be a string")),
    }
}

fn join_path(parent: &str, segment: &str) -> String {
    let escaped = segment.replace('~', "~0").replace('/', "~1");
    if parent.is_empty() {
        format!("/{escaped}")
    } else {
        format!("{parent}/{escaped}")
    }
}

fn reserve_diagnostic(state: &mut ValidationState, lengths: &[usize]) -> Result<(), String> {
    let bytes =
        lengths.iter().try_fold(state.diagnostic_bytes, |sum, length| sum.checked_add(*length));
    if state.diagnostic_count >= MAX_DIAGNOSTICS
        || bytes.is_none_or(|bytes| bytes > MAX_DIAGNOSTIC_BYTES)
    {
        return Err(format!("exceeded diagnostic limit ({MAX_DIAGNOSTICS} errors or {MAX_DIAGNOSTIC_BYTES} string bytes)"));
    }
    state.diagnostic_count += 1;
    state.diagnostic_bytes = bytes.unwrap();
    Ok(())
}

fn push_error(
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
    path: &str,
    keyword: &str,
    message: &str,
) -> Result<(), String> {
    reserve_diagnostic(state, &[path.len(), keyword.len(), message.len()])?;
    errors.push(ValidationError {
        path: path.to_string(),
        keyword: keyword.to_string(),
        message: message.to_string(),
    });
    Ok(())
}

fn push_property_error(
    state: &mut ValidationState,
    errors: &mut Vec<ValidationError>,
    parent: &str,
    name: &str,
    keyword: &str,
    message_parts: (&str, &str),
) -> Result<(), String> {
    let (prefix, suffix) = message_parts;
    let escapes = name.bytes().filter(|byte| matches!(byte, b'~' | b'/')).count();
    reserve_diagnostic(
        state,
        &[
            parent.len(),
            1,
            name.len(),
            escapes,
            keyword.len(),
            prefix.len(),
            name.len(),
            suffix.len(),
        ],
    )?;
    errors.push(ValidationError {
        path: join_path(parent, name),
        keyword: keyword.to_string(),
        message: format!("{prefix}{name}{suffix}"),
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{handle, json_schema_validate};
    use crate::interpreter::{DictMap, Value};
    use std::sync::Arc;

    #[test]
    fn diagnostic_budget_boundaries_and_overflow() {
        let mut state = super::ValidationState::default();
        super::reserve_diagnostic(&mut state, &[super::MAX_DIAGNOSTIC_BYTES]).unwrap();
        assert!(super::reserve_diagnostic(&mut state, &[1]).is_err());
        assert_eq!(state.diagnostic_count, 1);
        assert_eq!(state.diagnostic_bytes, super::MAX_DIAGNOSTIC_BYTES);
        assert!(super::reserve_diagnostic(&mut state, &[usize::MAX]).is_err());
        let mut state = super::ValidationState::default();
        for _ in 0..super::MAX_DIAGNOSTICS {
            super::reserve_diagnostic(&mut state, &[0]).unwrap();
        }
        assert!(super::reserve_diagnostic(&mut state, &[0]).is_err());
        assert_eq!(state.diagnostic_count, super::MAX_DIAGNOSTICS);
    }

    #[test]
    fn diagnostic_budget_counts_escaped_unicode_paths_exactly() {
        let mut state = super::ValidationState::default();
        let mut errors = Vec::new();
        super::push_property_error(
            &mut state,
            &mut errors,
            "/parent",
            "é~/",
            "required",
            ("property '", "' missing"),
        )
        .unwrap();
        assert_eq!(errors[0].path, "/parent/é~0~1");
        assert_eq!(
            state.diagnostic_bytes,
            errors[0].path.len() + errors[0].keyword.len() + errors[0].message.len()
        );
    }

    #[test]
    fn pattern_reuse_is_per_call_bounded_and_checks_uncached_patterns() {
        let mut state = super::ValidationState::default();
        let first = super::schema_pattern(&s("^first$"), &mut state).unwrap();
        let same = super::schema_pattern(&s("^first$"), &mut state).unwrap();
        assert!(Arc::ptr_eq(&first, &same));
        for i in 0..40 {
            let regex = super::schema_pattern(&s(&format!("^value{i}$")), &mut state).unwrap();
            assert!(regex.is_match(&format!("value{i}")));
        }
        assert_eq!(state.patterns.len(), 32);
        assert!(super::schema_pattern(&s("["), &mut state).is_err());
        assert!(super::ValidationState::default().patterns.is_empty());
    }

    fn s(value: &str) -> Value {
        Value::Str(Arc::new(value.to_string()))
    }

    fn a(values: Vec<Value>) -> Value {
        Value::Array(Arc::new(values))
    }

    fn d(values: Vec<(&str, Value)>) -> Value {
        let mut map = DictMap::default();
        for (key, value) in values {
            map.insert(Arc::<str>::from(key), value);
        }
        Value::Dict(Arc::new(map))
    }

    fn assert_valid(value: Value, schema: Value) {
        let errors = json_schema_validate(&value, &schema).expect("schema should be supported");
        assert!(errors.is_empty(), "expected valid value, got errors: {:?}", errors);
    }

    fn assert_invalid(value: Value, schema: Value, expected_path: &str, expected_keyword: &str) {
        let errors = json_schema_validate(&value, &schema).expect("schema should be supported");
        assert!(
            errors
                .iter()
                .any(|error| { error.path == expected_path && error.keyword == expected_keyword }),
            "expected {expected_keyword} at {expected_path}, got {errors:?}"
        );
    }

    #[test]
    fn validates_type_required_properties_and_additional_properties() {
        let schema = d(vec![
            ("type", s("object")),
            ("required", a(vec![s("name"), s("age")])),
            (
                "properties",
                d(vec![
                    ("name", d(vec![("type", s("string")), ("minLength", Value::Int(2))])),
                    ("age", d(vec![("type", s("integer")), ("minimum", Value::Int(0))])),
                ]),
            ),
            ("additionalProperties", Value::Bool(false)),
        ]);

        assert_valid(d(vec![("name", s("Kujo")), ("age", Value::Int(1))]), schema.clone());
        assert_invalid(
            d(vec![("name", s("K")), ("extra", Value::Bool(true))]),
            schema.clone(),
            "/age",
            "required",
        );
        assert_invalid(
            d(vec![("name", s("K")), ("age", Value::Int(1))]),
            schema,
            "/name",
            "minLength",
        );
    }

    #[test]
    fn optimized_integer_dictionaries_validate_like_plain_json_objects() {
        let schema = d(vec![
            ("type", s("object")),
            ("required", a(vec![s("0"), s("1")])),
            ("properties", d(vec![("1", d(vec![("type", s("null"))]))])),
            ("additionalProperties", d(vec![("type", s("integer"))])),
        ]);
        let dense = Value::DenseIntDictInt(Arc::new(vec![Some(7), None]));
        let full = Value::DenseIntDictIntFull(Arc::new(vec![7, 8]));
        let plain = d(vec![("0", Value::Int(7)), ("1", Value::Int(8))]);
        assert_valid(dense, schema.clone());
        assert_eq!(
            super::json_schema_validate(&full, &schema).unwrap(),
            super::json_schema_validate(&plain, &schema).unwrap(),
        );
        assert_invalid(full, schema, "/1", "type");
    }

    #[test]
    fn runtime_ref_to_annotation_reports_first_unsupported_keyword() {
        let schema = d(vec![
            ("$ref", s("#/default")),
            ("default", d(vec![("zzz", Value::Bool(true)), ("aaa", Value::Bool(true))])),
        ]);
        assert!(matches!(
            handle("json_schema_validate", &[Value::Int(1), schema]),
            Some(Value::Error(message)) if message == "json_schema_validate() unsupported schema keyword 'aaa'"
        ));
    }

    #[test]
    fn reuses_array_paths_without_leaking_indices_into_nested_errors() {
        let schema = d(vec![(
            "items",
            d(vec![("items", d(vec![("type", a(vec![s("string"), s("null")]))]))]),
        )]);
        let mut items = vec![Value::Null; 10];
        items.push(Value::Int(1));
        let value = a(vec![a(items), a(vec![Value::Bool(false)])]);
        let errors = super::json_schema_validate(&value, &schema).unwrap();
        assert_eq!(
            errors.iter().map(|error| error.path.as_str()).collect::<Vec<_>>(),
            ["/0/10", "/1/0"]
        );
        assert!(errors.iter().all(|error| error.message == "expected type string or null"));
    }

    #[test]
    fn wide_fixed_constants_compare_regardless_of_field_order() {
        let entries: Vec<_> = (0..12).map(|i| (format!("key_{i}"), Value::Int(i))).collect();
        let data = Value::dict(
            entries.iter().map(|(key, value)| (Arc::from(key.as_str()), value.clone())).collect(),
        );
        let (keys, mut values): (Vec<Arc<str>>, Vec<Value>) =
            entries.into_iter().rev().map(|(key, value)| (Arc::from(key), value)).unzip();
        values[0] = Value::Float(11.0);
        let schema = |values| {
            d(vec![(
                "const",
                Value::FixedDict { keys: Arc::new(keys.clone()), values: Arc::new(values) },
            )])
        };
        assert_valid(data.clone(), schema(values.clone()));
        values[0] = Value::Float(11.5);
        assert_invalid(data, schema(values), "", "const");
    }

    #[test]
    fn object_diagnostics_follow_key_order_across_representations() {
        let fixed = Value::FixedDict {
            keys: Arc::new(vec!["z".into(), "a".into()]),
            values: Arc::new(vec![Value::Null, Value::Null]),
        };
        let plain = d(vec![("a", Value::Null), ("z", Value::Null)]);
        let schema = d(vec![("additionalProperties", Value::Bool(false))]);
        for instance in [&fixed, &plain] {
            let errors = super::json_schema_validate(instance, &schema).unwrap();
            assert_eq!(
                errors.iter().map(|error| error.path.as_str()).collect::<Vec<_>>(),
                ["/a", "/z"]
            );
        }
    }

    #[test]
    fn validates_items_enum_const_numbers_strings_and_array_bounds() {
        let schema = d(vec![
            ("type", s("array")),
            ("minItems", Value::Int(2)),
            ("maxItems", Value::Int(3)),
            (
                "items",
                d(vec![
                    ("type", s("string")),
                    ("enum", a(vec![s("red"), s("blue")])),
                    ("pattern", s("^[a-z]+$")),
                    ("maxLength", Value::Int(4)),
                ]),
            ),
        ]);

        assert_valid(a(vec![s("red"), s("blue")]), schema.clone());
        assert_invalid(a(vec![s("red"), s("green")]), schema.clone(), "/1", "enum");
        assert_invalid(a(vec![s("red"), s("BLUE")]), schema.clone(), "/1", "pattern");
        assert_invalid(a(vec![s("red"), s("blue"), s("red"), s("blue")]), schema, "", "maxItems");

        let number_schema = d(vec![
            ("type", s("number")),
            ("minimum", Value::Float(1.5)),
            ("maximum", Value::Int(2)),
        ]);
        assert_valid(Value::Int(2), number_schema.clone());
        assert_invalid(Value::Int(3), number_schema, "", "maximum");
        assert_invalid(
            Value::Int(9_007_199_254_740_993),
            d(vec![("maximum", Value::Int(9_007_199_254_740_992))]),
            "",
            "maximum",
        );
        assert_valid(Value::Float(2.0), d(vec![("type", s("integer"))]));

        let const_schema = d(vec![("const", d(vec![("ok", Value::Bool(true))]))]);
        assert_invalid(d(vec![("ok", Value::Bool(false))]), const_schema, "", "const");
    }

    #[test]
    fn validates_any_one_all_of_and_local_refs() {
        let schema = d(vec![
            (
                "$defs",
                d(vec![("name", d(vec![("type", s("string")), ("minLength", Value::Int(2))]))]),
            ),
            (
                "allOf",
                a(vec![d(vec![("type", s("object"))]), d(vec![("required", a(vec![s("name")]))])]),
            ),
            ("properties", d(vec![("name", d(vec![("$ref", s("#/$defs/name"))]))])),
            (
                "anyOf",
                a(vec![
                    d(vec![("properties", d(vec![("mode", d(vec![("const", s("a"))]))]))]),
                    d(vec![("properties", d(vec![("mode", d(vec![("const", s("b"))]))]))]),
                ]),
            ),
        ]);

        assert_valid(d(vec![("name", s("Kujo")), ("mode", s("a"))]), schema.clone());
        assert_invalid(
            d(vec![("name", s("K")), ("mode", s("a"))]),
            schema.clone(),
            "/name",
            "minLength",
        );
        assert_invalid(d(vec![("name", s("Kujo")), ("mode", s("c"))]), schema, "", "anyOf");

        let one_of = d(vec![(
            "oneOf",
            a(vec![d(vec![("type", s("number"))]), d(vec![("type", s("integer"))])]),
        )]);
        assert_invalid(Value::Int(1), one_of, "", "oneOf");
    }

    #[test]
    fn accepts_standard_annotation_keywords_and_rejects_unknown_keywords() {
        let annotations = d(vec![
            ("$schema", s("https://json-schema.org/draft/2020-12/schema")),
            ("$id", s("https://example.com/schema.json")),
            ("$comment", s("fixture")),
            ("title", s("Fixture")),
            ("description", s("Annotation coverage")),
            ("default", Value::Int(0)),
            ("examples", a(vec![Value::Int(1)])),
            ("format", s("uri")),
            ("deprecated", Value::Bool(false)),
            ("readOnly", Value::Bool(true)),
            ("writeOnly", Value::Bool(false)),
            ("type", s("integer")),
            ("exclusiveMinimum", Value::Int(0)),
            ("exclusiveMaximum", Value::Int(2)),
        ]);
        assert!(json_schema_validate(&Value::Int(1), &annotations).is_ok());
        assert_invalid(Value::Int(0), annotations.clone(), "", "exclusiveMinimum");
        assert_invalid(Value::Int(2), annotations, "", "exclusiveMaximum");

        let unknown = json_schema_validate(&Value::Int(1), &d(vec![("unknownKeyword", s("x"))]))
            .expect_err("unsupported keyword should reject schema");
        assert!(unknown.contains("unsupported schema keyword 'unknownKeyword'"));
    }

    #[test]
    fn rejects_malformed_schemas_and_ref_cycles() {
        let bad_pattern = json_schema_validate(&s("x"), &d(vec![("pattern", s("["))])).unwrap_err();
        assert!(bad_pattern.contains("invalid pattern"));

        let cycle_schema = d(vec![("$ref", s("#"))]);
        let cycle = json_schema_validate(&Value::Int(1), &cycle_schema).unwrap_err();
        assert!(cycle.contains("cyclic $ref") || cycle.contains("recursion depth"));
    }

    #[test]
    fn guards_large_arrays_and_returns_result_shape() {
        let values = (0..=super::MAX_INSTANCE_ARRAY_ITEMS).map(|n| Value::Int(n as i64)).collect();
        let too_large = json_schema_validate(
            &Value::Array(Arc::new(values)),
            &d(vec![("items", d(vec![("type", s("integer"))]))]),
        )
        .unwrap_err();
        assert!(too_large.contains("array exceeds item limit"));

        let result =
            handle("json_schema_validate", &[Value::Int(1), d(vec![("type", s("string"))])])
                .expect("handler should return value");
        match result {
            Value::Dict(map) => {
                assert!(matches!(map.get("valid"), Some(Value::Bool(false))));
                match map.get("errors") {
                    Some(Value::Array(errors)) => assert_eq!(errors.len(), 1),
                    other => panic!("expected errors array, got {:?}", other),
                }
            }
            other => panic!("expected validation result dict, got {:?}", other),
        }
    }
}
