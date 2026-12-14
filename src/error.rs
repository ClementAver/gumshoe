use crate::message::Message;
#[cfg(feature = "tracing")]
use crate::tracing::alert;
#[cfg(feature = "backtrace")]
use backtrace::Backtrace;
use std::fmt::{Debug, Display, Formatter};

#[derive(Debug)]
pub struct Error {
    inner: Box<dyn std::error::Error + 'static>,
    #[cfg(feature = "backtrace")]
    backtrace: Backtrace,
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        #[cfg(not(feature = "backtrace"))]
        {
            write!(f, "{}", self.inner)
        }
        #[cfg(feature = "backtrace")]
        {
            write!(f, "{}\n{:?}", self.inner, self.backtrace)
        }
    }
}

impl<T: std::error::Error + 'static> From<T> for Error {
    fn from(error: T) -> Self {
        let error = Self {
            inner: Box::new(error),
            #[cfg(feature = "backtrace")]
            backtrace: Backtrace::new(),
        };
        #[cfg(feature = "tracing")]
        alert(&error.to_string());
        error
    }
}

impl Error {
    pub fn static_message(text: &'static str) -> Self {
        let error = Self {
            inner: Box::new(Message::new(text)),
            #[cfg(feature = "backtrace")]
            backtrace: Backtrace::new(),
        };
        #[cfg(feature = "tracing")]
        alert(&error.to_string());
        error
    }

    pub fn message(text: String) -> Self {
        let error = Self {
            inner: Box::new(Message::new(text)),
            #[cfg(feature = "backtrace")]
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

    #[test]
    fn test_error_message() {
        println!("{}", Error::message("This is heresy!".to_owned()));
    }

    #[test]
    fn test_error_static_message() {
        println!("{}", Error::static_message("This is heresy!"));
    }
}
