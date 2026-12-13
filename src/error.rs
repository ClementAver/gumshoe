use crate::message::Message;
#[cfg(feature = "tracing")]
use crate::tracing::alert;
use backtrace::Backtrace;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug)]
pub struct Error<T: std::error::Error> {
    inner: T,
    backtrace: Backtrace,
}

impl<T: std::error::Error> Display for Error<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n{:?}", self.inner, self.backtrace)
    }
}

impl<T: std::error::Error> From<T> for Error<T> {
    fn from(error: T) -> Self {
        let error = Self {
            inner: error,
            backtrace: Backtrace::new(),
        };
        #[cfg(feature = "tracing")]
        alert(&error.to_string());
        error
    }
}

impl Error<Message> {
    pub fn message(text: impl Into<String>) -> Self {
        let error = Self {
            inner: Message::new(text),
            backtrace: Backtrace::new(),
        };
        #[cfg(feature = "tracing")]
        alert(&error.to_string());
        error
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn test_error_message() {
        println!("{}", Error::message("This is heresy!"));
    }
}
