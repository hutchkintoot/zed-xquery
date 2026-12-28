# XQuery (BaseX) for Zed: manual

This extension makes Zed an XQuery editor backed by your own BaseX. BaseX checks your queries as you type. You can complete, look up, navigate and rename across modules, and run queries in Zed's terminal.

The screenshots come from the sample project in [`examples/`](../examples). Open that folder in Zed to follow along. Shortcuts are Zed's defaults on Linux. Every command can also be found in the command palette (**ctrl-shift-p**).

- [Setting up](#setting-up)
- [The sample project](#the-sample-project)
- [Editing](#editing)
- [Running queries](#running-queries)
- [Querying an open XML document](#querying-an-open-xml-document)
- [Troubleshooting](#troubleshooting)

## Setting up

You need:

- **BaseX**, found through `$BASEX_HOME` or the `basex` command on the `PATH`.
- **Java 21 or newer.**
- **basex-tools**, which runs the language server and the queries. In a clone of [basex-tools](https://github.com/hutchkintoot/basex-tools), `make install` puts the `basex-tools` command in `~/.local/bin`. Without it, the extension downloads the basex-tools jar from its latest release. The run tasks still need the command, though.

Install the extension as a dev extension: run **zed: install dev extension** and choose your clone of this repository. Zed compiles it with Rust, so Rust must be installed with rustup.

Files ending in `.xq`, `.xqm`, `.xql`, `.xqy`, `.xquery` and `.xqws` open as **XQuery**, as the status bar shows. To treat another buffer as XQuery, use **language selector: toggle** (**ctrl-k m**).

## The sample project

```
examples/
├── .basex-tools/config.json   run settings: a scenario for report.xq, an optional server
├── data/books.xml             five books
├── lib/books.xqm              library module: books:oldest, books:describe, a RESTXQ page
└── report.xq                  main module: lists the oldest books
```

![report.xq open in Zed](images/editor.png)

The ▶ in the gutter marks the body of a main module. It runs the query (see [Running queries](#running-queries)).

## Editing

### Errors as you type

A moment after you stop typing, BaseX parses the file and, for a main module, compiles it. Errors are underlined. The message shows on hover, in the status bar and in **diagnostics: deploy** (**ctrl-shift-m**). **F8** jumps to the next error.

Compiling catches more than syntax errors. Here a string is passed to a function that takes an `element(book)`:

![A type error, underlined, with BaseX's message](images/diagnostics.png)

What gets checked:

- Unsaved changes, including changes in modules you import.
- An error inside an imported module shows on that module's `at "…"` in the importing file.
- When you change a library, the open modules that import it are checked again.
- BaseX stops at the first error, so each file shows at most one.

### Completion

Completion opens as you type, or with **ctrl-space**.

- After a prefix such as `books:`, you get that module's functions, with their signatures and xqDoc. BaseX's built-in functions come with a link to their documentation.
- A call is inserted with placeholders for its arguments.
- `$` offers the variables in scope, global ones from imported modules included.
- `%` offers annotations.
- In `import module namespace p = "…"`, completion offers the library modules in your project, and picking one fills in `at "…"` too.

![Completing the functions of an imported module](images/completion.png)

The grey line above the list, with **Alt**, is a suggestion from Zed's own edit prediction, not from this extension.

In the string arguments of `db:` functions, you get the names of your databases, and then the folders and resources inside one. They come from the server in `.basex-tools/config.json` if there is one, otherwise from your local BaseX:

![Completing database names in db:get](images/db-completion.png)

### Hover

Hover the mouse over a name, or press **ctrl-k ctrl-i**. For your own functions and variables you see the declaration, the xqDoc comment and the file. For built-in functions you see the signature and a link to the BaseX documentation. For local variables you see where they are bound.

![Hover over books:describe](images/hover.png)

### Go to definition, references and rename

- **Go to definition** (**F12**, or ctrl-click) jumps to the declaration, in another module if need be, including modules installed in the BaseX repository. On an import, it opens the module.
- **Find all references** (**alt-shift-F12**) lists every use of a function or variable across the project. Functions are matched by name and number of arguments.
- With the cursor on a name, its other uses in the file are highlighted.

![Go to definition opened books:oldest in lib/books.xqm](images/definition.png)

![All references to books:describe](images/references.png)

**Rename** (**F2**) renames a function or variable everywhere it is used. You type only the new local name. Each file keeps its own prefix, so `books:oldest` in one module and `b:oldest` in another both get the new name. Built-in functions, and modules outside your project, can't be renamed.

![Renaming books:oldest](images/rename.png)

### Outline

**outline: toggle** (**ctrl-shift-o**) lists the module's declarations: namespaces, variables, and functions with their parameters. RESTXQ functions show their annotations. Type to filter, then Enter to jump. The breadcrumb above the editor shows where the cursor is.

![The outline of lib/books.xqm](images/outline.png)

## Running queries

### Running a file

Click the ▶ next to a main module's body, or run **task: spawn** (**alt-shift-t**). Both offer:

- **XQuery: run FILE**: `basex-tools run FILE`. If `.basex-tools/config.json` configures a server, the query runs on that server. Otherwise it runs in a BaseX started by basex-tools.
- **XQuery: run FILE in this process (not on the server)**: the same, but never on the server (`--local`).

![The run tasks for report.xq](images/tasks.png)

The result appears in Zed's terminal panel:

![The result of report.xq](images/run.png)

`report.xq` declares `$limit` with a default of 3, yet only two books came out. That's because the project's configuration has a **scenario** for `report.xq`, which binds `$limit` to 2. The first output line names the scenario.

A task runs the file **as saved on disk**, so save before you run.

**task: rerun** (**alt-t**) runs the last task again.

### Configuration: scenarios and a server

`.basex-tools/config.json` sits at the project root. It allows comments and trailing commas.

```jsonc
{
  // Run queries on this BaseX server (optional). The password comes from the environment variable.
  "server": { "host": "localhost", "port": 1984, "user": "admin", "passwordEnv": "BASEX_PASSWORD" },
  "scenarios": [
    // Used whenever report.xq is run: external variables, a context document, an output file.
    { "name": "report", "query": "report.xq", "bind": { "limit": 2 },
      "context": "data/books.xml", "output": "out/report.xml" }
  ]
}
```

Paths are relative to the project root. The full format is described in [basex-tools' README](https://github.com/hutchkintoot/basex-tools#running-queries).

**On the server or in this process?**

| | On the server | In this process |
|---|---|---|
| Who runs the query | the BaseX server in the configuration | a BaseX started by basex-tools, like the `basex` command |
| Databases, options, repository | the server's | your local BaseX's |
| Files written by the query | on the server's machine | on yours |
| Needs | a running server and its password | nothing |

Relative imports and `doc()` resolve from the query file either way.

BaseX doesn't protect a database from two processes writing it at once. If an updating query runs in this process while a BaseX server is up, basex-tools prints a warning. Configure the server so the query runs there.

### Running a selection

Select part of a query and choose **XQuery: run selection** in **task: spawn**. It runs just the selected text, from the project folder, so `doc("data/books.xml")` finds the file:

![Running the selection doc("data/books.xml")//book](images/run-selection.png)

The task appears only while text is selected. Error lines count from the start of the selection.

### Errors

Query errors are printed as `file:line:column: error [CODE] message`, also when they happen in an imported module. Ctrl-click the location in the terminal to jump there.

## Querying an open XML document

You can run XPath and XQuery on the XML document you are editing. XML files belong to Zed's XML extension, and an extension can't add tasks to another one's language, so this takes a little configuration of your own. It needs a `basex-tools` that has the `query` command (`basex-tools help` lists it).

Add the task with **zed: open tasks**:

```json
[
  {
    "label": "XML: query this document",
    "command": "basex-tools",
    "args": ["query", "$ZED_FILE"],
    "save": "current",
    "use_new_terminal": false,
    "allow_concurrent_runs": false,
    "reveal": "always"
  }
]
```

And a key for it with **zed: open keymap file**:

```json
[
  {
    "context": "Editor && extension == xml",
    "bindings": {
      "alt-x": ["task::Spawn", { "task_name": "XML: query this document" }]
    }
  }
]
```

Press the key in an XML file, and type a query in the terminal:

```
books.xml> //book[@year < 1850]/title
<title>Pride and Prejudice</title>
<title>Jane Eyre</title>
2 items
books.xml> :open
```

- The task saves the file when it starts. After that, save your edits before you query again: every query reads the file anew.
- The document's namespace prefixes work without declaring them, and names without a prefix match in any namespace, so `//title` finds DocBook titles.
- `:open` opens the last result in an editor tab. Up and down recall earlier queries. `:quit` or Ctrl-D ends.
- Updating expressions change only a copy in memory, never the file.

Zed can't limit a task of yours to one language, so **task: spawn** also lists it for other files.

## Troubleshooting

**The run tasks don't appear in a new buffer.** Zed offers no tasks in a buffer that has never been saved, even one set to XQuery. Save the query to a file first. A scratch file outside the project works too.

**The ▶ is there, but the task fails with "basex-tools: command not found".** Install the `basex-tools` command (see [Setting up](#setting-up)). Zed takes the `PATH` from your shell, so `~/.local/bin` must be on the `PATH` your shell sets up.

**No errors, completion or hover.** The language server may not have started. **zed: open log** shows why, for example Java or BaseX not found. The server's own messages are in **dev: open language server logs**, under *BaseX Language Server*.

**The language server needs other options.** Settings go under `lsp.basex-ls` in Zed's `settings.json`. You can set the jar, the Java to use, JVM options, how long to wait before checking, and whether to compile main modules. They are listed in the [README](../README.md#settings).

**Working on the extension itself.** After you change it, run **zed: rebuild dev extension**. Changes to `languages/xquery/tasks.json` take effect only after Zed is restarted.
