use crate::ast::{Expr, Pattern, Stmt};
use crate::errors::{ErrorKind, KujoError};
use crate::interpreter::{Environment, Interpreter, RuntimeCapabilityPolicy, Value};
use crate::lexer::tokenize_with_file;
use crate::parser::Parser;
use crate::path_security;
use crate::runtime_limits::{
    read_file_bounded, read_regular_file_bounded, DEFAULT_MAX_SOURCE_BYTES,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Represents a loaded module with its exported symbols.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Module {
    pub name: String,
    pub path: PathBuf,
    pub exports: HashMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct ModuleCacheKey {
    package_root: PathBuf,
    module_path: PathBuf,
}

#[derive(Debug, Clone)]
struct CachedModule {
    module: Arc<Module>,
    source_state: ModuleSourceState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ModuleSourceState {
    modified: Option<SystemTime>,
    len: u64,
    #[cfg(unix)]
    identity: Option<(u64, u64, i64, i64)>,
    #[cfg(windows)]
    created: Option<u64>,
}

#[derive(Debug, Clone)]
struct LoadingModule {
    module_name: String,
    cache_key: ModuleCacheKey,
}

#[derive(Debug, Clone)]
struct ResolvedModulePath {
    module_path: PathBuf,
    cache_key: ModuleCacheKey,
}

const MAX_MODULE_INITIALIZATION_DEPTH: usize = 64;
const SEARCH_MODULE_PATH: &str = "<stdlib>/std.search.kujo";
const FIND_MODULE_PATH: &str = "<stdlib>/std.find.kujo";

pub(crate) fn embedded_module_path(name: &str) -> Option<PathBuf> {
    match name {
        "std.stream" => Some(PathBuf::from("<stdlib>/std.stream.kujo")),
        "std.fs" => Some(PathBuf::from("<stdlib>/std.fs.kujo")),
        "std.process" => Some(PathBuf::from("<stdlib>/std.process.kujo")),
        "std.terminal" => Some(PathBuf::from("<stdlib>/std.terminal.kujo")),
        "std.search" => Some(PathBuf::from(SEARCH_MODULE_PATH)),
        "std.du" => Some(PathBuf::from("<stdlib>/std.du.kujo")),
        "std.awk" => Some(PathBuf::from("<stdlib>/std.awk.kujo")),
        "std.jq" => Some(PathBuf::from("<stdlib>/std.jq.kujo")),
        "std.find" => Some(PathBuf::from(FIND_MODULE_PATH)),
        _ => None,
    }
}

fn embedded_module_source(path: &Path) -> Option<&'static str> {
    if path == Path::new("<stdlib>/std.stream.kujo") {
        return Some(include_str!("../modules/stream.kujo"));
    }
    if path == Path::new("<stdlib>/std.fs.kujo") {
        return Some(include_str!("../modules/fs.kujo"));
    }
    if path == Path::new("<stdlib>/std.process.kujo") {
        return Some(include_str!("../modules/process.kujo"));
    }
    if path == Path::new("<stdlib>/std.terminal.kujo") {
        return Some(include_str!("../modules/terminal.kujo"));
    }
    if path == Path::new("<stdlib>/std.du.kujo") {
        return Some(include_str!("../modules/du.kujo"));
    }
    if path == Path::new("<stdlib>/std.awk.kujo") {
        return Some(include_str!("../modules/awk.kujo"));
    }
    if path == Path::new("<stdlib>/std.jq.kujo") {
        return Some(include_str!("../modules/jq.kujo"));
    }
    if path == Path::new(SEARCH_MODULE_PATH) {
        Some(include_str!("../modules/search.kujo"))
    } else if path == Path::new(FIND_MODULE_PATH) {
        Some(include_str!("../modules/find.kujo"))
    } else {
        None
    }
}

pub(crate) fn read_module_source(path: &Path) -> io::Result<String> {
    if let Some(source) = embedded_module_source(path) {
        return Ok(source.to_owned());
    }
    let (file, metadata) = path_security::open_regular_file(path)?;
    decode_module_source(&file, &metadata)
}

fn decode_module_source(file: &fs::File, metadata: &fs::Metadata) -> io::Result<String> {
    let bytes = read_file_bounded(file, metadata, DEFAULT_MAX_SOURCE_BYTES)?.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Module source exceeds maximum allowed {DEFAULT_MAX_SOURCE_BYTES} bytes"),
        )
    })?;
    String::from_utf8(bytes).map_err(|_| {
        io::Error::new(io::ErrorKind::InvalidData, "stream did not contain valid UTF-8")
    })
}

fn read_module_for_initialization(path: &Path) -> io::Result<(String, Option<ModuleSourceState>)> {
    if let Some(source) = embedded_module_source(path) {
        return Ok((source.to_owned(), Some(ModuleSourceState::embedded(source))));
    }

    let (file, metadata) = path_security::open_regular_file(path)?;
    let source = decode_module_source(&file, &metadata)?;
    let before = ModuleSourceState::from_metadata(&metadata);
    let stable = before.is_some()
        && file.metadata().ok().as_ref().and_then(ModuleSourceState::from_metadata) == before;
    Ok((source, if stable { before } else { None }))
}

impl ModuleSourceState {
    fn embedded(source: &str) -> Self {
        Self {
            modified: None,
            len: source.len() as u64,
            #[cfg(unix)]
            identity: None,
            #[cfg(windows)]
            created: None,
        }
    }

    fn from_metadata(metadata: &fs::Metadata) -> Option<Self> {
        if !metadata.is_file() {
            return None;
        }
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        #[cfg(windows)]
        use std::os::windows::fs::MetadataExt;
        Some(Self {
            modified: Some(metadata.modified().ok()?),
            len: metadata.len(),
            #[cfg(unix)]
            identity: Some((
                metadata.dev(),
                metadata.ino(),
                metadata.ctime(),
                metadata.ctime_nsec(),
            )),
            #[cfg(windows)]
            created: Some(metadata.creation_time()),
        })
    }

    fn from_path(path: &Path) -> Option<Self> {
        if let Some(source) = embedded_module_source(path) {
            return Some(Self::embedded(source));
        }
        fs::metadata(path).ok().as_ref().and_then(Self::from_metadata)
    }
}

/// Manages module loading, caching, and resolution.
pub struct ModuleLoader {
    pub(crate) embedded_root: Option<PathBuf>,
    pinned_sources: HashMap<PathBuf, String>,
    // Some(empty) also closes resolution. Never mix a sealed bundle with ambient modules.
    pub(crate) bundled: Option<std::collections::BTreeMap<String, String>>,
    /// Authority used to evaluate this loader's cached module initializers.
    capability_policy: RuntimeCapabilityPolicy,
    /// Cache of loaded modules to avoid re-parsing.
    loaded_modules: HashMap<ModuleCacheKey, CachedModule>,
    /// Stack of modules currently being loaded (for circular import detection).
    loading_stack: Vec<LoadingModule>,
    /// O(1) index for modules currently being loaded.
    loading_stack_index: HashMap<ModuleCacheKey, usize>,
    /// Search paths for module resolution.
    search_paths: Vec<PathBuf>,
    /// Locations used to discover lockfile-derived package roots. Discovery is
    /// deferred until the first import so scripts without imports do no
    /// filesystem traversal or lockfile parsing during startup.
    automatic_search_starts: Vec<PathBuf>,
    automatic_search_paths: RefCell<Option<Vec<PathBuf>>>,
}

