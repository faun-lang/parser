//! Evaluates each line of the input, as `examples/calculator.fn` does.

use std::collections::HashMap;
use std::io::{self, BufRead};

use winnow::ascii::{digit1, multispace0};
use winnow::combinator::{alt, cut_err, delimited, fail, opt, preceded, terminated};
use winnow::error::{ContextError, ErrMode, StrContext, StrContextValue};
use winnow::prelude::*;
use winnow::token::take_while;

type Failure = ErrMode<ContextError>;
type Bindings = HashMap<String, i64>;

fn expected(name: &'static str) -> StrContext {
    StrContext::Expected(StrContextValue::Description(name))
}

fn literal(text: &'static str) -> StrContext {
    StrContext::Expected(StrContextValue::StringLiteral(text))
}

fn symbol<'a>(text: &'static str) -> impl Parser<&'a str, (), Failure> {
    terminated(text, multispace0).void().context(literal(text))
}

fn name(input: &mut &str) -> Result<String, Failure> {
    terminated(
        take_while(1.., |c: char| c.is_ascii_alphabetic()).verify(|text: &str| text != "let"),
        multispace0,
    )
    .map(String::from)
    .context(expected("a name"))
    .parse_next(input)
}

fn number(input: &mut &str) -> Result<i64, Failure> {
    terminated(digit1.parse_to(), multispace0)
        .context(expected("a number"))
        .parse_next(input)
}

fn variable(bindings: &Bindings) -> impl Fn(&mut &str) -> Result<i64, Failure> {
    move |input| {
        let found = name(input)?;
        match bindings.get(&found) {
            Some(value) => Ok(*value),
            None => cut_err(fail.context(expected("a name with a value"))).parse_next(input),
        }
    }
}

fn group(bindings: &Bindings) -> impl Fn(&mut &str) -> Result<i64, Failure> {
    move |input| {
        delimited(
            symbol("("),
            cut_err(|input: &mut &str| expression(input, bindings)),
            cut_err(symbol(")")),
        )
        .parse_next(input)
    }
}

fn term(input: &mut &str, bindings: &Bindings) -> Result<i64, Failure> {
    let mut factor = alt((number, variable(bindings), group(bindings)));
    let mut value = factor.parse_next(input)?;
    while opt(symbol("*")).parse_next(input)?.is_some() {
        value *= cut_err(factor.by_ref()).parse_next(input)?;
    }
    Ok(value)
}

fn expression(input: &mut &str, bindings: &Bindings) -> Result<i64, Failure> {
    let mut value = term(input, bindings)?;
    let mut sign = opt(alt((symbol("+").value(1), symbol("-").value(-1))));
    while let Some(sign) = sign.parse_next(input)? {
        value += sign * cut_err(|input: &mut &str| term(input, bindings)).parse_next(input)?;
    }
    Ok(value)
}

fn definition(input: &mut &str, bindings: &Bindings) -> Result<(String, i64), Failure> {
    (
        "let",
        take_while(0..=1, |c: char| c.is_ascii_alphanumeric() || c == '_')
            .verify(|text: &str| text.is_empty()),
        multispace0,
    )
        .parse_next(input)?;
    cut_err((
        name,
        preceded(symbol("="), |input: &mut &str| expression(input, bindings)),
        symbol(";"),
    ))
    .map(|(name, value, ())| (name, value))
    .parse_next(input)
}

fn program(input: &mut &str) -> Result<i64, Failure> {
    let mut bindings = Bindings::new();
    multispace0.parse_next(input)?;
    loop {
        let defined = opt(|input: &mut &str| definition(input, &bindings)).parse_next(input)?;
        let Some((name, value)) = defined else {
            return expression(input, &bindings);
        };
        bindings.insert(name, value);
    }
}

fn main() {
    let (mut wrong, mut total) = (0, 0);
    for line in io::stdin().lock().lines() {
        match program.parse(line.unwrap().as_str()) {
            Ok(value) => total += value,
            Err(error) => {
                std::hint::black_box(error.to_string());
                wrong += 1;
            }
        }
    }
    println!("wrong {wrong}\ntotal {total}");
}
