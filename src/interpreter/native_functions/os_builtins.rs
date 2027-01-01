//! Names and arities of builtins whose modules need an operating system. They
//! stay registered on targets without one, where a call returns an error.

pub(crate) const PLATFORM: &[(&str, usize)] = &[
    ("file_lock", 2),
    ("file_unlock", 1),
    ("symlink_atomic", 2),
    ("exec_process", 2),
    ("path_owned", 1),
];

pub(crate) const FIND: &[(&str, usize)] = &[
    ("find_open", 2),
    ("find_next", 1),
    ("find_close", 1),
    ("find_visit", 3),
    ("find_collect", 3),
];

pub(crate) const SEARCH: &[(&str, usize)] = &[
    ("search_compile", 2),
    ("search_scan", 4),
    ("search_scan_file", 4),
    ("search_scan_files", 5),
    ("search_scan_stdin", 3),
    ("search_walk", 3),
];

pub(crate) const HOST: &[(&str, usize)] = &[
    ("stream_input", 1),
    ("stream_output", 2),
    ("stream_standard", 1),
    ("stream_read", 3),
    ("stream_write", 2),
    ("stream_seek", 2),
    ("stream_flush", 1),
    ("stream_close", 1),
    ("path_normalize", 1),
    ("path_relative", 2),
    ("glob_match", 2),
    ("tree_list", 1),
    ("tree_copy", 2),
    ("watch_start", 1),
    ("watch_poll", 1),
    ("watch_cancel", 1),
    ("child_start", 1),
    ("child_write", 2),
    ("child_eof", 1),
    ("child_read", 2),
    ("child_wait", 2),
    ("child_cancel", 1),
    ("terminal_is_tty", 1),
    ("terminal_size", 0),
    ("terminal_key", 1),
    // entries
];
