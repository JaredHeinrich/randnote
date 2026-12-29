pub mod error;
pub mod outcome;
pub mod util;

use std::fs;
use std::fs::File;

use chrono::Local;
use std::convert::Into;

use crate::cli;
use crate::config;
use crate::config::get_values_from_file;
use crate::config::Config;
use crate::core::error::Error;
use crate::core::error::Result;
use crate::core::outcome::Outcome;
use crate::core::util::active_note_path;
use crate::core::util::archived_note_path;
use crate::core::util::check_dir_structure;
use crate::core::util::list_notes;
use crate::core::util::open_path;
use crate::core::util::NoteState;
use crate::message::Message;

/// Trait used to extend the functionality of [`Result`].
trait ResultExt<T> {
    /// Maps the [`Result`] using [`Into::into`].
    #[allow(clippy::missing_errors_doc)]
    fn map_into<U: From<T>>(self) -> Result<U>;
}

impl<T> ResultExt<T> for Result<T> {
    fn map_into<U: From<T>>(self) -> Result<U> {
        self.map(Into::into)
    }
}

/// Runs `operation` for every note name, collecting errors into `outcome`.
///
/// Any [`Message`] the operation returns is recorded in `outcome`.
fn run_per_name<I, F>(names: I, outcome: &mut Outcome, mut operation: F)
where
    I: IntoIterator<Item = String>,
    F: FnMut(String) -> Result<Option<Message>>,
{
    for name in names {
        match operation(name) {
            Ok(None) => (),
            Ok(Some(message)) => outcome.push_message(message),
            Err(error) => outcome.push_error(error),
        }
    }
}

#[allow(clippy::needless_pass_by_value)]
fn handle_new(config: &Config, args: cli::NewArgs) -> Outcome {
    let mut outcome = Outcome::new();
    run_per_name(args.names, &mut outcome, |name| {
        let path = active_note_path(config, &name)?;
        if fs::exists(&path)? {
            return Err(Error::AlreadyExists(name));
        }
        let _ = File::create_new(&path)?;
        Ok(None)
    });
    outcome
}

#[allow(clippy::needless_pass_by_value)]
fn handle_remove(config: &Config, args: cli::RemoveArgs) -> Outcome {
    let mut outcome = Outcome::new();
    run_per_name(args.names, &mut outcome, |name| {
        let path = active_note_path(config, &name)?;
        if !fs::exists(&path)? {
            return Err(Error::NotFound(name));
        }
        fs::remove_file(&path)?;
        Ok(None)
    });
    outcome
}

fn handle_list(config: &Config) -> Result<Message> {
    let notes = list_notes(config, NoteState::Active)?;
    Ok(Message::Notebook(notes))
}

fn handle_open(config: &Config, args: cli::OpenArgs) -> Result<()> {
    let path = active_note_path(config, &args.name)?;
    if !fs::exists(&path)? {
        if !args.new {
            return Err(Error::NotFound(args.name));
        }
        let _ = File::create_new(&path)?;
    }
    let editor = args.editor.as_ref().unwrap_or(&config.editor);
    open_path(editor, &path)?;
    Ok(())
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
    let path = active_note_path(config, &name)?;
    let new_name = args.new_name;
    let new_path = active_note_path(config, &new_name)?;
    if !fs::exists(&path)? {
        return Err(Error::NotFound(name));
    }
    if fs::exists(&new_path)? && !args.force {
        return Err(Error::RenameAlreadyExists(new_name));
    }
    fs::rename(&path, &new_path)?;
    Ok(Message::Renamed {
        original: name,
        new: new_name,
    })
}

