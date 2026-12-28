# XQuery for Zed

Edit and run XQuery 4.0 in [Zed](https://zed.dev), with your own [BaseX](https://basex.org).

This extension adds the XQuery language to Zed:

- highlighting, brackets, indentation, an outline and text objects, from [tree-sitter-xquery](https://github.com/hutchkintoot/tree-sitter-xquery);
- a language server and run tasks, from [basex-tools](https://github.com/hutchkintoot/basex-tools).

basex-tools checks queries with the BaseX you have installed, with your options, repository modules and databases. BaseX is not bundled.

The [manual](docs/manual.md) walks through every feature with screenshots, using the sample project in [`examples/`](examples).

## Requirements

- **BaseX**, found through `$BASEX_HOME` or the `basex` command on the `PATH`.
- **Java 21 or newer.**
- **For the run tasks**, the `basex-tools` launcher on the `PATH`: run `make install` in a clone of [basex-tools](https://github.com/hutchkintoot/basex-tools) (this needs Maven). The language server doesn't need the launcher. Without it, the extension downloads basex-tools from its latest release the first time Zed opens an XQuery file, or runs the jar given in the `jar` setting. When the launcher is on the `PATH`, the language server starts through it too, so the run tasks and the editor use the same basex-tools.

## Install

In Zed, open the Extensions page (**zed: extensions** in the command palette), search for **XQuery (BaseX)** and install it. To work on the extension itself, see [Development](#development).

`.xq`, `.xqm`, `.xql`, `.xqy`, `.xquery` and `.xqws` files open as **XQuery**.

### Other XQuery extensions

Zed's registry also has an extension named [XQuery](https://github.com/lorcroce/zed-xquery), which provides highlighting with [grantmacken's grammar](https://github.com/grantmacken/tree-sitter-xquery). This extension adds a grammar for XQuery 4.0, a language server, and run tasks, all based on BaseX. Both extensions define a language named **XQuery**, so install only one of them.

## Settings

All optional, in Zed's `settings.json`:

```json
"lsp": {
  "basex-ls": {
    "settings": {
      "jar": "~/.local/share/basex-tools/basex-tools.jar",
      "java": "/usr/lib/jvm/java-21-openjdk/bin/java",
      "jvm_args": ["-Xss8m", "-Xmx1g"]
    },
    "initialization_options": { "validateDelayMs": 400, "databaseCompletion": true }
  }
}
```

- **`jar`** runs that jar with Java, instead of the `basex-tools` launcher.
- **`java`** is the Java to run a jar with. The default is `JAVA_HOME`, then `java` on the `PATH`.
- **`jvm_args`** replaces the default JVM options, `-Xss8m -XX:+UseSerialGC`. With the launcher, they are passed as `BASEX_TOOLS_JVM_OPTS`.
- **`initialization_options`** are described in [basex-tools' README](https://github.com/hutchkintoot/basex-tools#language-server).

## Editing

As you type, BaseX checks the file. You also get:

- completion of functions, variables, prefixes, module URIs, and database names and paths;
- hover with signatures and xqDoc;
- go to definition, references, highlighting and rename across imported modules;
- an outline. RESTXQ functions show their annotations.

## Running queries

The ▶ next to a main module's query body, or **task: spawn**, offers:

- **XQuery: run FILE**: runs `basex-tools run FILE`. The query runs on the BaseX server in the project's `.basex-tools/config.json` if there is one, else in-process, with that file's scenario settings (external variables, context, output file).
- **XQuery: run FILE in this process**: the same with `--local`.
- **XQuery: run selection**: runs the selected text with `basex-tools run --query`. It appears only when text is selected. The query runs from the project folder, and error lines count from the start of the selection. This needs a basex-tools with `--query`.

Zed offers no tasks in a buffer that has never been saved, so save a query to a file to run it. A scratch file outside the project works too.

Errors appear as `file:line:column: error [CODE] message`, which Zed's terminal links to the source. The configuration file is described in [basex-tools' README](https://github.com/hutchkintoot/basex-tools#running-queries).

## Querying an open XML document

`basex-tools query FILE` asks for XPath and XQuery expressions and runs them on an XML document. An extension can't add tasks to another extension's language, so to use it on XML files, add a task and a key to your own configuration. The [manual](docs/manual.md#querying-an-open-xml-document) has both, ready to copy.

## Development

To try a change, install the extension from a clone as a dev extension. You need Rust installed with rustup, which Zed uses to compile dev extensions, and Zed must be restarted after installing Rust so it finds `cargo`.

1. Uninstall XQuery (BaseX) from the Extensions page if it is installed from the registry.
2. Clone this repository.
3. In Zed, run **zed: install dev extension** from the command palette and choose the clone.

```sh
cargo fmt --check
cargo clippy --release --target wasm32-wasip2 -- -D warnings
cargo build --release --target wasm32-wasip2    # check that the extension compiles
```

CI (`.github/workflows/ci.yml`) runs the same three on pushes to `main` and on pull requests, and checks that `languages/xquery/tasks.json` parses.

After changing the extension, use **Rebuild** on it in Zed's Extensions page. To work on the language server at the same time, build basex-tools and point the `jar` setting at it, or run `make install` there. After changing the jar, run **editor: restart language server**.

To work on the grammar, point `[grammars.xquery]` in `extension.toml` at a local checkout of tree-sitter-xquery and a commit in it, as the comment there shows.

## License

MIT, see [LICENSE](LICENSE).
