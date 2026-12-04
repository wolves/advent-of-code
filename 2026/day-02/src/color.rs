#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = miette::Report;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(miette::miette!("unknown color: {c}")),
        }
    }
}

const PATTERN_LEN: i32 = 6;

// Shifted by 1 so that moving to the same color gives 6 instead of 0.
pub(crate) fn distance(from: Color, to: Color) -> i32 {
    let diff = to as i32 - from as i32;
    (diff - 1).rem_euclid(PATTERN_LEN) + 1
}

pub(crate) fn parse_program(
    input: &str,
) -> miette::Result<Vec<Color>> {
    let program = input.trim();

    program.chars().map(Color::try_from).collect()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(Color::Red, Color::Orange, 1)]
    #[case(Color::Orange, Color::Blue, 3)]
    #[case(Color::Blue, Color::Blue, 6)]
    #[case(Color::Blue, Color::Violet, 1)]
    #[case(Color::Violet, Color::Blue, 5)]
    fn test_distance(
        #[case] from: Color,
        #[case] to: Color,
        #[case] expected: i32,
    ) {
        assert_eq!(expected, distance(from, to))
    }

    #[rstest]
    #[case('r', Color::Red)]
    #[case('o', Color::Orange)]
    #[case('y', Color::Yellow)]
    #[case('g', Color::Green)]
    #[case('b', Color::Blue)]
    #[case('v', Color::Violet)]
    fn test_char_to_color(
        #[case] c: char,
        #[case] expected: Color,
    ) -> miette::Result<()> {
        assert_eq!(expected, Color::try_from(c)?);
        Ok(())
    }

    #[test]
    fn test_invalid_char_to_color() {
        let result = Color::try_from('x');
        assert!(result.is_err());
    }
}