impl ModuleLoader {
    fn runtime_error(message: String) -> Box<KujoError> {
        Box::new(KujoError::new(
            ErrorKind::RuntimeError,
            message,
            crate::errors::SourceLocation::unknown(),
        ))
    }

    fn runtime_error_with_help(message: String, help: String) -> Box<KujoError> {
        Box::new(
            KujoError::new(
                ErrorKind::RuntimeError,
                message,
                crate::errors::SourceLocation::unknown(),
            )
            .with_help(help),
        )
    }

    fn collect_pattern_bindings(pattern: &Pattern, names: &mut Vec<String>) {
        match pattern {
            Pattern::Identifier(name) => names.push(name.clone()),
            Pattern::Array { elements, rest } => {
                for element in elements {
                    Self::collect_pattern_bindings(element, names);
                }
                if let Some(rest_name) = rest {
                    names.push(rest_name.clone());
                }
            }
            Pattern::Dict { keys, rest } => {
                names.extend(keys.iter().cloned());
                if let Some(rest_name) = rest {
                    names.push(rest_name.clone());
                }
            }
            Pattern::Ignore => {}
        }
    }

    fn collect_export_bindings(stmt: &Stmt, names: &mut Vec<String>) {
        match stmt {
            Stmt::Let { pattern, .. } => Self::collect_pattern_bindings(pattern, names),
            Stmt::Const { name, .. }
            | Stmt::FuncDef { name, .. }
            | Stmt::StructDef { name, .. } => names.push(name.clone()),
            Stmt::EnumDef { name, variants } => {
                for variant in variants {
                    names.push(format!("{}::{}", name, variant));
                }
            }
            Stmt::Assign { target, .. } => {
                if let Expr::Identifier(name) = target {
                    names.push(name.clone());
                }
            }
            Stmt::ExprStmt(Expr::Identifier(name)) => names.push(name.clone()),
            Stmt::Block(stmts) => {
                for nested_stmt in stmts {
                    Self::collect_export_bindings(nested_stmt, names);
                }
            }
            Stmt::Export { stmt } => Self::collect_export_bindings(stmt, names),
            _ => {}
        }
    }

    pub(crate) fn collect_exported_symbol_names(program: &[Stmt]) -> Vec<String> {
        let mut names = Vec::new();
        for stmt in program {
            if let Stmt::Export { stmt } = stmt {
                Self::collect_export_bindings(stmt, &mut names);
            }
        }

        let mut deduped = Vec::new();
        let mut seen = HashSet::new();
        for name in names {
            if seen.insert(name.clone()) {
                deduped.push(name);
            }
        }

        deduped
    }

    fn bind_export_value_to_module_env(
        value: Value,
        module_env: &Arc<Mutex<Environment>>,
    ) -> Value {
        match value {
            Value::Function(params, body, captured_env) => {
                let bound_env = captured_env.or_else(|| Some(Arc::clone(module_env)));
                Value::Function(params, body, bound_env)
            }
            Value::AsyncFunction(params, body, captured_env) => {
                let bound_env = captured_env.or_else(|| Some(Arc::clone(module_env)));
                Value::AsyncFunction(params, body, bound_env)
            }
            Value::StructDef { name, field_names, methods } => {
                let mut bound_methods = HashMap::new();
                for (method_name, method_value) in methods {
                    bound_methods.insert(
                        method_name,
                        Self::bind_export_value_to_module_env(method_value, module_env),
                    );
                }
                Value::StructDef { name, field_names, methods: bound_methods }
            }
            other => other,
        }
    }

    /// Creates a new module loader with default search paths.
    pub fn new() -> Self {
        #[cfg(test)]
        MODULE_LOADER_INITIALIZATIONS.with(|count| count.set(count.get() + 1));
        let mut loader = Self::transfer_placeholder();
        loader.search_paths = initial_module_search_paths();
        loader.automatic_search_starts.push(current_working_directory());
        loader
    }

    /// Empty parking space while a callback borrows its caller's loader.
    /// This must be replaced before executing code that can import modules.
    pub(crate) fn transfer_placeholder() -> Self {
        ModuleLoader {
            bundled: None,
            embedded_root: None,
            pinned_sources: HashMap::new(),
            capability_policy: RuntimeCapabilityPolicy::trusted(),
            loaded_modules: HashMap::new(),
            loading_stack: Vec::new(),
            loading_stack_index: HashMap::new(),
            search_paths: Vec::new(),
            automatic_search_starts: Vec::new(),
            automatic_search_paths: RefCell::new(None),
        }
    }

    pub(crate) fn set_capability_policy(&mut self, policy: RuntimeCapabilityPolicy) {
        if self.capability_policy != policy {
            // Evaluated exports may contain data or handles acquired under the
            // previous authority. Never reuse them under a different policy.
            self.loaded_modules.clear();
            self.capability_policy = policy;
        }
    }

    /// Adds a search path for module resolution.
    #[allow(dead_code)]
    pub fn add_search_path<P: AsRef<Path>>(&mut self, path: P) {
        self.register_search_path(path.as_ref());
        // Explicit re-registration refreshes lockfile discovery.
        *self.automatic_search_paths.borrow_mut() = None;
    }

    fn register_search_path(&mut self, path: &Path) {
        if !self.search_paths.iter().any(|existing| existing == path) {
            self.search_paths.push(path.to_path_buf());
        }
        if !self.automatic_search_starts.iter().any(|existing| existing == path) {
            self.automatic_search_starts.push(path.to_path_buf());
            *self.automatic_search_paths.get_mut() = None;
        }
    }

