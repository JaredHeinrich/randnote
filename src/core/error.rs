use std::{ffi::OsString, io, path::PathBuf};

use thiserror::Error;

use crate::config;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("A note named \"{0}\" already exists.")]
    AlreadyExists(String),

    #[error("No note named \"{0}\" exists.")]
    NotFound(String),

    #[error(
        "A config file already exists {}.\
        \nTo overwrite it with the default use `--force`.",
        .0.display()
    )]
    ConfigAlreadyExists(PathBuf),

    #[error(
        "A note named \"{0}\" already exists.\
        \nTo overwrite it use `--force`."
    )]
    RenameAlreadyExists(String),

    #[error(
        "Can't restore note, because a note named \"{0}\" already exists.\
        \nUse `--new-name` to change the name of the restored note.\
        \nUse `--force` to replace the existing note.\
        \nOr remove/archive the existing note manually."
    )]
    RestoreAlreadyExists(String),

    #[error("Archiving failed, because file \"{0}\" already exists.")]
    ArchiveAlreadyExists(String),

    #[error("\"{0}\" exists but is a directory, you should remove it manually.")]
    ExistsButDirectory(PathBuf),

    #[error("File name {0:?} is no valid UTF-8.")]
    FileNameNoUTF8(OsString),

    #[error("Path {0:?} is no valid UTF-8.")]
    PathNoUTF8(PathBuf),

    #[error("Note path has no parent directory.")]
    NoParentDirectory,

    #[error("\"{0:?}\" is not a file.")]
    NotAFile(PathBuf),

    #[error("The command \"{0}\" is not installed.")]
    CommandNotInstalled(String),

    #[error("{0}")]
    ConfigError(#[from] config::Error),

    #[error("System io Error: {0}")]
    IoError(#[from] io::Error),
}
