pub fn alert(text: &str) {
    if cfg!(feature = "trace_level") {
        tracing::trace!("{}", text);
    } else if cfg!(feature = "debug_level") {
        tracing::debug!("{}", text);
    } else if cfg!(feature = "info_level") {
        tracing::info!("{}", text);
    } else if cfg!(feature = "warn_level") {
        tracing::warn!("{}", text);
    } else if cfg!(feature = "error_level") {
        tracing::error!("{}", text);
    } else {
        tracing::warn!("{}", text);
    }
}

#[cfg(test)]
mod tests {
    use crate::Error;

    #[test]
    fn test_alert() {
        tracing_subscriber::fmt::init();

        let _ = Error::static_message("This is heresy!");
    }
}
