use std::collections::HashMap;

use itertools::Itertools;

use crate::color::{Color, distance, parse_program};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let colors = parse_program(input)?;

    let mut piles = colors.into_iter().counts();

    let mut current = Color::Red;
    let mut result = 0;
    while let Some(color) = farthest(&piles, current) {
        result += distance(current, color);
        *piles.entry(color).or_default() -= 1;
        current = color;
    }

    Ok(result.to_string())
}

fn farthest(
    piles: &HashMap<Color, usize>,
    current: Color,
) -> Option<Color> {
    piles
        .iter()
        .filter(|&(_, &count)| count > 0)
        .map(|(&color, _)| color)
        .max_by_key(|&color| distance(current, color))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    #[case("roygbvroygbvroygbv\n", "103")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
