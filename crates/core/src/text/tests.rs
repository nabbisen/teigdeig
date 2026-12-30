use super::{TextProblem, breaks_line, problem};

#[test]
fn plain_text_has_no_problem() {
    for text in [
        "",
        "One line",
        "Ærlig talt — «sitat»",
        "日本語のテキスト",
        "emoji 👩‍🍳",
    ] {
        assert_eq!(problem(text, false), None, "{text:?}");
        assert_eq!(problem(text, true), None, "{text:?}");
    }
    assert_eq!(problem("First\nSecond\n\tIndented", true), None);
}

#[test]
fn a_text_of_one_line_has_no_line_break_of_any_kind() {
    for breaker in [
        '\n', '\r', '\u{0B}', '\u{0C}', '\u{85}', '\u{2028}', '\u{2029}',
    ] {
        assert!(breaks_line(breaker));
        assert_eq!(
            problem(&format!("Two{breaker}lines"), false),
            Some(TextProblem::LineBreak),
            "U+{:04X}",
            u32::from(breaker)
        );
    }
    assert_eq!(
        problem("Windows\r\nline", false),
        Some(TextProblem::LineBreak)
    );
}

#[test]
fn a_text_of_several_lines_breaks_them_with_a_line_feed_only() {
    assert_eq!(
        problem("Windows\r\nlines", true),
        Some(TextProblem::CarriageReturn)
    );
    assert_eq!(problem("Old\rMac", true), Some(TextProblem::CarriageReturn));
    for separator in ['\u{0B}', '\u{0C}', '\u{85}', '\u{2028}', '\u{2029}'] {
        assert_eq!(
            problem(&format!("First{separator}Second"), true),
            Some(TextProblem::Character(separator)),
            "U+{:04X}",
            u32::from(separator)
        );
    }
}

#[test]
fn a_control_character_is_refused_and_named() {
    for control in ['\u{0}', '\u{7}', '\u{1b}', '\u{7f}', '\u{9f}'] {
        for lines in [false, true] {
            assert_eq!(
                problem(&format!("a{control}b"), lines),
                Some(TextProblem::Character(control)),
                "U+{:04X}",
                u32::from(control)
            );
        }
    }
    // A tab belongs to text with lines, and to no other.
    assert_eq!(problem("a\tb", false), Some(TextProblem::Character('\t')));
    assert_eq!(problem("a\tb", true), None);
}

#[test]
fn the_first_problem_is_the_one_that_is_reported() {
    assert_eq!(
        problem("a\u{7}b\nc", false),
        Some(TextProblem::Character('\u{7}'))
    );
    assert_eq!(problem("a\nb\u{7}c", false), Some(TextProblem::LineBreak));
}

#[test]
fn a_problem_reads_as_the_end_of_a_sentence() {
    assert_eq!(
        format!("the name {}", TextProblem::LineBreak),
        "the name must be one line, without a line break"
    );
    assert_eq!(
        format!("the field {}", TextProblem::Character('\u{2028}')),
        "the field must not have the character U+2028"
    );
    assert_eq!(
        format!("the field {}", TextProblem::Character('\u{7}')),
        "the field must not have the character U+0007"
    );
    assert_eq!(
        format!("the field {}", TextProblem::CarriageReturn),
        "the field must end its lines with a line feed alone, without a carriage return"
    );
}
