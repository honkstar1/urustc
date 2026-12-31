//! The right operand of `&&` or `||` may initialize or move a variable. What it
//! did is so only on the paths that evaluated it, and the two arms of an `if`
//! are on different ones.

struct Token(u32);

impl Drop for Token {
    fn drop(&mut self) {
        print!("drop {} ", self.0);
    }
}

fn parse(text: &str) -> Result<Token, String> {
    match text.parse() {
        Ok(number) => Ok(Token(number)),
        Err(_) => Err(format!("no number: {text}")),
    }
}

/// Each arm is entered only after the block beside its condition.
fn first(wanted: bool, text: &str) -> Result<Token, String> {
    let mut found;
    if wanted && {
        found = parse(text);
        found.is_ok()
    } {
        found
    } else if !wanted && {
        found = Err("unwanted".to_string());
        text.len() > 1
    } {
        found
    } else {
        Ok(Token(0))
    }
}

/// The `else` arm is reached only after both operands.
fn second(skip: bool, text: &str) -> String {
    let found;
    if skip || {
        found = parse(text);
        !matches!(&found, Err(error) if error.len() > 12)
    } {
        "skipped".to_string()
    } else {
        found.err().unwrap_or_default()
    }
}

fn taken(wanted: bool, strict: bool, token: Token) -> u32 {
    let kept;
    if wanted && {
        kept = token;
        strict
    } {
        kept.0
    } else {
        100
    }
}

#[cfg(other_arm)]
fn wrong(wanted: bool) -> Token {
    let found;
    if wanted && {
        found = Token(1);
        true
    } {
        Token(2)
    } else {
        found
    }
}

#[cfg(moved)]
fn wrong(wanted: bool, token: Token) -> Token {
    if wanted && {
        drop(token);
        false
    } {
        Token(2)
    } else {
        token
    }
}

fn main() {
    for (wanted, text) in [(true, "1"), (true, "x"), (false, "2"), (false, "34")] {
        match first(wanted, text) {
            Ok(token) => println!("token {}", token.0),
            Err(error) => println!("{error}"),
        }
    }
    println!("{} {}", second(true, "x"), second(false, "5"));
    println!("{}", second(false, "word"));
    for (wanted, strict) in [(true, true), (true, false), (false, true)] {
        println!("{}", taken(wanted, strict, Token(7)));
    }
}
