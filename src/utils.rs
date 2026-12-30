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
    // * let's begin by compensating height by multiplying it by two
    let visual_height = area.height.saturating_mul(2);
    let square_side_cols = visual_height.min(area.width); // * picks the smallest dimension.

    let width = square_side_cols;
    let height = square_side_cols / 2;


    return Rect::new(0,0, width, height);

}



#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use rstest_reuse::{apply, template};
    use ratatui::layout::Rect;

    #[template]
    #[rstest]
    #[case::ten_by_ten(Rect::new(0, 0, 10, 10))]
    #[case::ten_by_twenty(Rect::new(0, 0, 10, 20))]
    #[case::ten_by_thirty(Rect::new(0, 0, 10, 30))]
    #[case::twenty_by_ten(Rect::new(0, 0, 20, 10))]
    #[case::twenty_by_twenty(Rect::new(0, 0, 20, 20))]
    #[case::twenty_by_thirty(Rect::new(0, 0, 20, 30))]
    #[case::thirty_by_ten(Rect::new(0, 0, 30, 10))]
    #[case::thirty_by_twenty(Rect::new(0, 0, 30, 20))]
    #[case::thirty_by_thirty(Rect::new(0, 0, 30, 30))]
    fn square_cases(#[case] area: Rect) {}

    #[apply(square_cases)]    
    fn width_fits(area: Rect) {
        let square = get_square(&area);
        let square_width = square.width;
        let area_width = area.width;

        assert!(square_width <= area_width, "Square width too big! Square:{square_width:?} <= Area:{area_width:?}")
    }

    #[apply(square_cases)]
    fn height_fits(area: Rect) {
        let square = get_square(&area);
        let square_height = square.height;
        let area_height = area.height;

        assert!(square_height <= area_height, "Square width too big! Square:{square_height:?} <= Area:{area_height:?}")

    }

    #[apply(square_cases)]
    fn is_visual_square(area: Rect) {
        let square = get_square(&area);

        let square_height_compensated = square.height * 2; // * The terminal character's height is roughly twice it's width
        // * so it should look like width = 2 * height


        let square_height = square.height;
        let square_width = square.width;

        assert!(square_height_compensated.abs_diff(square.width) <= 1, "Square is not a square! \n Expected (WxH): 2 * Height x Height square. \n Found {square_height:?}x{square_width:?} rectangle")
    }

}