    fn module_search_roots(&self) -> Vec<PathBuf> {
        let mut roots = Vec::new();

        if let Some(active_module) = self.loading_stack.last() {
            if !active_module.cache_key.package_root.as_os_str().is_empty() {
                roots.push(active_module.cache_key.package_root.clone());
            }
        }

        roots.extend(self.search_paths.iter().cloned());
        if let Some(root) = &self.embedded_root {
            let mut projects = HashSet::new();
            for start in &self.automatic_search_starts {
                if let Some(project) = start
                    .ancestors()
                    .take_while(|p| p.starts_with(root))
                    .find(|p| p.join("kennel.lock").is_file())
                {
                    if projects.insert(project)
                        && project
                            .join("kennel.lock")
                            .canonicalize()
                            .is_ok_and(|p| p.starts_with(root))
                    {
                        roots.extend(kennel_package_search_paths(project));
                    }
                }
            }
            return roots;
        }
        let mut automatic_search_paths = self.automatic_search_paths.borrow_mut();
        let automatic_search_paths = automatic_search_paths.get_or_insert_with(|| {
            if isolated_imports_enabled() {
                return Vec::new();
            }
            let mut visited_projects = HashSet::new();
            self.automatic_search_starts
                .iter()
                .filter_map(|path| nearest_kennel_project_root(path))
                .filter(|root| visited_projects.insert(root.clone()))
                .flat_map(|root| kennel_package_search_paths(&root))
                .collect()
        });
        roots.extend(automatic_search_paths.iter().cloned());
        roots
    }

    fn module_resolution_candidates(
        &self,
        module_name: &str,
    ) -> Result<Vec<PathBuf>, Box<KujoError>> {
        let mut candidates = Vec::new();
        let mut seen = HashSet::new();

        let flat_filename = format!("{}.kujo", module_name);
        let normalized_flat = path_security::sanitize_relative_path(
            &flat_filename,
            "module import",
        )
        .map_err(|error| {
            Self::runtime_error(format!("Unsafe module import '{}': {}", module_name, error))
        })?;
        if seen.insert(normalized_flat.clone()) {
            candidates.push(normalized_flat);
        }

        if module_name.contains('.') {
            let segments: Vec<&str> = module_name.split('.').collect();
            if segments.iter().any(|segment| segment.is_empty()) {
                return Err(Self::runtime_error(format!(
                    "Unsafe module import '{}': dotted module path contains an empty segment",
                    module_name
                )));
            }

            let nested_filename = format!("{}.kujo", segments.join("/"));
            let normalized_nested = path_security::sanitize_relative_path(
                &nested_filename,
                "module import",
            )
            .map_err(|error| {
                Self::runtime_error(format!("Unsafe module import '{}': {}", module_name, error))
            })?;

            if seen.insert(normalized_nested.clone()) {
                candidates.push(normalized_nested);
            }
        }

        Ok(candidates)
    }

    fn missing_module_help(module_name: &str) -> String {
        format!(
            "Check that '{}' exists as a flat <module>.kujo file or a nested src/... path under the package root, and confirm the import name matches the on-disk layout.",
            module_name
        )
    }

    /// Resolves a module name to a file path.
    fn resolve_module_path(
        &self,
        module_name: &str,
    ) -> Result<Option<ResolvedModulePath>, Box<KujoError>> {
        if let Some(bundle) = &self.bundled {
            let root = PathBuf::from("<bytecode>");
            let module_path = root.join(format!("{module_name}.kujo"));
            return Ok(bundle.contains_key(module_name).then(|| ResolvedModulePath {
                cache_key: ModuleCacheKey { package_root: root, module_path: module_path.clone() },
                module_path,
            }));
        }
        let resolution_candidates = self.module_resolution_candidates(module_name)?;

        let mut visited_roots = HashSet::new();

        for search_path in self.module_search_roots() {
            let canonical_search_root =
                match path_security::canonicalize_root(&search_path, "module search path") {
                    Ok(path) => path,
                    Err(_) => continue,
                };

            if self
                .embedded_root
                .as_ref()
                .is_some_and(|root| !canonical_search_root.starts_with(root))
            {
                continue;
            }
            if !visited_roots.insert(canonical_search_root.clone()) {
                continue;
            }

            for normalized_filename in &resolution_candidates {
                let full_path = canonical_search_root.join(normalized_filename);
                let canonical_module_path = match fs::canonicalize(&full_path) {
                    Ok(path) => path,
                    Err(error)
                        if matches!(
                            error.kind(),
                            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                        ) =>
                    {
                        continue
                    }
                    Err(error) => {
                        return Err(Self::runtime_error(format!(
                            "Failed to resolve module '{}' path '{}': {}",
                            module_name,
                            full_path.display(),
                            error
                        )));
                    }
                };

                if path_security::ensure_path_within_root(
                    &canonical_module_path,
                    &canonical_search_root,
                    "module import path",
                )
                .is_err()
                {
                    return Err(Self::runtime_error(format!(
                            "Unsafe module import '{}': resolved path '{}' escapes module search root '{}'",
                            module_name,
                            canonical_module_path.display(),
                            canonical_search_root.display()
                        )));
                }

                return Ok(Some(ResolvedModulePath {
                    module_path: canonical_module_path.clone(),
                    cache_key: ModuleCacheKey {
                        package_root: if self.embedded_root.is_some() {
                            canonical_module_path
                                .parent()
                                .unwrap_or(&canonical_search_root)
                                .to_owned()
                        } else {
                            canonical_search_root.clone()
                        },
                        module_path: canonical_module_path,
                    },
                }));
            }
        }

        Ok(embedded_module_path(module_name).map(|module_path| ResolvedModulePath {
            cache_key: ModuleCacheKey {
                package_root: PathBuf::new(),
                module_path: module_path.clone(),
            },
            module_path,
        }))
    }

    /// Loads a module by name, returning cached version if available.
    pub fn load_module(&mut self, module_name: &str) -> Result<Module, Box<KujoError>> {
        self.load_shared_module(module_name).map(|module| (*module).clone())
    }

    fn load_shared_module(&mut self, module_name: &str) -> Result<Arc<Module>, Box<KujoError>> {
        let resolved_module = self.resolve_module_path(module_name)?.ok_or_else(|| {
            let help = Self::missing_module_help(module_name);
            Self::runtime_error_with_help(
                format!("Module not found: {}; {}", module_name, help),
                help,
            )
        })?;
        self.load_resolved(module_name, resolved_module, None)
    }

    pub(crate) fn load_entry(
        &mut self,
        path: &Path,
        source: String,
    ) -> Result<Arc<Module>, Box<KujoError>> {
        let module_path = path.to_owned();
        let cache_key = ModuleCacheKey {
            package_root: path.parent().unwrap().to_owned(),
            module_path: module_path.clone(),
        };
        self.load_resolved(
            &path.to_string_lossy(),
            ResolvedModulePath { module_path, cache_key },
            Some(source),
        )
    }

    pub(crate) fn pinned_source(&self, path: &Path) -> Option<&str> {
        self.pinned_sources.get(path).map(String::as_str)
    }

