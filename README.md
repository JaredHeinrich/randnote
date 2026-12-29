<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo.svg" alt="randnote" width="420">
  </picture>
</p>

# rn - randnote /ʁantnoʊt/

[![CICD](https://github.com/JaredHeinrich/randnote/actions/workflows/ci.yml/badge.svg)](https://github.com/JaredHeinrich/randnote/actions/workflows/ci.yml)
[![Version info](https://img.shields.io/crates/v/randnote.svg)](https://crates.io/crates/randnote)

`rn` is a command line tool for managing plain text notes.

All notes live in one place and are available from everywhere in the terminal:
create, open, rename and archive them without having to remember where they are
stored. The name comes from the German word *Randnotiz*, a note in the margin.

[Installation](#installation) • [Quick start](#quick-start) •
[Usage](#usage) • [Config](#config) • [Changelog](CHANGELOG.md)

## Installation
`rn` currently supports Linux and macOS. It might work on other operating
systems, but this is not tested.

### Cargo
Install `rn` with Rust's package manager [cargo](https://github.com/rust-lang/cargo):
```
cargo install randnote
```

### From local source
```
git clone https://github.com/JaredHeinrich/randnote.git
cd randnote
cargo install --path .
```

### Completions
Completions are currently only available for zsh. Support for other shells like
bash and fish is planned.

Generate the completion script and save it to a directory in your `fpath`, e.g.:
```
rn completions --shell zsh > ~/.local/share/zsh/completions/_rn
```
If that directory is not in your `fpath` yet, add it in your `.zshrc` before
`compinit` is called:
```
fpath=(~/.local/share/zsh/completions $fpath)
```

## Quick start
```
rn new ideas          # create a note
rn open ideas         # open it in your editor
rn ls                 # list all notes
rn archive save ideas # move it to the archive
```

## Usage
Run `rn` or `rn --help` for an overview, and `rn <COMMAND> --help` for details
on a command.

### Notes

| Command | Description |
|---|---|
| `rn new <NAME>...` | Create one or more notes |
| `rn open <NAME>` | Open a note in the configured editor |
| `rn rename <NAME> <NEW_NAME>` | Rename a note |
| `rn rm <NAME>...` | Delete one or more notes (alias of `remove`) |
| `rn ls` | List all notes (alias of `list`) |

Options:
- `rn open -e <EDITOR>` opens the note with a different editor than the configured one.
- `rn open -n` creates the note first, if it does not exist yet.
- `rn rename -f` overwrites an existing note named `<NEW_NAME>`.

### Archive
Archived notes are kept out of the way of your active notes, but can be
restored at any time. When a note is archived, a timestamp is appended to its
name, e.g. `ideas_29-12-2026-14:03:12`.

| Command | Description |
|---|---|
| `rn archive save <NAME>...` | Move one or more notes to the archive |
| `rn archive ls` | List all archived notes |
| `rn archive open <NAME>` | Open an archived note |
| `rn archive restore <NAME>` | Copy an archived note back to the notes |
| `rn archive rm <NAME>...` | Delete one or more archived notes permanently |

By default `restore` uses the name without the timestamp. Use `--new-name <NAME>`
to choose a different name, or `--force` to replace an existing note.

### Note names
A note name is a plain file name. It mustn't be a path, start with a `.` or a
`-`, or have leading or trailing whitespace.

If a command gets several names and fails for one of them, the remaining notes
are still processed. All errors are reported and the exit code is 1.

### Storage
Notes are stored in `$HOME/.rn`, which is created when a command that works
with notes is run:
- `$HOME/.rn/notebook` contains your notes.
- `$HOME/.rn/archive` contains archived notes.

To keep the completion scripts simple, this location is currently not
configurable.

## Config
`rn` is configured with the file `$HOME/.config/rn/rn.toml`.

Generate a config file with the default values (use `--force` to overwrite an
existing one):
```
rn config generate
```

Currently the only option is the editor used to open notes:
```toml
editor = "nvim"
```

Show config values:
```
rn config ls          # all values set in the config file
rn config get editor  # specific values
```

## License
`randnote` is distributed under the terms of the MIT License.

See the [LICENSE](LICENSE) file for license details.
