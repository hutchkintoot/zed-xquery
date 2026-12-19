# Sample project

A small XQuery project to try the extension with: open this folder in Zed.

- `report.xq`: a main module that lists the oldest books.
- `lib/books.xqm`: a library module it imports, with xqDoc comments and a RESTXQ function.
- `data/books.xml`: the data.
- `.basex-tools/config.json`: a run scenario for `report.xq` (it binds `$limit` to 2), and a commented-out server.

See [the manual](../docs/manual.md).
