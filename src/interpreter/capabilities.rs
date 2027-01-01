#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeCapability {
    FilesystemRead,
    FilesystemWrite,
    FilesystemDelete,
    ProcessExec,
    ShellExec,
    EnvRead,
    EnvWrite,
    NetworkClient,
    NetworkAi,
    NetworkServer,
    Database,
    Clock,
    Random,
}

impl NativeCapability {
    pub fn as_str(self) -> &'static str {
        match self {
            NativeCapability::FilesystemRead => "filesystem-read",
            NativeCapability::FilesystemWrite => "filesystem-write",
            NativeCapability::FilesystemDelete => "filesystem-delete",
            NativeCapability::ProcessExec => "process-exec",
            NativeCapability::ShellExec => "shell-exec",
            NativeCapability::EnvRead => "env-read",
            NativeCapability::EnvWrite => "env-write",
            NativeCapability::NetworkClient => "network-client",
            NativeCapability::NetworkAi => "network-ai",
            NativeCapability::NetworkServer => "network-server",
            NativeCapability::Database => "database",
            NativeCapability::Clock => "clock",
            NativeCapability::Random => "random",
        }
    }

    pub fn allow_flag(self) -> &'static str {
        match self {
            NativeCapability::FilesystemRead => "--allow-fs-read",
            NativeCapability::FilesystemWrite => "--allow-fs-write",
            NativeCapability::FilesystemDelete => "--allow-fs-delete",
            NativeCapability::ProcessExec => "--allow-process-exec",
            NativeCapability::ShellExec => "--allow-shell-exec",
            NativeCapability::EnvRead => "--allow-env-read",
            NativeCapability::EnvWrite => "--allow-env-write",
            NativeCapability::NetworkClient => "--allow-net-client",
            NativeCapability::NetworkAi => "--allow-ai",
            NativeCapability::NetworkServer => "--allow-net-server",
            NativeCapability::Database => "--allow-database",
            NativeCapability::Clock => "--allow-clock",
            NativeCapability::Random => "--allow-random",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeCapabilityPolicy {
    pub filesystem_read: bool,
    pub filesystem_write: bool,
    pub filesystem_delete: bool,
    pub process_exec: bool,
    pub shell_exec: bool,
    pub env_read: bool,
    pub env_write: bool,
    pub network_client: bool,
    pub network_ai: bool,
    pub network_server: bool,
    pub database: bool,
    pub clock: bool,
    pub random: bool,
}

impl RuntimeCapabilityPolicy {
    /// Authority for a continuation is bounded by both its creator and resumer.
    pub fn intersection(&self, other: &Self) -> Self {
        Self {
            filesystem_read: self.filesystem_read && other.filesystem_read,
            filesystem_write: self.filesystem_write && other.filesystem_write,
            filesystem_delete: self.filesystem_delete && other.filesystem_delete,
            process_exec: self.process_exec && other.process_exec,
            shell_exec: self.shell_exec && other.shell_exec,
            env_read: self.env_read && other.env_read,
            env_write: self.env_write && other.env_write,
            network_client: self.network_client && other.network_client,
            network_ai: self.network_ai && other.network_ai,
            network_server: self.network_server && other.network_server,
            database: self.database && other.database,
            clock: self.clock && other.clock,
            random: self.random && other.random,
        }
    }

    pub fn trusted() -> Self {
        Self {
            filesystem_read: true,
            filesystem_write: true,
            filesystem_delete: true,
            process_exec: true,
            shell_exec: true,
            env_read: true,
            env_write: true,
            network_client: true,
            network_ai: true,
            network_server: true,
            database: true,
            clock: true,
            random: true,
        }
    }

    pub fn restricted() -> Self {
        Self::default()
    }

    pub fn allows(&self, capability: NativeCapability) -> bool {
        match capability {
            NativeCapability::FilesystemRead => self.filesystem_read,
            NativeCapability::FilesystemWrite => self.filesystem_write,
            NativeCapability::FilesystemDelete => self.filesystem_delete,
            NativeCapability::ProcessExec => self.process_exec,
            NativeCapability::ShellExec => self.shell_exec,
            NativeCapability::EnvRead => self.env_read,
            NativeCapability::EnvWrite => self.env_write,
            NativeCapability::NetworkClient => self.network_client,
            NativeCapability::NetworkAi => self.network_ai,
            NativeCapability::NetworkServer => self.network_server,
            NativeCapability::Database => self.database,
            NativeCapability::Clock => self.clock,
            NativeCapability::Random => self.random,
        }
    }
}

pub fn capability_for_native_function(name: &str) -> Option<NativeCapability> {
    match name {
        // Filesystem read
        "regular_file_digest"
        | "search_scan_file"
        | "search_scan_files"
        | "search_walk"
        | "find_open"
        | "find_next"
        | "find_visit"
        | "find_collect"
        | "xml_file_select"
        | "text_file_read"
        | "json_file_read"
        | "jsonl_read_chunk"
        | "read_records"
        | "read_file"
        | "read_file_sync"
        | "read_file_async"
        | "list_dir_beneath"
        | "read_file_beneath"
        | "sha256_file_beneath"
        | "copy_file_beneath"
        | "read_binary_file_beneath"
        | "digest_file_beneath"
        | "read_binary_prefix_beneath"
        | "read_binary_file"
        | "read_json"
        | "read_jsonl"
        | "read_lines"
        | "jsonl_query"
        | "list_dir_page"
        | "list_dir"
        | "list_dir_sync"
        | "list_dir_async"
        | "file_exists"
        | "file_size"
        | "path_exists"
        | "path_is_dir"
        | "path_is_file"
        | "path_extension"
        | "path_absolute"
        | "path_is_symlink"
        | "dirname"
        | "basename"
        | "join_path"
        | "path_join"
        | "os_getcwd"
        | "io_read_bytes"
        | "io_read_at"
        | "io_seek_read"
        | "path_owned"
        | "io_entry"
        | "io_file_metadata"
        | "load_image"
        | "md5_file"
        | "sha256_file"
        | "sha256_file_range"
        | "decode_file_range_info"
        | "decode_text_file_range_info"
        | "sha256_canonical_text_file_range"
        | "read_file_lossy"
        | "async_read_file"
        | "async_read_files"
        | "kv_get" => Some(NativeCapability::FilesystemRead),

        // Filesystem write
        "file_lock"
        | "file_unlock"
        | "symlink_atomic"
        | "json_file_write"
        | "jsonl_write"
        | "jsonl_wrap_array"
        | "jsonl_sort"
        | "create_temp_dir"
        | "publish_directory_noreplace"
        | "write_json"
        | "write_jsonl"
        | "write_file"
        | "write_file_atomic"
        | "sync_directory_beneath"
        | "write_file_atomic_beneath"
        | "write_file_sync"
        | "write_file_async"
        | "append_file"
        | "write_binary_file"
        | "create_dir"
        | "rename_file"
        | "publish_file_noreplace"
        | "copy_file"
        | "os_chdir"
        | "zip_create"
        | "zip_add_file"
        | "zip_add_dir"
        | "zip_close"
        | "unzip"
        | "gif_to_webp"
        | "io_write_bytes"
        | "io_append_bytes"
        | "io_write_at"
        | "io_set_permissions"
        | "io_write_private_file"
        | "io_private_spool_open"
        | "io_private_spool_write"
        | "io_private_spool_write_file_range"
        | "io_private_spool_finish"
        | "io_private_spool_abort"
        | "io_truncate"
        | "io_copy_range"
        | "async_write_file"
        | "async_write_files"
        | "ssg_render_and_write_pages"
        | "ssg_read_render_and_write_pages"
        | "kv_set"
        | "pdf_render_html_to_file" => Some(NativeCapability::FilesystemWrite),

        // Filesystem delete
        "delete_file" | "os_rmdir" => Some(NativeCapability::FilesystemDelete),

        "stream_input" => Some(NativeCapability::FilesystemRead),
        "stream_output" => Some(NativeCapability::FilesystemWrite),
        "tree_list" => Some(NativeCapability::FilesystemRead),
        "tree_copy" => Some(NativeCapability::FilesystemRead),
        "watch_start" => Some(NativeCapability::FilesystemRead),
        "watch_poll" => Some(NativeCapability::FilesystemRead),
        "watch_cancel" => Some(NativeCapability::FilesystemRead),
        "child_start" => Some(NativeCapability::ProcessExec),
        "child_write" => Some(NativeCapability::ProcessExec),
        "child_eof" => Some(NativeCapability::ProcessExec),
        "child_read" => Some(NativeCapability::ProcessExec),
        "child_wait" => Some(NativeCapability::ProcessExec),
        "child_cancel" => Some(NativeCapability::ProcessExec),
        "terminal_is_tty" => Some(NativeCapability::EnvRead),
        "terminal_size" => Some(NativeCapability::EnvRead),
        "terminal_key" => Some(NativeCapability::EnvRead),
        // Process execution
        "exec_process" | "spawn_process" | "pipe_commands" | "pipe_bytes" => {
            Some(NativeCapability::ProcessExec)
        }

        // Shell execution
        "execute" | "execute_status" => Some(NativeCapability::ShellExec),

        // Environment read/write
        "os_environ" | "env" | "env_or" | "env_int" | "env_float" | "env_bool" | "env_required"
        | "env_list" => Some(NativeCapability::EnvRead),
        "env_set" => Some(NativeCapability::EnvWrite),

        // Network client/server
        "parallel_http"
        | "http_get"
        | "http_post"
        | "http_get_file_response"
        | "http_destination_check"
        | "http_request"
        | "http_stream_collect"
        | "http_put"
        | "http_delete"
        | "http_get_binary"
        | "http_get_stream"
        | "http_download_file"
        | "http_upload_file"
        | "oauth2_get_token"
        | "tcp_connect"
        | "tcp_connect_bound"
        | "tcp_send"
        | "tcp_send_file_range"
        | "tcp_receive"
        | "udp_send_to"
        | "udp_receive_from"
        | "async_http_get"
        | "async_http_post"
        | "dns_lookup_a"
        | "dns_lookup_aaaa"
        | "dns_lookup_mx"
        | "dns_lookup_txt"
        | "dns_lookup_ptr"
        | "dns_lookup_tlsa"
        | "tls_connect"
        | "tls_upgrade_client"
        | "tls_send"
        | "tls_send_file_range"
        | "tls_receive" => Some(NativeCapability::NetworkClient),
        "ai_chat" | "ai_stream_chat" | "ai_embedding" | "ai_tool_loop" => {
            Some(NativeCapability::NetworkAi)
        }
        "tcp_bind_probe" | "tcp_listen" | "tcp_accept" | "udp_bind" | "http_listen"
        | "tls_acceptor" | "tls_upgrade_server" => Some(NativeCapability::NetworkServer),

        // Database
        "db_connect"
        | "db_connect_postgres_tls"
        | "db_connect_readonly"
        | "db_execute"
        | "db_query"
        | "db_close"
        | "db_pool"
        | "db_pool_postgres_tls"
        | "db_pool_acquire"
        | "db_pool_release"
        | "db_pool_stats"
        | "db_pool_close"
        | "db_begin"
        | "db_begin_immediate"
        | "db_commit"
        | "db_rollback"
        | "db_last_insert_id" => Some(NativeCapability::Database),

        // Clock/time
        "rate_limit_wait" | "process_usage" | "now" | "now_utc" | "now_unix"
        | "current_timestamp" | "performance_now" | "time_us" | "time_ns" | "format_duration"
        | "elapsed" | "format_date" | "format_date_tz" | "parse_date" | "parse_datetime"
        | "sleep" | "async_sleep" | "async_timeout" => Some(NativeCapability::Clock),

        // Randomness
        "random"
        | "random_int"
        | "random_choice"
        | "uuid_v4"
        | "random_id"
        | "secure_random_token"
        | "set_random_seed"
        | "clear_random_seed" => Some(NativeCapability::Random),

        _ => None,
    }
}

/// Capabilities required in addition to the native function's primary
/// capability. Compound I/O surfaces must never gain filesystem authority
/// merely because network access (or the reverse) was granted.
pub fn additional_capabilities_for_native_function(name: &str) -> &'static [NativeCapability] {
    match name {
        "terminal_key" => &[NativeCapability::Clock],
        "tree_copy" | "copy_file_beneath" => &[NativeCapability::FilesystemWrite],
        "publish_directory_noreplace" | "publish_file_noreplace" | "symlink_atomic" => {
            &[NativeCapability::FilesystemDelete]
        }
        "copy_file"
        | "io_copy_range"
        | "zip_add_file"
        | "zip_add_dir"
        | "unzip"
        | "ssg_read_render_and_write_pages"
        | "jsonl_sort"
        | "jsonl_wrap_array"
        | "io_private_spool_write_file_range" => &[NativeCapability::FilesystemRead],
        "http_get_file_response" | "http_download_file" => &[NativeCapability::FilesystemWrite],
        "gif_to_webp" => &[NativeCapability::FilesystemRead, NativeCapability::ProcessExec],
        "http_upload_file" => &[NativeCapability::FilesystemRead],
        "tcp_send_file_range" | "tls_send_file_range" => &[NativeCapability::FilesystemRead],
        "aes_encrypt_file_stream" | "aes_decrypt_file_stream" => {
            &[NativeCapability::FilesystemRead, NativeCapability::FilesystemWrite]
        }
        "tls_acceptor" => &[NativeCapability::FilesystemRead],
        _ => &[],
    }
}