    fn load_resolved(
        &mut self,
        module_name: &str,
        resolved_module: ResolvedModulePath,
        entry: Option<String>,
    ) -> Result<Arc<Module>, Box<KujoError>> {
        let cache_key = resolved_module.cache_key.clone();

        if let Some(cycle_start) = self.loading_stack_index.get(&cache_key).copied() {
            let mut import_chain: Vec<String> = self.loading_stack[cycle_start..]
                .iter()
                .map(|entry| entry.module_name.clone())
                .collect();
            import_chain.push(module_name.to_string());
            return Err(Self::runtime_error(format!(
                "Circular import detected: {}",
                import_chain.join(" -> ")
            )));
        }

        if let Some(cached_module) = self.loaded_modules.get(&cache_key) {
            if self.embedded_root.is_some()
                || self.bundled.is_some()
                || ModuleSourceState::from_path(&resolved_module.module_path).as_ref()
                    == Some(&cached_module.source_state)
            {
                return Ok(Arc::clone(&cached_module.module));
            }
        }

        self.loaded_modules.remove(&cache_key);
        if self.loading_stack.len() >= MAX_MODULE_INITIALIZATION_DEPTH {
            return Err(Self::runtime_error(format!(
                "Module initialization depth exceeds {MAX_MODULE_INITIALIZATION_DEPTH} while loading '{module_name}'"
            )));
        }

        let loading_stack_position = self.loading_stack.len();
        self.loading_stack.push(LoadingModule {
            module_name: module_name.to_string(),
            cache_key: cache_key.clone(),
        });
        self.loading_stack_index.insert(cache_key.clone(), loading_stack_position);

        let load_result = (|| {
            let module_path = resolved_module.module_path.clone();
            let (source, source_state) = if let Some(source) = entry {
                (source, None)
            } else if let Some(bundle) = &self.bundled {
                let source = bundle
                    .get(module_name)
                    .ok_or_else(|| Self::runtime_error("Missing bundled module".into()))?;
                (source.clone(), Some(ModuleSourceState::embedded(source)))
            } else {
                read_module_for_initialization(&module_path).map_err(|e| {
                    Self::runtime_error(format!("Failed to read module '{}': {}", module_name, e))
                })?
            };

            let tokens = tokenize_with_file(&source, Some(&module_path.to_string_lossy()))
                .map_err(|diagnostics| {
                    let first = diagnostics
                        .first()
                        .map(|diagnostic| {
                            format!(
                                "{}:{}: {}",
                                diagnostic.line, diagnostic.column, diagnostic.message
                            )
                        })
                        .unwrap_or_else(|| "unknown lexer error".to_string());
                    Self::runtime_error(format!(
                        "Failed to tokenize module '{}': {}",
                        module_name, first
                    ))
                })?;
            // Parsed declarations own their strings. Release the source
            // and token storage before a nested import starts another parse.
            let pinned = self.embedded_root.is_some().then_some(source);
            let parse_output = Parser::new(tokens).parse_without_ast_spans();
            if !parse_output.diagnostics.is_empty() {
                let first = parse_output
                    .diagnostics
                    .first()
                    .map(|diagnostic| {
                        format!("{}:{}: {}", diagnostic.line, diagnostic.column, diagnostic.message)
                    })
                    .unwrap_or_else(|| "unknown parser error".to_string());
                return Err(Self::runtime_error(format!(
                    "Failed to parse module '{}': {}",
                    module_name, first
                )));
            }
            let program = parse_output.stmts;
            let export_names = Self::collect_exported_symbol_names(&program);

            let policy = self.capability_policy.clone();
            let mut active_loader = std::mem::replace(self, Self::transfer_placeholder());
            if active_loader.bundled.is_none() && embedded_module_source(&module_path).is_none() {
                if let Some(parent) = module_path.parent() {
                    active_loader.register_search_path(parent);
                }
            }
            let mut interpreter = Interpreter::for_import(policy, active_loader);
            interpreter.source_file = Some(module_path.to_string_lossy().to_string());
            stacker::maybe_grow(512 * 1024, 2 * 1024 * 1024, || {
                interpreter.eval_owned_module(program)
            });

            *self = std::mem::replace(&mut interpreter.module_loader, Self::transfer_placeholder());

            if let Some(return_value) = interpreter.return_value.take() {
                match return_value {
                    Value::Error(message) => {
                        return Err(Self::runtime_error(format!(
                            "Failed to evaluate module '{}': {}",
                            module_name, message
                        )));
                    }
                    Value::ErrorObject { message, .. } => {
                        return Err(Self::runtime_error(format!(
                            "Failed to evaluate module '{}': {}",
                            module_name, message
                        )));
                    }
                    _ => {}
                }
            }

            // Resolve exports before compacting native defaults. The module
            // interpreter is finished, so its environment can become the
            // shared owner without cloning every builtin and private binding.
            let mut exports = HashMap::with_capacity(export_names.len());
            for export_name in export_names {
                let value = interpreter.env.get(&export_name).ok_or_else(|| {
                    Self::runtime_error(format!(
                        "Exported symbol '{}' was not defined in module '{}'",
                        export_name, module_name
                    ))
                })?;
                exports.insert(export_name, value);
            }
            interpreter.env.share_module_defaults();
            let module_env = Arc::new(Mutex::new(interpreter.env));
            for value in exports.values_mut() {
                let raw = std::mem::replace(value, Value::Null);
                *value = Self::bind_export_value_to_module_env(raw, &module_env);
            }

            let module =
                Arc::new(Module { name: module_name.to_string(), path: module_path, exports });
            if let Some(source) = pinned {
                let state = ModuleSourceState::embedded(&source);
                self.pinned_sources.insert(module.path.clone(), source);
                return Ok((module, Some(state)));
            }
            Ok((module, source_state))
        })();

        if let Some(loading_module) = self.loading_stack.pop() {
            self.loading_stack_index.remove(&loading_module.cache_key);
        }

        let (module, source_state) = load_result?;
        // Cache only the file actually read, and only while that identity
        // still describes the current path after initializer side effects.
        if let Some(source_state) = source_state {
            if self.embedded_root.is_some()
                || self.bundled.is_some()
                || ModuleSourceState::from_path(&module.path).as_ref() == Some(&source_state)
            {
                self.loaded_modules
                    .insert(cache_key, CachedModule { module: Arc::clone(&module), source_state });
            }
        }

        Ok(module)
    }

    fn exported_symbol(
        module: &Module,
        module_name: &str,
        symbol_name: &str,
    ) -> Result<Value, Box<KujoError>> {
        module.exports.get(symbol_name).cloned().ok_or_else(|| {
            Self::runtime_error(format!(
                "Symbol '{}' not found in module '{}'",
                symbol_name, module_name
            ))
        })
    }

    /// Gets a specific symbol from a module.
    pub fn get_symbol(
        &mut self,
        module_name: &str,
        symbol_name: &str,
    ) -> Result<Value, Box<KujoError>> {
        let module = self.load_shared_module(module_name)?;
        Self::exported_symbol(&module, module_name, symbol_name)
    }

    pub(crate) fn get_symbols(
        &mut self,
        module_name: &str,
        symbols: &[&str],
    ) -> Result<Vec<Value>, Box<KujoError>> {
        let module = self.load_shared_module(module_name)?;
        symbols.iter().map(|name| Self::exported_symbol(&module, module_name, name)).collect()
    }

