use winnow::ModalResult;
use winnow::Parser;
use winnow::combinator::alt;
use winnow::token::literal;

pub fn word_number(input: &mut &str) -> ModalResult<u32> {
    alt((
        alt((
            literal("one").map(|_| 1_u32),
            literal("two").map(|_| 2_u32),
            literal("three").map(|_| 3_u32),
            literal("four").map(|_| 4_u32),
            literal("five").map(|_| 5_u32),
        )),
        alt((
            literal("six").map(|_| 6_u32),
            literal("seven").map(|_| 7_u32),
            literal("eight").map(|_| 8_u32),
            literal("nine").map(|_| 9_u32),
            literal("ten").map(|_| 10_u32),
        )),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod tests {
    use super::word_number;

    #[test]
    fn test_usage() {
        let mut input = "two";
        let parsed = word_number(&mut input).expect("two parses");
        assert_eq!(parsed, 2);
    }
}
