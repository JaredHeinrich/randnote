use std::fmt::Display;
use std::path::PathBuf;

#[derive(Debug)]
pub enum Message {
    Notebook(Vec<String>),
    Archive(Vec<String>),
    CompletionScript(String),
    ConfigValues(Vec<(String, String)>),
    GeneratedConfig(PathBuf),
    Renamed { original: String, new: String },
    Archived { original: String, archived: String },
    Restored { archived: String, restored: String },
    RestoredAndReplaced { archived: String, new: String },
}

impl Message {
    /// Whether the message has no content to display.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Notebook(notes) | Self::Archive(notes) => notes.is_empty(),
            Self::ConfigValues(config_values) => config_values.is_empty(),
            Self::CompletionScript(script) => script.is_empty(),
            Self::GeneratedConfig(_)
            | Self::Renamed { .. }
            | Self::Archived { .. }
            | Self::Restored { .. }
            | Self::RestoredAndReplaced { .. } => false,
        }
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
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
            Self::Renamed { original, new } => write!(f, "Renamed note {original} to {new}"),
            Self::Archived { original, archived } => {
                write!(f, "Archived note {original} to {archived}")
            }
            Self::Restored { archived, restored } => {
                write!(f, "Restored note {archived} to {restored}")
            }
            Self::RestoredAndReplaced { archived, new } => {
                write!(f, "Restored note {archived} and replaced {new}")
            }
        }
    }
}
