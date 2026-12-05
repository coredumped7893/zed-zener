# Zener for Zed

Language support for [Zener](https://github.com/diodeinc/pcb) `.zen` PCB design files in the [Zed](https://zed.dev) editor.

Zener is Starlark with extra builtins, so the extension parses `.zen` files with the existing `tree-sitter-starlark` grammar and hands the language smarts to `pcb lsp`, the language server that ships with the `pcb` CLI.

## Features

- Syntax highlighting, with Zener builtins and unit constructors (`Net`, `Component`, `io`, `Voltage`, `Resistance`, ...) highlighted as builtins.
- Outline of `def` functions, bracket matching, auto-indent and text objects.
- Diagnostics, completion, hover, signature help and go-to-definition from `pcb lsp`.
- Snippets for 34 Zener builtins. `pcb lsp` does not complete them, so the snippets fill that gap.

```mermaid
flowchart LR
    file[".zen file"] --> zed[Zed]
    zed --> ts["tree-sitter-starlark<br/>highlighting, outline, indents"]
    zed --> snip["snippets/zener.json"]
    zed --> ext["Zener extension (Wasm)"]
    ext -->|"starts over stdio"| lsp["pcb lsp<br/>diagnostics, completion, hover"]
```

## Requirements

The language server comes from the `pcb` CLI. The extension does not download it, so install it yourself with the script from the `pcb` repository:

```sh
curl -fsSL https://raw.githubusercontent.com/diodeinc/pcb/main/install.sh | bash
```

Then make sure your shell can find it:

```sh
command -v pcb
```

The extension looks for `pcb` on the `PATH` that Zed sees. If the binary lives somewhere else, set `lsp.zener.binary.path` (see [Configuration](#configuration)).

Without `pcb`, Zed still gives you highlighting, the outline, indentation and snippets, but no diagnostics, completion or hover. The Zed log (`zed: open log`) then says that `pcb` was not found in `PATH`.

## Installation

In Zed, run `zed: extensions` from the command palette, search for "Zener" and click Install.

To build from source instead, you need Rust installed through `rustup`, with the `wasm32-wasip2` target:

```sh
rustup target add wasm32-wasip2
```

1. Clone this repository.
2. In Zed, run `zed: extensions` from the command palette.
3. Click "Install Dev Extension" and pick the cloned directory.

Open any `.zen` file. The status bar should show the language as Zener, and `pcb lsp` starts in the background.

## Configuration

By default the extension runs `pcb lsp`, with `pcb` taken from `PATH`. You can override the binary and its arguments in Zed's `settings.json`:

```json
{
  "lsp": {
    "zener": {
      "binary": {
        "path": "/home/you/.local/bin/pcb",
        "arguments": ["lsp", "--offline"]
      }
    }
  }
}
```

`--offline` keeps `pcb lsp` off the network and makes it use vendored dependencies.

`arguments` replaces the default `["lsp"]` instead of adding to it. Keep `lsp` as the first argument.

The extension picks the command like this:

```mermaid
flowchart TD
    start([Open a .zen file]) --> path{"lsp.zener.binary.path set?"}
    path -->|yes| use_path[Use that path]
    path -->|no| which{"pcb found in PATH?"}
    which -->|yes| use_which[Use pcb from PATH]
    which -->|no| err["Error: points to the pcb installer<br/>and lsp.zener.binary.path"]
    use_path --> args{"lsp.zener.binary.arguments set?"}
    use_which --> args
    args -->|yes| custom[Run with your arguments]
    args -->|no| default["Run pcb lsp"]
```

### Zed from Flatpak

The Flatpak sandbox may not see the `PATH` where `pcb` lives. If Zed says it cannot find `pcb`, set `lsp.zener.binary.path` to the absolute path of the binary.

## Formatting

Zed does not format `.zen` files. Run the formatter from a terminal:

```sh
pcb fmt board.zen          # rewrite the file
pcb fmt --diff board.zen   # show the diff, leave the file alone
pcb fmt --check board.zen  # exit non-zero if the file needs formatting
```

## Development

`example/example.zen` is a small board for checking highlighting and the language server by hand. Unit tests cover how the extension resolves the `pcb` command:

```sh
cargo test
```

After a change, rebuild the extension from the Extensions page in Zed.

## License

MIT. Based on [zed-starlark](https://github.com/zaucy/zed-starlark) by Ezekiel Warren.
