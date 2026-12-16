use std::fmt::Write;

pub fn percent_string(percentage: f64) -> String {
    let mut percent_string = String::new();
    match write!(&mut percent_string, "{}%", percentage) {
        Ok(()) => return percent_string,
        Err(e) => {
            let fallback_string = String::from("??%");
            return fallback_string
        }
    };
}