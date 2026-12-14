use cpustat::{parse_cpu_line, ParseError};

#[test]
fn rejects_wrong_label() {
    assert_eq!(parse_cpu_line("cpu0 1 2 3 4"), Err(ParseError::WrongLabel));
}

#[test]
fn rejects_short_line() {
    assert_eq!(parse_cpu_line("cpu 1 2 3"), Err(ParseError::MissingField));
}

#[test]
fn rejects_non_numeric_counter() {
    assert_eq!(parse_cpu_line("cpu 1 2 x 4"), Err(ParseError::InvalidNumber));
}
