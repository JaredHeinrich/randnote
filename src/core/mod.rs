pub mod error;
pub mod util;

use std::fs::{self, File};

use chrono::Local;

use crate::config::{get_values_from_file, Config};
use crate::core::error::Error;
use crate::core::error::Result;
use crate::core::util::{
    active_note_path, archived_note_path, check_dir_structure, list_notes, open_note, path_kind,
    NoteState, PathKind,
};
use crate::message::Message;
use crate::{cli, config};

#[allow(clippy::needless_pass_by_value)]
fn handle_new(config: &Config, args: cli::NewArgs) -> Result<Message> {
    for name in &args.names {
        let path = active_note_path(config, name);
        match path_kind(&path)? {
            PathKind::File => return Err(Error::AlreadyExists(name.clone())),
            PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
            PathKind::Missing => {}
        }
        let _ = File::create_new(&path)?;
    }
    Ok(Message::CreatedNotes(args.names))
}

#[allow(clippy::needless_pass_by_value)]
fn handle_remove(config: &Config, args: cli::RemoveArgs) -> Result<Message> {
    for name in &args.names {
        let path = active_note_path(config, name);
        match path_kind(&path)? {
            PathKind::Missing => return Err(Error::NotFound(name.clone())),
            PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
            PathKind::File => {}
        }
        fs::remove_file(&path)?;
    }
    Ok(Message::DeletedNotes(args.names))
}

fn handle_list(config: &Config) -> Result<Message> {
    let notes = list_notes(config, NoteState::Active)?;
    Ok(Message::Notebook(notes))
}

fn handle_open(config: &Config, args: cli::OpenArgs) -> Result<Message> {
    let mut config = config.clone();
    if let Some(editor) = args.editor {
        config.editor = editor;
    }
    let path = active_note_path(&config, &args.name);
    match path_kind(&path)? {
        PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
        PathKind::Missing if args.new => {
            File::create_new(&path)?;
        }
        PathKind::Missing | PathKind::File => {}
    }
    open_note(&config, args.name, NoteState::Active)?;
    Ok(Message::Empty)
}

#[allow(clippy::needless_pass_by_value)]
fn handle_completions(args: cli::CompletionArgs) -> Message {
    let script = match args.shell {
        cli::Shell::Zsh => include_str!("../../completions/_rn").to_owned(),
    };
    Message::CompletionScript(script)
}

fn handle_config(args: cli::ConfigArgs) -> Result<Message> {
    match args.subcommand {
        cli::ConfigSubcommand::Generate(args) => handle_config_generate(args),
        cli::ConfigSubcommand::Get(args) => handle_config_get(args),
        cli::ConfigSubcommand::List => handle_config_list(),
    }
}

#[allow(clippy::needless_pass_by_value)]
fn handle_config_generate(args: cli::ConfigGenerateArgs) -> Result<Message> {
    let config_file_path = config::config_file()?;
    let config_exists = fs::exists(&config_file_path)?;
    if config_exists && !args.force {
        return Err(Error::ConfigAlreadyExists(config_file_path));
    }
    let config = Config::default()?;
    let config_string = config.to_toml()?;
    let dir_path = config_file_path.parent().ok_or(Error::NoParentDirectory)?;
    fs::create_dir_all(dir_path)?;
    fs::write(&config_file_path, &config_string)?;
    Ok(Message::GeneratedConfig(config_file_path))
}

#[allow(clippy::needless_pass_by_value)]
fn handle_config_get(args: cli::ConfigGetArgs) -> Result<Message> {
    Ok(Message::ConfigValues(get_values_from_file(
        &args.value_names,
    )?))
}

fn handle_config_list() -> Result<Message> {
    Ok(Message::ConfigValues(get_values_from_file(
        &config::value_names::ALL,
    )?))
}

