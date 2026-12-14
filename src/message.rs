use std::borrow::Cow;
use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct Message(pub(crate) Cow<'static, str>);

impl Message {
    pub(crate) fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Self(text.into())
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Error for Message {}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn test_message_new() {
        println!("{}", Message::new("This is heresy!"))
    }
}