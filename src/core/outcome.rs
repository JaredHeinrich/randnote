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

    /// Whether there is nothing to display, i.e. no errors and only empty messages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty() && self.messages.iter().all(Message::is_empty)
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
        for message in self.messages.iter().filter(|m| !m.is_empty()) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_outcome() {
        assert!(Outcome::new().is_empty());
    }

    #[test]
    fn test_outcome_with_empty_messages() {
        let mut outcome = Outcome::from(Message::Notebook(Vec::new()));
        outcome.push_message(Message::ConfigValues(Vec::new()));
        assert!(outcome.is_empty());
        assert_eq!(outcome.to_string(), "");
    }

    #[test]
    fn test_outcome_with_message() {
        let outcome = Outcome::from(Message::Notebook(vec!["note".to_owned()]));
        assert!(!outcome.is_empty());
    }

    #[test]
    fn test_outcome_with_error() {
        let mut outcome = Outcome::new();
        outcome.push_error(Error::NotFound("note".to_owned()));
        assert!(!outcome.is_empty());
    }

    #[test]
    fn test_skip_empty_messages_in_display() {
        let mut outcome = Outcome::from(Message::Notebook(vec!["a".to_owned()]));
        outcome.push_message(Message::Archive(Vec::new()));
        outcome.push_error(Error::NotFound("b".to_owned()));
        assert_eq!(outcome.to_string(), "a\nNo note named \"b\" exists.");
    }
}
