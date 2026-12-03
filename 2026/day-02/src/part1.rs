use std::iter::once;

use itertools::Itertools;

use crate::color::{Color, distance};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let program = input.trim();

    let colors: Vec<Color> = program
        .chars()
        .map(Color::try_from)
        .collect::<Result<_, _>>()?;

    let result = once(Color::Red)
        .chain(colors)
        .tuple_windows()
        .map(|(from, to)| distance(from, to))
        .sum::<i32>();

    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    #[case("obbvb", "16")]
    #[case("obbvb\n", "16")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
