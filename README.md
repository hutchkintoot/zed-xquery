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
- **basex-tools.** Install its `basex-tools` launcher on the `PATH` with `make install` in a clone of basex-tools. The language server then starts through it, and the run tasks need it. Without the launcher, the extension runs a jar given in the `jar` setting, or one downloaded from basex-tools' latest release.

## Install

Until it's in Zed's extension registry, install it as a dev extension. You need Rust installed with rustup, which Zed uses to compile dev extensions, and Zed must be restarted after installing Rust so it finds `cargo`.

1. Clone this repository.
2. In Zed, run **zed: install dev extension** from the command palette and choose the clone.

`.xq`, `.xqm`, `.xql`, `.xqy`, `.xquery` and `.xqws` files open as **XQuery**.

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

## Licence

MIT.
