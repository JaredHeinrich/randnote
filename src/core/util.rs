use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use crate::config::Config;
use crate::core::error::Error;

use super::error::Result;

const NOTEBOOK_DIR_NAME: &str = "notebook";
const ARCHIVE_DIR_NAME: &str = "archive";

/// Different states a note can be in.
#[derive(Clone, Copy)]
pub enum NoteState {
    /// `Active` notes are in the notebook and can be directly accessed.
    Active,
    /// `Archived` notes are in the archive and can only be accessed with the `archive` subcommand.
    Archived,
}

/// Get path to the notebook directory, where active notes are stored.
fn notebook_path(config: &Config) -> PathBuf {
    let mut notebook_dir = config.root_dir.clone();
    notebook_dir.push(NOTEBOOK_DIR_NAME);
    notebook_dir
}

/// Get path to the archive directory, where archived notes are stored.
fn archive_path(config: &Config) -> PathBuf {
    let mut archive_dir = config.root_dir.clone();
    archive_dir.push(ARCHIVE_DIR_NAME);
    archive_dir
}

/// Get the path for the directory for notes of specific `state`.
fn dir_path(config: &Config, state: NoteState) -> PathBuf {
    match state {
        NoteState::Active => notebook_path(config),
        NoteState::Archived => archive_path(config),
    }
}

/// Get the path of a note with specific `name` and `state`.
fn note_path(config: &Config, name: &str, state: NoteState) -> PathBuf {
    let mut path = dir_path(config, state);
    path.push(name);
    path
}

/// Get the path of an active note with specific `name`.
#[must_use]
pub fn active_note_path(config: &Config, name: &str) -> PathBuf {
    let mut path = notebook_path(config);
    path.push(name);
    path
}

/// Get the path of an archived note with specific `name`.
#[must_use]
pub fn archived_note_path(config: &Config, name: &str) -> PathBuf {
    let mut path = archive_path(config);
    path.push(name);
    path
}

/// What currently resides at a note's path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// Nothing exists at the path.
    Missing,
    /// A regular file (a valid note).
    File,
    /// A directory, which is never a valid note.
    Directory,
}

/// Classify what resides at `path`.
///
/// Treats anything that is neither missing nor a directory (e.g. a symlink to a
/// file) as [`PathKind::File`], since notes are only ever created as regular files.
///
/// # Errors
///
/// Forwards io errors from querying the filesystem (e.g. permission denied).
pub fn path_kind(path: &Path) -> Result<PathKind> {
    if !fs::exists(path)? {
        return Ok(PathKind::Missing);
    }
    if path.is_dir() {
        return Ok(PathKind::Directory);
    }
    Ok(PathKind::File)
}

/// Ensures that expected directories are present.
///
/// * `root_dir` directory used for all application data except config.
/// * `notebook` directory inside root to store active notes.
/// * `archive` directory inside root to store archived notes.
///
/// # Errors
///
/// Forwards errors that may occur when checking or creating directories.
pub fn check_dir_structure(config: &Config) -> Result<()> {
    if !fs::exists(&config.root_dir)? {
        fs::create_dir_all(&config.root_dir)?;
    }
    let notebook_path = notebook_path(config);
    if !fs::exists(&notebook_path)? {
        fs::create_dir_all(&notebook_path)?;
    }
    let archive_path = archive_path(config);
    if !fs::exists(&archive_path)? {
        fs::create_dir_all(&archive_path)?;
    }
    Ok(())
}

/// Open a note with specific `name` and `state` using editor from `config`.
///
/// # Errors
///
/// * Note with given `name` and `state` does not exist.
/// * The note's path is a directory rather than a file.
/// * The configured editor is not installed.
/// * The note's path has no parent directory.
/// * The editor command fails to execute.
pub fn open_note(config: &Config, name: String, state: NoteState) -> Result<()> {
    let path = note_path(config, name.as_str(), state);
    match path_kind(&path)? {
        PathKind::Missing => return Err(Error::NotFound(name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
        PathKind::File => {}
    }
    open_path(&config.editor, &path)?;
    Ok(())
}

/// Open `path` using given editor command.
///
/// The editor is launched with its working directory set to the note's parent
/// directory, so editors that resolve relative paths (e.g. for related files)
/// behave as if invoked from there.
///
/// # Arguments
///
/// * `editor_command` - command used to open file
/// * `path` - path to open
///
/// # Errors
///
/// * `editor_command` is not installed
/// * `path` does not have a parent directory
/// * execution of the command fails for other reason
fn open_path(editor_command: &str, path: &Path) -> Result<()> {
    let parent_path = path.parent().ok_or(Error::NoParentDirectory)?;
    Command::new(editor_command)
        .current_dir(parent_path)
        .arg(path.as_os_str())
        .status()
        .map(|_| ())
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => Error::CommandNotInstalled(editor_command.to_owned()),
            _ => Error::from(error),
        })
}

/// Returns names of all notes for a given `state`.
///
/// Ignores files if their name starts with a dot.
/// Only lists files, directories are no notes.
///
/// `Config` is used to retrieve root directory.
///
/// # Errors
///
/// * Forwards errors from [`std::fs::read_dir`] or other issues regarding e.g. permissions.
/// * If a note name could not be converted to a `String`, because it's not valid UTF-8.
pub fn list_notes(config: &Config, state: NoteState) -> Result<Vec<String>> {
    let dir_path = dir_path(config, state);
    let mut files = Vec::new();
    let dir_entries = fs::read_dir(dir_path)?;
    for entry in dir_entries {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let file_name = entry
            .file_name()
            .into_string()
            .map_err(Error::FileNameNoUTF8)?;
        if !file_name.starts_with('.') {
            files.push(file_name);
        }
    }
    Ok(files)
}
