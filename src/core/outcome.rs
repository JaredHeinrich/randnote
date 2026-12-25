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

    /// Messages to display, empty messages are skipped.
    pub fn messages(&self) -> impl Iterator<Item = &Message> {
        self.messages.iter().filter(|message| !message.is_empty())
    }

    /// All collected errors.
    #[must_use]
    pub fn errors(&self) -> &[Error] {
        &self.errors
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_outcome() {
        let outcome = Outcome::new();
        assert_eq!(outcome.messages().count(), 0);
        assert!(outcome.errors().is_empty());
        assert!(!outcome.has_errors());
    }

    #[test]
    fn test_skip_empty_messages() {
        let mut outcome = Outcome::from(Message::Notebook(vec!["note".to_owned()]));
        outcome.push_message(Message::Notebook(Vec::new()));
        outcome.push_message(Message::ConfigValues(Vec::new()));
        assert_eq!(outcome.messages().count(), 1);
    }

    #[test]
    fn test_separate_messages_and_errors() {
        let mut outcome = Outcome::from(Message::Notebook(vec!["note_a".to_owned()]));
        outcome.push_error(Error::NotFound("note_b".to_owned()));
        assert_eq!(outcome.messages().count(), 1);
        assert_eq!(outcome.errors.len(), 1);
        assert!(outcome.has_errors());
    }
}
