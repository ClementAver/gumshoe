use crate::{Error, Message};

impl<'a> WithJsonContext<'a> for serde_json::Error {
    fn context(self, json: &str) -> Error<Message> {
        // line and column return 0 when the error didn't come from parsing input text
        if self.line() == 0 {
            return Error::from(Message::new(self.to_string()));
        }
        let corpus_delicti = json
            .lines()
            .nth(self.line() - 1)
            .unwrap_or("failed to get the line");
        Error::from(Message::new(format!(
            "{}\n{}\n{:>width$}",
            self,
            corpus_delicti,
            "^",
            width = self.column()
        )))
    }
}

#[allow(unused)]
pub trait WithJsonContext<'a> {
    fn context(self, json: &str) -> Error<Message>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use serde_json::json;

    #[allow(unused)]
    #[derive(Debug, Deserialize)]
    struct Factice {
        message: String,
        fails: String,
    }

    #[test]
    fn test_serde_error_err() {
        let json = json!({
            "message": "Hello, World!",
            "fails": 0
        });
        let input: &str = &serde_json::to_string_pretty(&json.clone()).unwrap();
        let error: Result<Factice, Error<Message>> =
            serde_json::from_str(input).map_err(|err| err.context(input));
        println!("{}", error.unwrap_err());
    }
}
