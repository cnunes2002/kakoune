<h1 align="center">Kakoune - Modal Code and Text Editor on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-0969da?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Kakoune - modal editor, multiple selections, terminal editor, live editing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Kakoune on Windows, reference page banner" width="100%"></p>

<h2 align="center">Start the Installer</h2>

<p align="center">
  <a href="https://cnunes2002.github.io/kakoune/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Kakoune

Kakoune is a modal text editor from the Kakoune project that treats selections as first-class objects. Commands operate on the current selection and update the buffer live, so you see the result before committing. It runs inside a terminal on Windows 10/11 through Windows Terminal or a similar console.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Network | Not required | Not required |
| Storage | 200 MB free | 1 GB free |
| Terminal | Basic console | Windows Terminal with UTF-8 |

## Recipes

### Recipe 1: Install Kakoune with the official Windows archive

Get a working `kak` binary on your PATH without a package manager.

1. Download the Windows archive from the Kakoune GitHub releases page.
2. Extract it to `C:\Tools\kakoune` so the `kak.exe` and `kak-lsp` folders sit together.
3. Add `C:\Tools\kakoune\bin` to your user PATH through System Properties, Environment Variables.
4. Open a new Windows Terminal tab and run `kak --version` to confirm it launches.

**Gotcha:** An already-open terminal keeps the old PATH, so restart the tab after editing environment variables.

### Recipe 2: Open a file and select the whole buffer

Move from launch to a fully selected buffer in two keystrokes.

1. Run `kak src\main.c` from your project directory.
2. Press `%` to select everything in the buffer.
3. Press `s` and type a pattern to add selections on each match.
4. Press `Esc` to drop back to the single cursor.

**Gotcha:** `%` selects the full buffer including the trailing newline, so `d` at that point leaves an empty file.

### Recipe 3: Rename a variable across a file with multiple cursors
​
Change every occurrence of an identifier in one pass.

1. Place the cursor on the variable name.
2. Press `*` to select the word and set it as the search pattern.
3. Press `n` to extend a selection to the next match, repeat until all targets are selected.
4. Press `c` to change all selections at once and type the new name.
5. Press `Esc` to apply and exit insert mode.

**Gotcha:** `n` skips matches already covered by your selection, so count carefully or press `Alt-n` to select them explicitly.

### Recipe 4: Split a window and edit a header plus source side by side

Work on a `.h` and `.c` pair without leaving Kakoune.

1. Open the first file with `kak include\engine.h`.
2. Type `:edit src\engine.c` and press Enter to load the second file.
3. Run `:vsplit` to divide the window into two panes.
4. Switch panes with `Ctrl-w` followed by `h` or `l`.

**Gotcha:** `:vsplit` without an argument opens the same buffer twice, so pass a filename or use `:edit` first.

### Recipe 5: Save and reload a file after an external build changes it

Pick up changes made by your compiler or another tool.

1. Notice the modified indicator in the status line after a build writes the file.
2. Press `:w` to write your buffer if you have unsaved edits.
3. Run `:reload` to pull the on-disk version into the buffer.
4. Run `:reload!` only when you are sure you want to discard local edits.

**Gotcha:** `:reload!` drops unsaved changes silently, so run `:w` first if the buffer is dirty.

### Recipe 6: Search and replace inside a visual selection

Limit a substitution to one function body instead of the whole file.

1. Select the region with `v` and movement keys or `%` for the buffer.
2. Press `s` and type the text to find, then Enter.
3. Type `c`, enter the replacement text, and press `Esc`.
4. Verify each change with `u` to undo if a match was wrong.

**Gotcha:** `s` searches only inside the current selection, so extend the selection before running it if a match falls outside.

## FAQ

### How do I configure Kakoune on Windows?

Create `%APPDATA%\kak\kakrc` and add your `set-option` and `define-command` lines there. Kakoune reads this file at startup, and `:source %val{config}` reloads it without restarting.

### Where does Kakoune store my settings and plugins?

Settings live in `%APPDATA%\kak`, with `kakrc` as the entry point. Plugins are usually cloned into a subfolder there and sourced from `kakrc`.

### Can I use Kakoune with a language server on Windows?

Yes. Install `kak-lsp` from the same release archive, start it in a terminal, and send requests with `:lsp-hover` or `:lsp-definition` after configuring a server command.

### Why does Kakoune ignore my Ctrl key presses in the console?
​
The legacy Windows console swallows some Ctrl combinations. Run `kak` inside Windows Terminal, which forwards them correctly, and check that your keyboard layout does not remap the key.

## Notes

Kakoune is developed by the Kakoune project and distributed under the Unlicense. Windows is a trademark of Microsoft Corporation. This page is an independent landing page and is not affiliated with or endorsed by the Kakoune maintainers.

<!-- m:5a0705851d -->