    /// Gets all exports from a module.
    pub fn get_all_exports(
        &mut self,
        module_name: &str,
    ) -> Result<HashMap<String, Value>, Box<KujoError>> {
        let module = self.load_shared_module(module_name)?;
        Ok(module.exports.clone())
    }
}

/// Opt-in for installed tools: preserve cwd for I/O without importing its modules.
/// Inherited by child Kujo processes launched by packaged script entry points.
pub fn isolated_imports_enabled() -> bool {
    std::env::var("KUJO_ISOLATED_IMPORTS").as_deref() == Ok("1")
}

/// Return the source directory and, for a source under src/, its project root.
pub fn entry_script_search_paths(entry_file: &Path) -> Vec<PathBuf> {
    let mut search_paths = Vec::with_capacity(2);

    if let Some(parent) = entry_file.parent() {
        let normalized_parent = if parent.as_os_str().is_empty() { Path::new(".") } else { parent };
        search_paths.push(normalized_parent.to_path_buf());

        if parent.file_name().and_then(|name| name.to_str()) == Some("src") {
            if let Some(project_root) = parent.parent() {
                let normalized_root =
                    if project_root.as_os_str().is_empty() { Path::new(".") } else { project_root };
                search_paths.push(normalized_root.to_path_buf());
            }
        }
    }

    search_paths
}

pub fn initial_module_search_paths() -> Vec<PathBuf> {
    let mut paths = if isolated_imports_enabled() {
        Vec::new()
    } else {
        vec![PathBuf::from("."), PathBuf::from("./modules")]
    };
    paths.extend(configured_module_search_paths());
    paths
}

