use std::fmt::{Display, Write};
use tracing::{instrument, warn};
use ratatui::layout::Rect;

#[instrument(level = "warn", name = "percent_string_function", fields(percentage = %percentage))]
pub fn percent_string<T: Display>(percentage: T) -> String { // * See this <T: Display> just learn about it! It's a game changer
// * This can take any NUMBER type, and return an string, 
// * Gone are the days of an function for each type!
// * I gotta check on my map crate.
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

pub fn get_square(area: &Rect) -> Rect {
    return area.to_owned();
}

