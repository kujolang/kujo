# Tree-sitter Kujo Grammar

Kujo ships a Tree-sitter grammar for editor syntax trees and highlighting. Kujo's
runtime parser remains the authority for valid source. The editor grammar
covers common declarations, expressions, and control flow. Some language
features, including destructuring bindings and interpolation structure, are
outside its current coverage.

## Included Assets

- Grammar definition: `tree-sitter-kujo/grammar.js`
- Language discovery: `tree-sitter-kujo/tree-sitter.json` (scope `source.kujo`)
- Corpus fixtures: `tree-sitter-kujo/test/corpus/core.txt` and `regressions.txt`
- Queries: `tree-sitter-kujo/queries/highlights.scm` and `injections.scm`
- Highlight assertions: `tree-sitter-kujo/test/highlight/editor.kujo`

## CI Contract Coverage

From the repository root, run the generation, corpus, and highlighting checks
with Tree-sitter CLI 0.25.4 and a Node version supported by the grammar package.

```bash
cd tree-sitter-kujo
npm install --no-save --package-lock=false --no-audit --no-fund tree-sitter-cli@0.25.4
npm run check
```

The check generates ABI 14 so editors with older Tree-sitter runtimes can load
the parser. It compiles that parser, compares syntax trees against the corpus,
and checks capture names on real source. The LSP contract workflow runs the
same commands. `cargo test --test tree_sitter_kujo_assets` checks the presence
of the source assets and baseline rule names.

## Editor Integration

Generate the parser before installing it through your editor's Tree-sitter
toolchain, then load `queries/highlights.scm` for `.kujo` files.
[Editor adapter baselines](EDITOR_ADAPTER_BASELINES.md)
