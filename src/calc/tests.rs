use super::*;

fn is(text: &str, value: &str) {
    assert_eq!(evaluate(text).as_deref(), Some(value), "{text}");
}

#[test]
fn follows_precedence_and_parentheses() {
    is("2+3*4", "14");
    is("(2+3)*4", "20");
    is(" 10 - 4 - 3 ", "3");
    is("100/4/5", "5");
    is("17%5", "2");
    is("2^3^2", "512");
    is("-2^2", "-4");
    is("2^-1", "0.5");
    is("3*-2", "-6");
}

#[test]
fn writes_numbers_plainly() {
    is("0.1+0.2", "0.3");
    is("1/3", "0.333333333333");
    is(".5*4", "2");
    is("0*-1", "0");
    is("123456*654321", "80779853376");
    is("10^20", "1e20");
    is("1/10^12", "1e-12");
}

#[test]
fn cancelling_fractions_give_zero_but_small_results_stay() {
    is("0.1+0.2-0.3", "0");
    is("0.3-0.1-0.2", "0");
    is("9007199254740992-9007199254740991", "1");
    is("10^15+1-10^15", "1");
    is("0.000001-0.0000009", "0.0000001");
}

#[test]
fn no_step_may_be_infinite_or_undefined() {
    for text in [
        "1/(1/0)",
        "1/(10^308*10)",
        "(1/0)^0",
        "(5%0)^0",
        "1/(10^308+10^308)",
        "1/(-(10^308)-10^308)",
        "1^(1/0)",
        "0*(1/0)",
        "1/(0^-1)",
        "1/10^400",
    ] {
        assert_eq!(evaluate(text), None, "{text}");
    }
}

#[test]
fn leaves_everything_else_to_the_search() {
    for text in [
        "",
        "7",
        "-5",
        "(3)",
        "1.2.3+1",
        "7-zip",
        "notepad",
        "c++",
        "2+",
        "(1+2",
        "1+2)",
        "2 2",
        "1/0",
        "1%0",
        "9^9^9",
        "1/(1/0^-1)",
        "1,5+1",
        ".+1",
    ] {
        assert_eq!(evaluate(text), None, "{text}");
    }
}

#[test]
fn very_long_input_is_ignored() {
    assert_eq!(evaluate(&format!("{}1+1", "(".repeat(100_000))), None);
    assert_eq!(evaluate(&format!("{}1+1", "-".repeat(100_000))), None);
}
