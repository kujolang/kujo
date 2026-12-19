# Kujo Language Tools

Write [Kujo](https://kujolang.ai/) in VS Code. Open a `.kujo` file for syntax highlighting and the Kujo K in Explorer and tabs. Install the Kujo runtime to get diagnostics, completion, hover information and navigation through the language server.

![Kujo source in VS Code with a dark theme](https://raw.githubusercontent.com/kujolang/kujo/main/tools/vscode-kujo-extension/media/kujo-dark.png)

## Try it

Save this example as `hello.kujo` and check that the language mode is **Kujo**.

```kujo
func greet(name) {
    print("Hello, " + name)
}

greet("Kujo")
```

File icon themes can override language icons. If the K is missing, run **Preferences: File Icon Theme** and choose a theme that supports language defaults.

![Kujo source in VS Code with a light theme](https://raw.githubusercontent.com/kujolang/kujo/main/tools/vscode-kujo-extension/media/kujo-light.png)

## Language server

[Install Kujo](https://docs.kujolang.ai/install/) separately. Check that `kujo lsp --help` works in a terminal, then reopen VS Code. Hover over `greet` to see its signature.

The extension starts `kujo lsp` by default. If VS Code cannot find Kujo, set the executable path in your user settings and reload the window.

```json
{
  "kujo.lsp.command": ["/absolute/path/to/kujo", "lsp"]
}
```

For highlighting and icons alone, set `kujo.lsp.enabled` to `false`. For troubleshooting, set `kujo.lsp.trace.server` to `messages` or `verbose`, then restore it to `off`. Review traces for private source code before sharing.

[Editor guide](https://docs.kujolang.ai/learn/editor-support/) · [Report an issue](https://github.com/kujolang/kujo/issues) · [Source and development](https://github.com/kujolang/kujo/tree/main/tools/vscode-kujo-extension)
