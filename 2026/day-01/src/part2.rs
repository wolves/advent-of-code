use itertools::Itertools;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let result: u64 = input
        .lines()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(s, _)| s.parse::<u64>().unwrap())
        .product();
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        // todo!("haven't built test yet");
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("193050", process(input)?);
        Ok(())
    }
}
