# Binary Preview

Binary Preview is a language server and a set of editor extensions that show
useful information when hovering over numeric literals and file paths in source
code.

![Binary Preview hover demo](assets/binary-preview-demo.gif)

## Features

- C, C++, Rust, and Python source files
- Decimal, hexadecimal (`0x`), and binary (`0b`) integer literals
- Decimal floating-point and scientific notation
- File paths in quoted and unquoted source text
- Full Markdown previews and CSV previews with row and column counts
- PE, ELF, Mach-O, Universal Mach-O, and archive summaries
- Firmware memory usage by region for ARM ELF32 with a GNU linker map
- File size and a hex dump of the first 64 bytes for binary files

Relative paths are checked from the source file's directory first, then from
the Zed worktree when available, and finally from the LSP workspace folder.

## Markdown and CSV previews

In a C, C++, Rust, or Python source file, hover over a path such as `README.md`
or `data/results.csv`. If the path contains spaces, enclose it in double quotes,
as in `"data/test results.csv"`.

- **Markdown (`.md`)** shows the full document.
- **CSV (`.csv`)** shows the header, the first 10 data rows, and the total row
  and column counts. If the file has more than nine columns, the preview shows
  the first four and last four columns with `...` in the middle.

The CSV row count excludes the header. If records have different widths, the
column count is the maximum number of fields in any record, including the
header. The language server scans the file to compute these totals.

## Firmware memory explorer

Place an ARM ELF32 file and its GNU linker map in the same directory with the
same base name. For example, add these paths to a supported source file and
hover over either one.

```cpp
// build/firmware.elf
// build/firmware.map
```

- **ELF hover** shows the ELF header summary, memory usage by region, and the
  first 64 header bytes in that order. If the matching map is unavailable, the
  hover shows the ELF summary and header bytes.
- **MAP hover** shows memory usage when a matching ARM ELF32 file is available.
  With the map alone, it shows each region's start address, capacity, and
  attributes.

The usage table shows used bytes, total capacity, free bytes, and utilization
for each region. It uses the map's `Memory Configuration` section for region
boundaries and the ELF's `PT_LOAD` segments to count bytes occupied at load
and run time. Overlapping ranges within a region count once.

## Editor support

- [VS Code extension](vscode-extension): installation, settings, automatic LSP
  downloads, and local development
- [Zed extension](zed-extension): installation, LSP integration, and the design
  background specific to Zed

Both extensions use the same `binary-preview-lsp` implementation and provide
the same hover analysis.

## Repository structure

- `binary-preview-lsp/`: Rust language server and binary parsers
- `vscode-extension/`: VS Code language client
- `zed-extension/`: Zed language server extension
- `assets/`: shared project assets

## Supported platforms

Tested and supported platforms are:

- Windows x86_64
- macOS Apple Silicon

## Development

Build and test the language server:

```sh
cargo test --manifest-path binary-preview-lsp/Cargo.toml
cargo build --release --manifest-path binary-preview-lsp/Cargo.toml
```

Editor-specific build and development instructions are available in each
extension directory.

## Known limitations

Numeric literal parsing supports a common subset of C-like syntax rather than
each language's complete grammar.

- Python octal, underscore-separated, complex, and arbitrary-precision integer
  literals are not fully supported.
- Rust type suffixes and underscore-separated literals are not yet supported.
- Unary signs are not included in numeric literal analysis.
- String escape sequences are not decoded when resolving file paths.
- Binary files are inspected through source-code hover information rather than
  a dedicated binary editor view.

## License

MIT
