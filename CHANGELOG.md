# 0.4.0 (29-12-2026)

Print errors to stderr instead of stdout.

Simplify the descriptions of some commands in the help text.

Only load the config file for commands that need it. `--help`, `completions` and
`config generate --force` now also work if the config file is invalid.

`config` and `completions` no longer create the directory `$HOME/.rn`.

Note names mustn't start with a dash. Existing notes with such a name have to be
renamed manually, e.g. `mv ~/.rn/notebook/-note ~/.rn/notebook/note`.

Improve the completions for zsh:
- Escape special characters in note names, e.g. spaces.
- Complete note names after e.g. `archive rm`.
- Complete arguments correctly after the short options `-e`, `-n` and `-s`.
- Don't suggest notes that are already part of the command.
- Don't suggest directories as notes.

# 0.3.0 (17-12-2026)

Allow multiple note names for `new`, `remove`, `archive save` and
`archive remove`, e.g. `rn rm note_1 note_2`. If the command fails for
one note, the remaining notes are still processed, all errors are
reported and the exit code is 1.

`new`, `remove` and `archive remove` no longer print a confirmation message on
success.

Always start the editor in the directory of the opened note, not only for
`nvim`.

Show an error if a note name points to a directory instead of a file.

Show an error instead of panicking if the config file path has no parent
directory.

Move `CHANGELOG.md` from `doc/` to the root of the release archives.

# 0.2.2 (19-09-2026)

Add help message on how to install completions for zsh.

Add flag `--new` to `open` to create note if it does not exist.

Add a flag `--force` for `archive restore` to replace the existing note if the
name of the restored note is already taken.

Add more concrete error messages for invalid note names.

# 0.2.1 (15-09-2026)

Add `rename` command.

# 0.2.0 (23-08-2026)

Rename directory `notebooks` to `notebook`.
Since each entry is now called a note the sum of all notes is the notebook.

Improve error handling in `file_operations.rs`.

Handle some open edge cases with errors instead of panicking.
