#[macro_export]
macro_rules! error {
   ($message:literal) => {
        $crate::Error::static_message($message)
    };
   ($($arg:tt)*) => {
        $crate::Error::message(format!($($arg)*))
    }
}

#[macro_export]
macro_rules! bail {
   ($message:literal) => {
        return Err($crate::Error::static_message($message))
    };
   ($($arg:tt)*) => {
        return Err($crate::Error::message(format!($($arg)*)))
    }
}

#[cfg(test)]
mod tests {
    use crate::Result;

    #[test]
    fn test_error_macro() {
        let result = error!("This is heresy!");
        assert!(result.to_string().starts_with("This is heresy!"));

        let result = error!("This is {}!", "heresy");
        assert!(result.to_string().starts_with("This is heresy!"));
    }

    #[test]
    fn test_bail_macro() {
        let result = bail_static();
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("This is heresy!")
        );

        let result = bail_formatted();
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("This is heresy!")
        );
    }

    #[test]
    fn test_bail_returns_early() {
        assert!(bail_returns_early(true).is_err());
        assert!(bail_returns_early(false).is_ok());
    }

    fn bail_static() -> Result<()> {
        bail!("This is heresy!");
    }

    fn bail_formatted() -> Result<()> {
        bail!("This is {}!", "heresy");
    }

    fn bail_returns_early(should_bail: bool) -> Result<()> {
        if should_bail {
            bail!("early return");
        }
        Ok(())
    }

}