fn handle_archive_save(config: &Config, args: cli::ArchiveSaveArgs) -> Outcome {
    let time_stamp = Local::now().format("%d-%m-%Y-%H:%M:%S").to_string();
    let mut outcome = Outcome::new();
    run_per_name(args.names, &mut outcome, |name| {
        let active_path = active_note_path(config, name.as_str())?;
        if !fs::exists(&active_path)? {
            return Err(Error::NotFound(name));
        }
        let archived_name = format!("{name}_{time_stamp}");
        let archived_path = archived_note_path(config, &archived_name)?;
        if fs::exists(&archived_path)? {
            return Err(Error::ArchiveAlreadyExists(archived_name));
        }
        fs::rename(&active_path, &archived_path)?;
        Ok(Some(Message::Archived {
            original: name,
            archived: archived_name,
        }))
    });
    outcome
}

fn handle_archive_list(config: &Config) -> Result<Message> {
    let archived_notes = list_notes(config, NoteState::Archived)?;
    Ok(Message::Archive(archived_notes))
}

fn handle_archive_open(config: &Config, args: cli::ArchiveOpenArgs) -> Result<()> {
    let path = archived_note_path(config, &args.name)?;
    if !fs::exists(&path)? {
        return Err(Error::NotFound(args.name));
    }
    let editor = args.editor.as_ref().unwrap_or(&config.editor);
    open_path(editor, &path)?;
    Ok(())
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
    let archived_path = archived_note_path(config, &archive_name)?;
    if !fs::exists(&archived_path)? {
        return Err(Error::NotFound(archive_name));
    }
    let path = active_note_path(config, new_name.as_str())?;
    let name_taken = fs::exists(&path)?;
    if name_taken && !args.force {
        return Err(Error::RestoreAlreadyExists(new_name));
    }
    fs::copy(&archived_path, &path)?;
    if name_taken {
        Ok(Message::RestoredAndReplaced {
            archived: archive_name,
            new: new_name,
        })
    } else {
        Ok(Message::Restored {
            archived: archive_name,
            restored: new_name,
        })
    }
}

fn handle_archive_remove(config: &Config, args: cli::ArchiveRemoveArgs) -> Outcome {
    let mut outcome = Outcome::new();
    run_per_name(args.names, &mut outcome, |name| {
        let path = archived_note_path(config, name.as_str())?;
        if !fs::exists(&path)? {
            return Err(Error::NotFound(name));
        }
        fs::remove_file(&path)?;
        Ok(None)
    });
    outcome
}

fn handle_archive(config: &Config, args: cli::ArchiveArgs) -> Result<Outcome> {
    match args.subcommand {
        cli::ArchiveSubcommand::Save(args) => Ok(handle_archive_save(config, args)),
        cli::ArchiveSubcommand::List => handle_archive_list(config).map_into(),
        cli::ArchiveSubcommand::Open(args) => handle_archive_open(config, args).map_into(),
        cli::ArchiveSubcommand::Restore(args) => handle_archive_restore(config, args).map_into(),
        cli::ArchiveSubcommand::Remove(args) => Ok(handle_archive_remove(config, args)),
    }
}

/// Load the config and create missing note directories.
fn load_config() -> Result<Config> {
    let config = Config::build()?;
    check_dir_structure(&config)?;
    Ok(config)
}

/// Handle a specific command received from the command line.
///
/// # Arguments
///
/// * `command` - cli command to execute
///
/// # Errors
///
/// Forwards critical errors from handlers for specific subcommands. Non-critical
/// per-note errors are collected in the returned [`Outcome`].
pub fn handle_command(command: cli::Cli) -> Result<Outcome> {
    match command.subcommand {
        // These have to work with an invalid config file, so they must not load the config.
        cli::Command::Completions(args) => Ok(handle_completions(args).into()),
        cli::Command::Config(args) => handle_config(args).map_into(),

        cli::Command::New(args) => Ok(handle_new(&load_config()?, args)),
        cli::Command::Open(args) => handle_open(&load_config()?, args).map_into(),
        cli::Command::Remove(args) => Ok(handle_remove(&load_config()?, args)),
        cli::Command::List => handle_list(&load_config()?).map_into(),
        cli::Command::Rename(args) => handle_rename(&load_config()?, args).map_into(),
        cli::Command::Archive(args) => handle_archive(&load_config()?, args),
    }
}
