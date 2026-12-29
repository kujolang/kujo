### Reading versioned configuration

Separate the defaults you write to a new file from the fallback behavior
when a key is absent in an existing file. Test both paths. If an option is
opt-in for older clients, a missing key means disabled even when new files
enable it. In Kujo use `config_flag(settings, "verbose")` for that case.
When an optional map is absent and the base setting should apply, read an
empty map, e.g. `get(settings, "limits", {})`. Preserve explicit false and
zero. Check both the old and the new input shapes after a migration.
