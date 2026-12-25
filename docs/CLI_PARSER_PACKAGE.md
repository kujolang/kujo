# First-party CLI parser package

The first-party `modules/cli.kujo` module is the HLP-004 parser package. A
checkout uses it automatically from its project `modules/` directory. An
installed Kujo executable can expose the same package to another repository by
setting `KUJO_MODULE_PATH` to a directory containing `cli.kujo`, then importing
it with `from cli import parse`.

parse(argv, spec) is pure and returns an envelope:

    success: {"ok": true, "value": {"command", "positionals", "options", "occurrences"}}
    failure: {"ok": false, "error": {"index", "token", "code", "message"}}

Each spec entry supplies name and kind ("bool" or "value"). Optional fields
are short, required, default, and allow_empty. Long flags, short aliases,
--name=value, separated values, repeated occurrences, and the -- terminator
are supported. Values remain strings so the caller owns typed conversion and
domain validation. A separated empty string follows the same allow_empty
rule as an empty inline value. A terminator or declared flag (including
a long flag with an inline value) cannot fill a preceding option. Use
`--output=--` or `--output=--mode=safe` to pass those strings literally.

The package does not read process arguments, environment variables, or files;
the parser never renders help or exits the process. Callers can pass args() when they
want process arguments:

    from cli import parse

    spec := [{"name": "json", "kind": "bool", "short": "-j"}]
    parsed := parse(args(), spec)
    if parsed["ok"] {
        print(parsed["value"]["options"]["json"])
    }

The compatibility fixture tests/cli_module.kujo runs on both the VM default
and the explicit interpreter path.

## Command descriptions

See [orders report](../examples/orders-report/report.kujo) and
[utility summary](../scripts/utility_summary.kujo) for runnable clients.
The pure helpers also support a command-first interface in
[the parser fixture](../tests/cli_module.kujo).

1. Describe a program with name, usage, options, optional examples and an
   optional commands dictionary mapping each subcommand to a summary.
   Options share the parser spelling and add help, type (string or int),
   min, choices and env. Use kind bool for booleans. Reserve -h, --help
   and --completion. Use trusted descriptions and shell-safe tool names.
2. Call `command_tokens(argv, description)`. It validates subcommands when
   supplied and keeps the parser envelope. Without subcommands the command
   field holds the first positional. Use `command_help(description)` or
   `bash_completion(description)` for explicit requests before any I/O.
   The completion line registers static Bash words for the installed name.
3. Pass the tokens, description, config dictionary and allowed environment
   dictionary to `command_values`. Last explicit occurrence wins, including
   false. Then the declared environment key wins over configuration and
   finally the default. Required checks apply after resolution. Only the
   winning value is converted. Integer strings accept a minus and up to
   18 decimal digits. Empty strings require allow_empty. Occurrences retain
   their original values. No implicit environment or config reads occur.

The report reads --config only when supplied (JSON object with minimum
and/or json), and ORDERS_MINIMUM only with --use-env. An unset or empty
environment value leaves the config in force. In restricted mode add
--allow-fs-read for CSV/config and --allow-env-read only for that opt-in.
Usage and invalid order errors exit 2 on stderr. Host failures retain
runtime diagnostics. Neither consumer prompts or emits terminal escapes.
