# Binary Preview for VS Code

Binary Preview adds hover information for numeric literals and file paths in C,
C++, Rust, and Python source files.

![Binary Preview hover demo](https://raw.githubusercontent.com/exelsior87/binary-preview/main/assets/binary-preview-demo.gif)

## Features

- Decimal, hexadecimal (`0x`), and binary (`0b`) integer literals
- Decimal floating-point and scientific notation
- File paths in quoted and unquoted source text
- Full Markdown previews and CSV previews with row and column counts
- PE, ELF, Mach-O, Universal Mach-O, and archive summaries
- Firmware memory usage by region for ARM ELF32 with a GNU linker map
- File size and a hex dump of the first 64 bytes for binary files

Hover over a supported numeric literal or a file path to see its preview.
Relative paths are checked from the source file's directory first, then from its
workspace folder.

## Markdown and CSV previews

In a C, C++, Rust, or Python source file, hover over a path such as `README.md`
or `data/results.csv`. If the path contains spaces, enclose it in double quotes,
as in `"data/test results.csv"`.

- **Markdown (`.md`)** shows the full document.
- **CSV (`.csv`)** shows the header, the first 10 data rows, and the total row
  and column counts. The row count excludes the header. For files with more
  than nine columns, the preview shows the first four and last four columns
  with `...` in the middle.

## Firmware memory explorer

In a supported source file, hover over a path such as `build/firmware.elf` or
`build/firmware.map`. Place the ELF and GNU linker map in the same directory
with the same base name to see used bytes, total capacity, free bytes, and
utilization for each memory region. A map on its own shows region start
addresses, capacities, and attributes.

## Language server installation

The extension automatically downloads the appropriate `binary-preview-lsp`
executable from the latest
[GitHub release](https://github.com/exelsior87/binary-preview/releases). The
downloaded server is stored in VS Code's extension global storage and reused on
subsequent starts.

When GitHub cannot be reached or a new server download fails, the extension
falls back to the most recently downloaded server in its local cache. An error
is shown only when no cached server is available.

The officially tested and supported platforms are Windows x86_64 and macOS
Apple Silicon.

## Settings

### `binaryPreview.server.path`

An absolute path to a local `binary-preview-lsp` executable. Leave this setting
empty to use automatic downloads.

After changing the path, run **Binary Preview: Restart Language Server** from
the Command Palette.

## Local installation

To build a VSIX from the repository:

```sh
cd vscode-extension
npm install
npm run package
```

In VS Code, run **Extensions: Install from VSIX...** and select the generated
`.vsix` file.

## Development

Build the language server:

```sh
cargo build --manifest-path binary-preview-lsp/Cargo.toml
```

Build the extension:

```sh
cd vscode-extension
npm install
npm run compile
```

Set `binaryPreview.server.path` to the local server executable, then restart the
language server from the Command Palette.

## Known limitations

- Numeric literal parsing supports a common subset of C-like syntax.
- Unary signs are not included in numeric literal analysis.
- String escape sequences are not decoded when resolving file paths.
- Binary files are inspected through hover information rather than a dedicated
  binary editor.

## Source and issues

Source code and issue tracking are available in the
[Binary Preview repository](https://github.com/exelsior87/binary-preview).

## License

MIT