/// Returns additional module roots configured for the current process.
///
/// The path-list environment variable lets an installed Kujo executable use
/// first-party source modules without requiring every consumer repository to
/// vendor a copy. Local project roots remain ahead of these shared roots.
pub fn configured_module_search_paths() -> Vec<PathBuf> {
    std::env::var_os("KUJO_MODULE_PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default()
}

fn current_working_directory() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
thread_local! {
    static MODULE_LOADER_INITIALIZATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) fn module_loader_initialization_count() -> usize {
    MODULE_LOADER_INITIALIZATIONS.with(std::cell::Cell::get)
}

/// Returns the installed package roots belonging to the nearest Kennel project.
///
/// Kennel's lockfile is the authority here: directories that merely happen to
/// exist below `kennel_packages` are not added to the runtime search path. This
/// keeps package discovery project-scoped and prevents stale or unlocked source
/// trees from shadowing a resolved dependency.
pub fn automatic_kennel_package_search_paths(start: &Path) -> Vec<PathBuf> {
    if isolated_imports_enabled() {
        return Vec::new();
    }
    let Some(project_root) = nearest_kennel_project_root(start) else {
        return Vec::new();
    };
    kennel_package_search_paths(&project_root)
}

fn kennel_package_search_paths(project_root: &Path) -> Vec<PathBuf> {
    let Some(lockfile) = read_kennel_lockfile(project_root) else {
        return Vec::new();
    };
    let Some(packages) = lockfile.get("package").and_then(toml::Value::as_array) else {
        return Vec::new();
    };
    let packages_root = project_root.join("kennel_packages");
    let Ok(canonical_packages_root) =
        path_security::canonicalize_root(&packages_root, "Kennel package root")
    else {
        return Vec::new();
    };

    let mut entries: Vec<(&str, PathBuf)> = packages
        .iter()
        .filter_map(|entry| {
            let name = entry.get("name")?.as_str()?;
            let install_path = entry.get("install_path")?.as_str()?;
            let canonical = resolve_kennel_install_path(&canonical_packages_root, install_path)?;
            Some((name, canonical))
        })
        .collect();

    entries.sort_by(|left, right| left.0.cmp(right.0));
    entries.dedup_by(|left, right| left.0 == right.0);
    entries.into_iter().map(|(_, path)| path).collect()
}

/// Returns the locked Kennel install path for one package name, resolved from
/// the nearest Kennel project. Kennel's lockfile remains the authority: an
/// `mcp` directory that merely exists below `kennel_packages` without a locked
/// `[[package]]` entry is never selected. The resolved path is canonicalized
/// and verified to stay inside the project's `kennel_packages` root.
pub fn locked_kennel_package_path(start: &Path, package_name: &str) -> Option<PathBuf> {
    let Some(project_root) = nearest_kennel_project_root(start) else {
        return None;
    };
    let lockfile = read_kennel_lockfile(&project_root)?;
    let packages = lockfile.get("package").and_then(toml::Value::as_array)?;

    let packages_root = project_root.join("kennel_packages");
    let canonical_packages_root =
        path_security::canonicalize_root(&packages_root, "Kennel package root").ok()?;
    packages
        .iter()
        .filter(|entry| entry.get("name").and_then(toml::Value::as_str) == Some(package_name))
        .filter_map(|entry| entry.get("install_path").and_then(toml::Value::as_str))
        .find_map(|path| resolve_kennel_install_path(&canonical_packages_root, path))
}

const MAX_KENNEL_LOCKFILE_BYTES: usize = 8 * 1024 * 1024;

fn read_kennel_lockfile(project_root: &Path) -> Option<toml::Value> {
    let bytes =
        read_regular_file_bounded(&project_root.join("kennel.lock"), MAX_KENNEL_LOCKFILE_BYTES)
            .ok()??;
    std::str::from_utf8(&bytes).ok()?.parse().ok()
}

fn resolve_kennel_install_path(
    canonical_packages_root: &Path,
    install_path: &str,
) -> Option<PathBuf> {
    let relative = install_path.strip_prefix("kennel_packages/")?;
    if relative.is_empty()
        || relative.contains('/')
        || relative.contains('\\')
        || relative == "."
        || relative == ".."
    {
        return None;
    }
    let candidate = canonical_packages_root.join(relative);
    if !candidate.is_dir() {
        return None;
    }
    let canonical = fs::canonicalize(&candidate).ok()?;
    path_security::ensure_path_within_root(
        &canonical,
        canonical_packages_root,
        "Kennel package path",
    )
    .ok()?;
    Some(canonical)
}

fn nearest_kennel_project_root(start: &Path) -> Option<PathBuf> {
    let start = if start.is_file() { start.parent()? } else { start };
    let absolute = if start.is_absolute() {
        start.to_path_buf()
    } else {
        current_working_directory().join(start)
    };
    let mut current = fs::canonicalize(absolute).ok()?;
    loop {
        if current.join("kennel.toml").is_file() || current.join("kennel.lock").is_file() {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

impl Default for ModuleLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(unix)]
    use std::os::unix::fs as unix_fs;

    fn unique_name(prefix: &str) -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after epoch")
            .as_nanos();
        format!("{}_{}_{}", prefix, std::process::id(), nanos)
    }

    #[test]
    fn imports_from_one_directory_do_not_accumulate_duplicate_search_roots() {
        let root = tempfile::tempdir().unwrap();
        let canonical_root = fs::canonicalize(root.path()).unwrap();
        let mut loader = ModuleLoader::new();
        loader.add_search_path(&canonical_root);
        let search_count = loader.search_paths.len();
        let discovery_count = loader.automatic_search_starts.len();
        for index in 0..32 {
            let name = format!("bounded_roots_{index}");
            fs::write(canonical_root.join(format!("{name}.kujo")), "export answer := 42\n")
                .unwrap();
            assert!(matches!(loader.get_symbol(&name, "answer").unwrap(), Value::Int(42)));
        }
        assert_eq!(loader.search_paths.len(), search_count);
        assert_eq!(loader.automatic_search_starts.len(), discovery_count);
    }

    #[test]
    fn module_source_limit_accepts_exact_boundary_and_rejects_growth() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("sized_module.kujo");
        let mut loader = ModuleLoader::new();
        loader.add_search_path(root.path());
        let mut source = String::from("export answer := 42\n");
        source.push_str(&" ".repeat(DEFAULT_MAX_SOURCE_BYTES - source.len()));
        fs::write(&path, &source).unwrap();
        assert!(matches!(loader.get_symbol("sized_module", "answer").unwrap(), Value::Int(42)));

        source.push(' ');
        fs::write(&path, &source).unwrap();
        let error = loader.get_symbol("sized_module", "answer").unwrap_err();
        assert!(error.message.contains("Module source exceeds maximum allowed 1048576 bytes"));
        assert!(loader.loading_stack.is_empty());
        assert!(loader.loading_stack_index.is_empty());
    }

    #[test]
    fn module_source_must_be_a_regular_file() {
        let root = tempfile::tempdir().unwrap();
        let error = read_module_source(root.path()).unwrap_err();
        assert!(matches!(
            error.kind(),
            io::ErrorKind::InvalidData | io::ErrorKind::PermissionDenied
        ));
    }

    #[test]
    fn load_module_moves_hoisted_functions_and_keeps_shared_lexical_owner() {
        let mut loader = ModuleLoader::new();
        let dir = std::env::temp_dir().join(unique_name("owned_hoist"));
        fs::create_dir_all(&dir).unwrap();
        let name = unique_name("owned_module");
        fs::write(
            dir.join(format!("{name}.kujo")),
            r#"
            export initial := calc(5)
            func helper(n) { return n + 2 }
            export func calc(n) { return helper(n) }
            export func second(n) { return calc(n) }
        "#,
        )
        .unwrap();
        loader.add_search_path(&dir);
        let exports = loader.get_all_exports(&name).unwrap();
        assert!(matches!(exports.get("initial"), Some(Value::Int(7))));
        assert!(!exports.contains_key("helper"));
        let Value::Function(_, _, Some(a)) = &exports["calc"] else { panic!() };
        let Value::Function(_, _, Some(b)) = &exports["second"] else { panic!() };
        assert!(Arc::ptr_eq(a, b));
        let mut caller = Interpreter::new();
        assert!(matches!(
            caller.call_user_function(&exports["second"], &[Value::Int(8)]),
            Value::Int(10)
        ));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn load_module_collects_explicit_exports_only() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_exports"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");

        let module_name = unique_name("math_mod");
        let module_path = temp_root.join(format!("{}.kujo", module_name));
        fs::write(&module_path, "helper := 10\nexport visible := helper + 5\nhidden := 99\n")
            .expect("failed to write module source");

        loader.add_search_path(&temp_root);

        let exports =
            loader.get_all_exports(&module_name).expect("module should load and return exports");

        assert!(matches!(exports.get("visible"), Some(Value::Int(15))));
        assert!(exports.get("helper").is_none());
        assert!(exports.get("hidden").is_none());

        fs::remove_file(&module_path).expect("failed to clean up module file");
        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_uses_configured_environment_search_path() {
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_env_path"));
        fs::create_dir_all(&temp_root).expect("failed to create module root");
        let module_name = unique_name("shared_cli");
        fs::write(temp_root.join(format!("{}.kujo", module_name)), "export answer := 42\n")
            .expect("failed to write shared module");

        std::env::set_var("KUJO_MODULE_PATH", &temp_root);
        let result = ModuleLoader::new()
            .get_symbol(&module_name, "answer")
            .expect("module should resolve from KUJO_MODULE_PATH");
        std::env::remove_var("KUJO_MODULE_PATH");

        assert!(matches!(result, Value::Int(42)));
        fs::remove_dir_all(&temp_root).expect("failed to clean up module root");
    }

    #[test]
    fn automatic_kennel_roots_follow_locked_installs_only() {
        let project_root = std::env::temp_dir().join(unique_name("kujo_kennel_roots"));
        let packages_root = project_root.join("kennel_packages");
        let locked_root = packages_root.join("locked-package");
        let stale_root = packages_root.join("stale-package");
        fs::create_dir_all(&locked_root).expect("failed to create locked package");
        fs::create_dir_all(&stale_root).expect("failed to create stale package");
        fs::write(
            project_root.join("kennel.lock"),
            "version = 1\n\n[[package]]\nname = \"locked-package\"\ninstall_path = \"kennel_packages/locked-package\"\n",
        )
        .expect("failed to write lockfile");

        let roots = automatic_kennel_package_search_paths(&project_root);
        assert_eq!(roots, vec![fs::canonicalize(locked_root).expect("locked root should resolve")]);
        assert!(!roots.iter().any(|root| root.ends_with("stale-package")));

        fs::remove_dir_all(&project_root).expect("failed to clean up project root");
    }

    #[test]
    fn oversized_kennel_lockfile_does_not_supply_search_roots() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        fs::create_dir_all(root.join("kennel_packages/dependency")).unwrap();
        let path = root.join("kennel.lock");
        let mut lockfile =
            b"[[package]]\nname = \"dependency\"\ninstall_path = \"kennel_packages/dependency\"\n#"
                .to_vec();
        lockfile.resize(MAX_KENNEL_LOCKFILE_BYTES, b' ');
        fs::write(&path, &lockfile).unwrap();
        let installed = locked_kennel_package_path(root, "dependency").unwrap();
        assert_eq!(automatic_kennel_package_search_paths(root), vec![installed]);

        lockfile.push(b' ');
        fs::write(&path, lockfile).unwrap();
        assert!(locked_kennel_package_path(root, "dependency").is_none());
        assert!(automatic_kennel_package_search_paths(root).is_empty());
    }

    #[test]
    fn automatic_kennel_roots_reject_package_path_escape() {
        let project_root = std::env::temp_dir().join(unique_name("kujo_kennel_escape"));
        let packages_root = project_root.join("kennel_packages");
        fs::create_dir_all(&packages_root).expect("failed to create packages root");
        fs::write(
            project_root.join("kennel.lock"),
            "version = 1\n\n[[package]]\nname = \"escape\"\ninstall_path = \"kennel_packages/../outside\"\n",
        )
        .expect("failed to write lockfile");

        assert!(automatic_kennel_package_search_paths(&project_root).is_empty());
        fs::remove_dir_all(&project_root).expect("failed to clean up project root");
    }

    #[test]
    fn get_symbol_reports_missing_symbol_deterministically() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_missing_symbol"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");

        let module_name = unique_name("missing_symbol_mod");
        let module_path = temp_root.join(format!("{}.kujo", module_name));
        fs::write(&module_path, "export present := 1\n").expect("failed to write module source");

        loader.add_search_path(&temp_root);

        let err =
            loader.get_symbol(&module_name, "absent").expect_err("expected missing symbol error");

        assert!(err
            .message
            .contains(&format!("Symbol 'absent' not found in module '{}'", module_name)));

        fs::remove_file(&module_path).expect("failed to clean up module file");
        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_detects_circular_imports() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_circular"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");

        let module_a = unique_name("module_a");
        let module_b = unique_name("module_b");
        let module_a_path = temp_root.join(format!("{}.kujo", module_a));
        let module_b_path = temp_root.join(format!("{}.kujo", module_b));

        fs::write(&module_a_path, format!("import {}\nexport a := 1\n", module_b))
            .expect("failed to write module A");
        fs::write(&module_b_path, format!("import {}\nexport b := 2\n", module_a))
            .expect("failed to write module B");

        loader.add_search_path(&temp_root);

        let err = loader.get_all_exports(&module_a).expect_err("expected circular import failure");

        assert!(
            err.message.contains(&format!(
                "Circular import detected: {} -> {} -> {}",
                module_a, module_b, module_a
            )),
            "expected circular import chain, got: {}",
            err.message
        );
        assert!(loader.loading_stack.is_empty(), "loading stack should be cleared after errors");
        assert!(
            loader.loading_stack_index.is_empty(),
            "loading stack index should be cleared after errors"
        );

        fs::remove_file(&module_a_path).expect("failed to clean up module A");
        fs::remove_file(&module_b_path).expect("failed to clean up module B");
        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_deep_chain_completes_and_clears_loading_index() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_deep_chain"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");

        let module_count = 12usize;
        let mut names = Vec::with_capacity(module_count);
        for index in 0..module_count {
            names.push(unique_name(&format!("chain_{index}")));
        }

        for index in 0..module_count {
            let module_path = temp_root.join(format!("{}.kujo", names[index]));
            let body = if index == 0 {
                "export depth := 0\n".to_string()
            } else {
                format!("from {} import depth\nexport depth := depth + 1\n", names[index - 1])
            };
            fs::write(&module_path, body).expect("failed to write chain module");
        }

        loader.add_search_path(&temp_root);

        let value = loader
            .get_symbol(names.last().expect("deep chain should have a final module"), "depth")
            .expect("expected deep chain module to load");

        assert!(
            matches!(value, Value::Int(v) if v == (module_count as i64 - 1)),
            "expected deep chain export depth {}, got {:?}",
            module_count - 1,
            value
        );
        assert!(
            loader.loading_stack.is_empty(),
            "loading stack should be empty after successful deep-chain load"
        );
        assert!(
            loader.loading_stack_index.is_empty(),
            "loading stack index should be empty after successful deep-chain load"
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn deep_import_failure_clears_initializers_and_allows_retry() {
        let temp = tempfile::tempdir().unwrap();
        let mut loader = ModuleLoader::new();
        loader.add_search_path(temp.path());
        for index in 0..=MAX_MODULE_INITIALIZATION_DEPTH {
            let source = if index == MAX_MODULE_INITIALIZATION_DEPTH {
                "export answer := 42\n".to_string()
            } else {
                format!("from depth_module_{} import answer\nexport answer := answer\n", index + 1)
            };
            fs::write(temp.path().join(format!("depth_module_{index}.kujo")), source).unwrap();
        }
        let initializations = module_loader_initialization_count();
        let error = loader.load_module("depth_module_0").unwrap_err();
        assert!(error.message.contains("Module initialization depth exceeds"), "{error:?}");
        assert!(loader.loading_stack.is_empty());
        assert!(loader.loading_stack_index.is_empty());
        assert!(matches!(loader.get_symbol("depth_module_1", "answer").unwrap(), Value::Int(42)));
        assert_eq!(module_loader_initialization_count(), initializations);
    }

    #[test]
    fn named_kennel_lookup_matches_search_when_earlier_duplicate_is_uninstalled() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let installed = root.join("kennel_packages/installed");
        fs::create_dir_all(&installed).unwrap();
        fs::write(
            root.join("kennel.lock"),
            concat!(
            "[[package]]\nname = \"dependency\"\ninstall_path = \"kennel_packages/missing\"\n",
            "[[package]]\nname = \"dependency\"\ninstall_path = \"kennel_packages/installed\"\n",
        ),
        )
        .unwrap();
        let expected = installed.canonicalize().unwrap();
        assert_eq!(automatic_kennel_package_search_paths(root), vec![expected.clone()]);
        assert_eq!(locked_kennel_package_path(root, "dependency"), Some(expected));
    }

    #[cfg(unix)]
    #[test]
    fn module_path_errors_do_not_silently_fall_back_to_a_lower_search_root() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let filename = "unresolvable_module.kujo";
        std::os::unix::fs::symlink(filename, first.path().join(filename)).unwrap();
        fs::write(second.path().join(filename), "export answer := 42\n").unwrap();
        let mut loader = ModuleLoader::new();
        loader.add_search_path(first.path());
        loader.add_search_path(second.path());
        let error = loader.load_module("unresolvable_module").unwrap_err();
        assert!(error.message.contains("Failed to resolve module"), "{error:?}");
    }

    #[test]
    fn load_module_rejects_parent_traversal_module_name() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_traversal_reject"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");
        loader.add_search_path(&temp_root);

        let err = loader
            .get_all_exports("../outside")
            .expect_err("expected traversal module name to fail");

        assert!(
            err.message.contains("Unsafe module import '../outside'"),
            "expected unsafe traversal error, got: {}",
            err.message
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_prefers_importer_package_root_for_relative_imports() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_relative_root"));
        let package_a = temp_root.join("package_a");
        let package_b = temp_root.join("package_b");
        fs::create_dir_all(&package_a).expect("failed to create package A");
        fs::create_dir_all(&package_b).expect("failed to create package B");

        let module_shared = unique_name("shared");
        let module_entry_a = unique_name("entry_a");
        let module_entry_b = unique_name("entry_b");

        fs::write(package_a.join(format!("{}.kujo", module_shared)), "export shared_value := 11\n")
            .expect("failed to write package A shared module");
        fs::write(package_b.join(format!("{}.kujo", module_shared)), "export shared_value := 22\n")
            .expect("failed to write package B shared module");

        fs::write(
            package_a.join(format!("{}.kujo", module_entry_a)),
            format!(
                "from {} import shared_value\nexport package_value := shared_value\n",
                module_shared
            ),
        )
        .expect("failed to write package A entry module");
        fs::write(
            package_b.join(format!("{}.kujo", module_entry_b)),
            format!(
                "from {} import shared_value\nexport package_value := shared_value\n",
                module_shared
            ),
        )
        .expect("failed to write package B entry module");

        loader.add_search_path(&package_a);
        loader.add_search_path(&package_b);

        let package_a_value = loader
            .get_symbol(&module_entry_a, "package_value")
            .expect("expected package A import to succeed");
        assert!(
            matches!(package_a_value, Value::Int(11)),
            "expected package A shared value 11, got: {:?}",
            package_a_value
        );

        let package_b_value = loader
            .get_symbol(&module_entry_b, "package_value")
            .expect("expected package B import to succeed");
        assert!(
            matches!(package_b_value, Value::Int(22)),
            "expected package B shared value 22, got: {:?}",
            package_b_value
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_reloads_when_module_source_changes() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_cache_invalidation"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");

        let module_name = unique_name("cache_target");
        let module_path = temp_root.join(format!("{}.kujo", module_name));
        fs::write(&module_path, "export current := 1\n")
            .expect("failed to write initial module source");

        loader.add_search_path(&temp_root);

        let initial_value =
            loader.get_symbol(&module_name, "current").expect("expected initial module export");
        assert!(
            matches!(initial_value, Value::Int(1)),
            "expected initial export value 1, got: {:?}",
            initial_value
        );

        fs::write(&module_path, "export current := 222\n").expect("failed to update module source");

        let updated_value = loader
            .get_symbol(&module_name, "current")
            .expect("expected module export after source update");
        assert!(
            matches!(updated_value, Value::Int(222)),
            "expected updated export value 222 after cache invalidation, got: {:?}",
            updated_value
        );

        fs::remove_file(&module_path).expect("failed to clean up module file");
        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_resolves_dotted_from_import_name_to_nested_module_path() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_dotted_nested"));
        let nested_dir = temp_root.join("src").join("core");
        fs::create_dir_all(&nested_dir).expect("failed to create nested module dir");

        let module_path = nested_dir.join("math.kujo");
        fs::write(&module_path, "export answer := 42\n").expect("failed to write nested module");

        loader.add_search_path(&temp_root);

        let answer = loader
            .get_symbol("src.core.math", "answer")
            .expect("expected dotted module name to resolve to nested module");
        assert!(matches!(answer, Value::Int(42)), "expected dotted import export value 42");

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_dotted_name_resolution_prefers_legacy_flat_filename_before_nested_path() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_dotted_precedence"));
        let nested_dir = temp_root.join("src").join("core");
        fs::create_dir_all(&nested_dir).expect("failed to create nested module dir");

        let dotted_module_name = "src.core.math";
        let flat_module_path = temp_root.join(format!("{}.kujo", dotted_module_name));
        let nested_module_path = nested_dir.join("math.kujo");
        fs::write(&flat_module_path, "export source := \"flat\"\n")
            .expect("failed to write flat dotted module file");
        fs::write(&nested_module_path, "export source := \"nested\"\n")
            .expect("failed to write nested dotted module file");

        loader.add_search_path(&temp_root);

        let source = loader
            .get_symbol(dotted_module_name, "source")
            .expect("expected dotted module resolution to return a source marker");
        assert!(
            matches!(source, Value::Str(ref value) if value.as_ref() == "flat"),
            "expected flat dotted module path to win precedence, got: {:?}",
            source
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_reuses_cached_nested_dotted_module_without_duplicate_cache_entries() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_dotted_cache_reuse"));
        let nested_dir = temp_root.join("src").join("core");
        fs::create_dir_all(&nested_dir).expect("failed to create nested module dir");

        let module_path = nested_dir.join("math.kujo");
        fs::write(&module_path, "export answer := 42\n").expect("failed to write nested module");

        loader.add_search_path(&temp_root);

        let first = loader
            .get_symbol("src.core.math", "answer")
            .expect("expected first dotted lookup to succeed");
        assert!(matches!(first, Value::Int(42)), "expected first lookup to return 42");
        assert_eq!(
            loader.loaded_modules.len(),
            1,
            "expected one cached module entry after first dotted lookup"
        );

        let second = loader
            .get_symbol("src.core.math", "answer")
            .expect("expected second dotted lookup to succeed");
        assert!(matches!(second, Value::Int(42)), "expected second lookup to return 42");
        assert_eq!(
            loader.loaded_modules.len(),
            1,
            "expected repeated dotted lookups to reuse cache without duplicate module entries"
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[test]
    fn load_module_rejects_dotted_module_names_with_empty_segments() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_dotted_invalid"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");
        loader.add_search_path(&temp_root);

        let err = loader
            .get_all_exports("src..core")
            .expect_err("expected invalid dotted module name to fail");
        assert!(
            err.message.contains("dotted module path contains an empty segment"),
            "expected invalid dotted module segment error, got: {}",
            err.message
        );

        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
    }

    #[cfg(unix)]
    #[test]
    fn load_module_rejects_symlink_escape_outside_search_root() {
        let mut loader = ModuleLoader::new();
        let temp_root = std::env::temp_dir().join(unique_name("kujo_module_symlink_root"));
        let outside_root = std::env::temp_dir().join(unique_name("kujo_module_symlink_outside"));
        fs::create_dir_all(&temp_root).expect("failed to create temp module dir");
        fs::create_dir_all(&outside_root).expect("failed to create outside module dir");

        let module_name = unique_name("escaped_module");
        let outside_module_path = outside_root.join(format!("{}.kujo", module_name));
        fs::write(&outside_module_path, "export escaped := 99\n")
            .expect("failed to write outside module source");

        let symlink_module_path = temp_root.join(format!("{}.kujo", module_name));
        unix_fs::symlink(&outside_module_path, &symlink_module_path)
            .expect("failed to create symlink module path");

        loader.add_search_path(&temp_root);

        let err = loader
            .get_all_exports(&module_name)
            .expect_err("expected symlink escape import to fail");

        assert!(
            err.message.contains("escapes module search root"),
            "expected symlink-escape rejection error, got: {}",
            err.message
        );

        fs::remove_file(&symlink_module_path).expect("failed to remove symlink module path");
        fs::remove_file(&outside_module_path).expect("failed to remove outside module file");
        fs::remove_dir_all(&temp_root).expect("failed to clean up temp module dir");
        fs::remove_dir_all(&outside_root).expect("failed to clean up outside module dir");
    }
}
