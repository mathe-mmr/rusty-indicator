use std::fmt::Write;
use tracing::{instrument, warn};

#[instrument(level = "warn", name = "percent_string_function")]
pub fn percent_string(percentage: f64) -> String {
    let mut percent_string = String::new();
    match write!(&mut percent_string, "{}%", percentage) {
        Ok(()) => return percent_string,
        Err(e) => {
            warn!("Error writing percent string: {}. Returning fallback string", e);
            let fallback_string = String::from("??%");
            return fallback_string
        }
    };
}