use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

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
/// * [`open_file`] fails.
pub fn open_note(config: &Config, name: String, state: NoteState) -> Result<()> {
    let path = note_path(config, name.as_str(), state);
    match path_kind(&path)? {
        PathKind::Missing => return Err(Error::NotFound(name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
        PathKind::File => {}
    }
    open_file(&config.editor, &path)?;
    Ok(())
}

/// Check if a given command is installed on the system.
///
/// Uses `which` to check if the given command can be executed.
/// Returns `Ok(true)` if command is installed, `Ok(false)` if it is not and `Err(_)` if
/// installation can neither be confirmed or denied.
///
/// # Arguments
///
/// * `command_name` - command for which to check installation
///
/// # Errors
///
/// * `which` could not be executed, installation of given command could not be verified
fn check_installed(command_name: &str) -> Result<bool> {
    // TODO is which really the best way to check if a command is installed?
    let check_command = "which";
    let status = std::process::Command::new(check_command)
        .arg(command_name)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| Error::CommandNotInstalled(check_command.to_owned()))?
        .code()
        .unwrap_or(1);
    Ok(status == 0)
}

/// Open file at `path` using given editor command.
///
/// # Arguments
///
/// * `editor_command` - command used to open file
/// * `path` - path file to open
///
/// # Errors
///
/// * `editor_command` is not installed
/// * `path` does not point to a file
/// * `path` does not have a parent directory
/// * `path` is no valid UTF-8
/// * execution of the command fails for other reason
pub fn open_file(editor_command: &str, path: &Path) -> Result<()> {
    if !check_installed(editor_command)? {
        return Err(Error::CommandNotInstalled(editor_command.to_owned()));
    }
    if !path.is_file() {
        return Err(Error::NotAFile(path.to_path_buf()));
    }
    let mut command = Command::new(editor_command);
    // TODO try to replace with command.current_dir()
    if editor_command == "nvim" {
        let parent_path = path.parent().ok_or(Error::NoParentDirectory)?;
        let parent_path = parent_path
            .to_str()
            .ok_or(Error::PathNoUTF8(parent_path.to_path_buf()))?;
        command.arg("-c").arg(format!("cd {parent_path}"));
    }
    command
        .arg(path.as_os_str())
        .status()
        .map(|_| ())
        .map_err(Into::into)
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
