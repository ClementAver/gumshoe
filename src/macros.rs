#[macro_export]
macro_rules! snap {
   ($message:literal) => {
        $crate::Error::static_message($message)
    };
   ($($arg:tt)*) => {
        $crate::Error::message(format!($($arg)*))
    }
}

#[macro_export]
macro_rules! stakeout {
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
    fn test_snap_macro() {
        let result = snap!("error message");
        assert!(result.to_string().starts_with("error message"));

        let result = snap!("error {}", "message");
        assert!(result.to_string().starts_with("error message"));
    }

    #[test]
    fn test_stakeout_macro() {
        let result = stakeout_static();
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("error message")
        );

        let result = stakeout_formatted();
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("error message")
        );
    }

    #[test]
    fn test_stakeout_returns_early() {
        assert!(stakeout_returns_early(true).is_err());
        assert!(stakeout_returns_early(false).is_ok());
    }

    fn stakeout_static() -> Result<()> {
        stakeout!("error message");
    }

    fn stakeout_formatted() -> Result<()> {
        stakeout!("error {}", "message");
    }

    fn stakeout_returns_early(should_stakeout: bool) -> Result<()> {
        if should_stakeout {
            stakeout!("early return");
        }
        Ok(())
    }
}
