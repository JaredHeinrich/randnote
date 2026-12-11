use std::{fmt::Display, path::PathBuf};

#[derive(Debug)]
pub enum Message {
    Notebook(Vec<String>),
    Archive(Vec<String>),
    CreatedNotes(Vec<String>),
    DeletedNotes(Vec<String>),
    CompletionScript(String),
    ConfigValues(Vec<(String, String)>),
    GeneratedConfig(PathBuf),
    Renamed((String, String)),
    ArchivedNotes(Vec<String>),
    RestoredNote((String, String)),
    RestoredAndReplacedNote((String, String)),
    Empty,
}

impl Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CreatedNotes(names) => write!(f, "Created notes: {}", names.join(", ")),
            Self::DeletedNotes(names) => write!(f, "Deleted notes: {}", names.join(", ")),
            Self::ArchivedNotes(archived_names) => {
                write!(f, "Archived notes: {}", archived_names.join(", "))
            }
            Self::Notebook(notes) | Self::Archive(notes) => {
                let mut notes = notes.iter();
                if let Some(first) = notes.next() {
                    write!(f, "{first}")?;
                    for name in notes {
                        write!(f, "\n{name}")?;
                    }
                }
                Ok(())
            }
            Self::CompletionScript(script) => write!(f, "{script}"),
            Self::ConfigValues(config_values) => {
                let name_col_width = config_values
                    .iter()
                    .map(|(n, _)| n.len())
                    .max()
                    .unwrap_or(0);
                let mut config_values = config_values.iter();
                if let Some((name, value)) = config_values.next() {
                    write!(f, "{name:<name_col_width$} : {value}")?;
                    for (name, value) in config_values {
                        write!(f, "\n{name:<name_col_width$} : {value}")?;
                    }
                }
                Ok(())
            }
            Self::GeneratedConfig(path) => write!(f, "Generated config file {}", path.display()),
            Self::Renamed((original, new)) => write!(f, "Renamed note {original} to {new}"),
            Self::RestoredNote((archived, new)) => write!(f, "Restored note {archived} to {new}"),
            Self::RestoredAndReplacedNote((archived, new)) => {
                write!(f, "Restored note {archived} and replaced {new}")
            }
            Self::Empty => Ok(()),
        }
    }
}
