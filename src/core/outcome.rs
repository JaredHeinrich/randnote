use std::fmt::Display;

use crate::core::error::Error;
use crate::message::Message;

/// Result of handling a command.
///
/// Collects messages to the user and non-critical error that occurred while handling the command.
#[derive(Debug, Default)]
pub struct Outcome {
    messages: Vec<Message>,
    errors: Vec<Error>,
}

impl Outcome {
    /// Create an empty outcome.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a message.
    pub fn push_message(&mut self, message: Message) {
        self.messages.push(message);
    }

    /// Record an error.
    pub fn push_error(&mut self, error: Error) {
        self.errors.push(error);
    }

    /// Whether any errors were collected.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

impl From<Message> for Outcome {
    fn from(message: Message) -> Self {
        Self {
            messages: vec![message],
            errors: Vec::new(),
        }
    }
}

impl From<()> for Outcome {
    fn from((): ()) -> Self {
        Self {
            messages: Vec::new(),
            errors: Vec::new(),
        }
    }
}

impl Display for Outcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut first = true;
        for message in &self.messages {
            if !first {
                writeln!(f)?;
            }
            write!(f, "{message}")?;
            first = false;
        }
        for error in &self.errors {
            if !first {
                writeln!(f)?;
            }
            write!(f, "{error}")?;
            first = false;
        }
        Ok(())
    }
}