fn handle_rename(config: &Config, args: cli::RenameArgs) -> Result<Message> {
    let name = args.name;
    let path = active_note_path(config, &name);
    let new_name = args.new_name;
    let new_path = active_note_path(config, &new_name);
    match path_kind(&path)? {
        PathKind::Missing => return Err(Error::NotFound(name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
        PathKind::File => {}
    }
    match path_kind(&new_path)? {
        PathKind::File if !args.force => return Err(Error::RenameAlreadyExists(new_name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(new_path)),
        PathKind::Missing | PathKind::File => {}
    }
    fs::rename(&path, &new_path)?;
    Ok(Message::Renamed((name, new_name)))
}

fn handle_archive_save(config: &Config, args: cli::ArchiveSaveArgs) -> Result<Message> {
    let time_stamp = Local::now().format("%d-%m-%Y-%H:%M:%S").to_string();
    let mut archived_names = Vec::with_capacity(args.names.len());
    for name in args.names {
        let active_path = active_note_path(config, name.as_str());
        match path_kind(&active_path)? {
            PathKind::Missing => return Err(Error::NotFound(name)),
            PathKind::Directory => return Err(Error::ExistsButDirectory(active_path)),
            PathKind::File => {}
        }
        let archived_name = format!("{name}_{time_stamp}");
        let archived_path = archived_note_path(config, &archived_name);
        if fs::exists(&archived_path)? {
            return Err(Error::ArchiveAlreadyExists(archived_name));
        }
        fs::rename(&active_path, &archived_path)?;
        archived_names.push(archived_name);
    }
    Ok(Message::ArchivedNotes(archived_names))
}

fn handle_archive_list(config: &Config) -> Result<Message> {
    let archived_notes = list_notes(config, NoteState::Archived)?;
    Ok(Message::Archive(archived_notes))
}

fn handle_archive_open(config: &Config, args: cli::ArchiveOpenArgs) -> Result<Message> {
    let mut config = config.clone();
    if let Some(editor) = args.editor {
        config.editor = editor;
    }
    open_note(&config, args.name, NoteState::Archived)?;
    Ok(Message::Empty)
}

fn handle_archive_restore(config: &Config, args: cli::ArchiveRestoreArgs) -> Result<Message> {
    let new_name = args.new_name.unwrap_or_else(|| {
        match args.archive_name.rsplit_once('_') {
            Some((name, _time_stamp)) => name,
            None => args.archive_name.as_str(),
        }
        .to_owned()
    });
    let archive_name = args.archive_name;
    let archived_path = archived_note_path(config, &archive_name);
    match path_kind(&archived_path)? {
        PathKind::Missing => return Err(Error::NotFound(archive_name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(archived_path)),
        PathKind::File => {}
    }
    let path = active_note_path(config, new_name.as_str());
    let name_taken = match path_kind(&path)? {
        PathKind::File if !args.force => return Err(Error::RestoreAlreadyExists(new_name)),
        PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
        PathKind::File => true,
        PathKind::Missing => false,
    };
    fs::copy(&archived_path, &path)?;
    if name_taken {
        Ok(Message::RestoredAndReplacedNote((archive_name, new_name)))
    } else {
        Ok(Message::RestoredNote((archive_name, new_name)))
    }
}

fn handle_archive_remove(config: &Config, args: cli::ArchiveRemoveArgs) -> Result<Message> {
    for name in &args.names {
        let path = archived_note_path(config, name.as_str());
        match path_kind(&path)? {
            PathKind::Missing => return Err(Error::NotFound(name.clone())),
            PathKind::Directory => return Err(Error::ExistsButDirectory(path)),
            PathKind::File => {}
        }
        fs::remove_file(&path)?;
    }
    Ok(Message::DeletedNotes(args.names))
}

fn handle_archive(config: &Config, args: cli::ArchiveArgs) -> Result<Message> {
    match args.subcommand {
        cli::ArchiveSubcommand::Save(args) => handle_archive_save(config, args),
        cli::ArchiveSubcommand::List => handle_archive_list(config),
        cli::ArchiveSubcommand::Open(args) => handle_archive_open(config, args),
        cli::ArchiveSubcommand::Restore(args) => handle_archive_restore(config, args),
        cli::ArchiveSubcommand::Remove(args) => handle_archive_remove(config, args),
    }
}

/// Handle a specific command received from the command line.
///
/// # Arguments
///
/// * `config` - config used to execute the command.
/// * `command` - cli command to execute
///
/// # Errors
///
/// Forwards errors from handlers for specific subcommands.
pub fn handle_command(config: &Config, command: cli::Cli) -> Result<Message> {
    check_dir_structure(config)?;
    match command.subcommand {
        cli::Command::New(args) => handle_new(config, args),
        cli::Command::Open(args) => handle_open(config, args),
        cli::Command::Remove(args) => handle_remove(config, args),
        cli::Command::List => handle_list(config),
        cli::Command::Rename(args) => handle_rename(config, args),
        cli::Command::Completions(args) => Ok(handle_completions(args)),
        cli::Command::Config(args) => handle_config(args),
        cli::Command::Archive(args) => handle_archive(config, args),
    }
}
