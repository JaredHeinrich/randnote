use std::fs;
use std::fs::File;
use std::path::Path;
use std::path::PathBuf;

use crate::config::Config;
use crate::core::error::Result;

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
pub(crate) fn notebook_path(config: &Config) -> PathBuf {
    let mut notebook_dir = config.root_dir.clone();
    notebook_dir.push(NOTEBOOK_DIR_NAME);
    notebook_dir
}

/// Get path to the archive directory, where archived notes are stored.
pub(crate) fn archive_path(config: &Config) -> PathBuf {
    let mut archive_dir = config.root_dir.clone();
    archive_dir.push(ARCHIVE_DIR_NAME);
    archive_dir
}

/// Get the path for the directory for notes of specific `state`.
pub(crate) fn dir_path(config: &Config, state: NoteState) -> PathBuf {
    match state {
        NoteState::Active => notebook_path(config),
        NoteState::Archived => archive_path(config),
    }
}

/// Get the path of a note with specific `name` and `state`.
pub(crate) fn note_path(config: &Config, name: &str, state: NoteState) -> PathBuf {
    let mut path = dir_path(config, state);
    path.push(name);
    path
}

/// Get the path of an active note with specific `name`.
pub(crate) fn active_note_path(config: &Config, name: &str) -> PathBuf {
    let mut path = notebook_path(config);
    path.push(name);
    path
}

/// Get the path of an archived note with specific `name`.
pub(crate) fn archived_note_path(config: &Config, name: &str) -> PathBuf {
    let mut path = archive_path(config);
    path.push(name);
    path
}

pub struct Note(PathBuf);

impl Note {
    pub fn new(config: &Config, name: &str, state: NoteState) -> Self {
        Self(note_path(config, name, state))
    }

    pub fn active(config: &Config, name: &str) -> Self {
        Self(active_note_path(config, name))
    }

    pub fn archived(config: &Config, name: &str) -> Self {
        Self(archived_note_path(config, name))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn create(&self) -> Result<()> {
        let _ = File::create_new(self.path())?;
        Ok(())
    }

    pub fn exists(&self) -> Result<bool> {
        Ok(fs::exists(&self.path())? && self.path().is_file())
    }


}
