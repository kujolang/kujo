# Git configuration probe

Set `GIT_CONFIG_GLOBAL` to the absolute path of `ordinary.gitconfig` and
`XDG_CONFIG_HOME` to an empty temporary directory before running the
commands recorded in `gitconfig-prefilter-warm.json`. The probe ran on
Linux x64 with two available CPUs. The Git-source directory was Kujo's
`src` subtree inside a Git working tree. The non-Git directory used the
same source files without Git metadata. All tools used the same environment
and output destination. The runner checked output before measuring time
or counting allocations.
