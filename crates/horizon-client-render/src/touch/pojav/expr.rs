//! Safe evaluator for PojavLauncher dynamic control-position expressions.
//!
//! Pojav substitutes `${name}` placeholders (see `JSONUtils.insertSingleJSONValue`)
//! and then evaluates the resulting string with exp4j (see `ControlData.insertDynamicPos`).
//! This module reproduces that behavior without any external crates.

/// Maximum accepted expression length in bytes (after trimming is not needed).
const MAX_EXPR_LEN: usize = 4096;
/// Maximum nesting depth for parentheses, unary chains, powers and calls.
const MAX_DEPTH: usize = 64;
/// Maximum number of function arguments we are willing to parse.
const MAX_ARGS: usize = 8;
/// Golden ratio (1 + sqrt(5)) / 2, exposed as the exp4j constant `φ`.
const PHI: f32 = 1.618_033_988_749_895;

/// Variables available to dynamic position expressions.
#[derive(Clone, Debug, Default)]
pub struct Vars {
    pub screen_width: f32,
    pub screen_height: f32,
    pub margin: f32,
    pub width: f32,
    pub height: f32,
    pub right: f32,
    pub bottom: f32,
    pub preferred_scale: f32,
    pub density: f32,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f32),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    End,
}

fn var_value(name: &str, vars: &Vars) -> Option<f32> {
    match name {
        "screen_width" => Some(vars.screen_width),
        "screen_height" => Some(vars.screen_height),
        "margin" => Some(vars.margin),
        "width" => Some(vars.width),
        "height" => Some(vars.height),
        "right" => Some(vars.right),
        "bottom" => Some(vars.bottom),
        "preferred_scale" => Some(vars.preferred_scale),
        "density" => Some(vars.density),
        // Pojav's conversion map also defines top and left as 0.
        "top" | "left" => Some(0.0),
        _ => None,
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn tokenize(input: &str, vars: &Vars) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let len = bytes.len();
    if len > MAX_EXPR_LEN {
        return Err(format!(
            "expression too long ({} bytes, max {})",
            len, MAX_EXPR_LEN
        ));
    }
    let mut tokens: Vec<Token> = Vec::new();
    let mut i = 0usize;

    while i < len {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match b {
            b'+' => {
                tokens.push(Token::Plus);
                i += 1;
            }
            b'-' => {
                tokens.push(Token::Minus);
                i += 1;
            }
            b'*' => {
                tokens.push(Token::Star);
                i += 1;
            }
            b'/' => {
                tokens.push(Token::Slash);
                i += 1;
            }
            b'%' => {
                tokens.push(Token::Percent);
                i += 1;
            }
            b'^' => {
                tokens.push(Token::Caret);
                i += 1;
            }
            b'(' => {
                tokens.push(Token::LParen);
                i += 1;
            }
            b')' => {
                tokens.push(Token::RParen);
                i += 1;
            }
            b',' => {
                tokens.push(Token::Comma);
                i += 1;
            }
            b'$' => {
                // Pojav syntax: ${name}
                if i + 1 >= len || bytes[i + 1] != b'{' {
                    return Err(format!("expected '{{' after '$' at byte {}", i));
                }
                let start = i + 2;
                let mut j = start;
                while j < len && bytes[j] != b'}' {
                    j += 1;
                }
                if j >= len {
                    return Err(format!("unterminated variable at byte {}", i));
                }
                let name = &input[start..j];
                if name.is_empty() {
                    return Err(format!("empty variable name at byte {}", i));
                }
                if !name
                    .bytes()
                    .all(|c| is_ident_start(c) || c.is_ascii_digit())
                {
                    return Err(format!("invalid variable name '{}'", name));
                }
                match var_value(name, vars) {
                    Some(v) => {
                        if !v.is_finite() {
                            return Err(format!("variable '{}' has non-finite value", name));
                        }
                        tokens.push(Token::Number(v));
                    }
                    None => return Err(format!("unknown variable '{}'", name)),
                }
                i = j + 1;
            }
            b'0'..=b'9' | b'.' => {
                let start = i;
                let mut digits = 0usize;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                    digits += 1;
                }
                if i < len && bytes[i] == b'.' {
                    i += 1;
                    while i < len && bytes[i].is_ascii_digit() {
                        i += 1;
                        digits += 1;
                    }
                }
                if digits == 0 {
                    return Err(format!("invalid number at byte {}", start));
                }
                if i < len && (bytes[i] == b'e' || bytes[i] == b'E') {
                    let exp_start = i;
                    i += 1;
                    if i < len && (bytes[i] == b'+' || bytes[i] == b'-') {
                        i += 1;
                    }
                    let exp_digits_start = i;
                    while i < len && bytes[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == exp_digits_start {
                        return Err(format!("invalid exponent at byte {}", exp_start));
                    }
                }
                let slice = &input[start..i];
                let value: f32 = slice
                    .parse()
                    .map_err(|_| format!("invalid number '{}'", slice))?;
                if !value.is_finite() {
                    return Err(format!("numeric literal '{}' is out of range", slice));
                }
                tokens.push(Token::Number(value));
            }
            b if is_ident_start(b) => {
                let start = i;
                i += 1;
                while i < len && is_ident_continue(bytes[i]) {
                    i += 1;
                }
                tokens.push(Token::Ident(input[start..i].to_string()));
            }
            // exp4j's Unicode constants: π (U+03C0) and φ (U+03C6).
            _ if input[i..].starts_with('π') || input[i..].starts_with('φ') => {
                let ch = input[i..].chars().next().unwrap();
                let end = i + ch.len_utf8();
                tokens.push(Token::Ident(input[i..end].to_string()));
                i = end;
            }
            _ => {
                return Err(format!("unexpected character at byte {}", i));
            }
        }
    }
    tokens.push(Token::End);
    Ok(tokens)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    vars: &'a Vars,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or(&Token::End)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn parse_expr(&mut self, depth: usize) -> Result<f32, String> {
        if depth > MAX_DEPTH {
            return Err("expression nesting too deep".to_string());
        }
        let mut value = self.parse_term(depth)?;
        loop {
            match self.peek() {
                Token::Plus => {
                    self.advance();
                    let rhs = self.parse_term(depth)?;
                    value += rhs;
                }
                Token::Minus => {
                    self.advance();
                    let rhs = self.parse_term(depth)?;
                    value -= rhs;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn parse_term(&mut self, depth: usize) -> Result<f32, String> {
        let mut value = self.parse_unary(depth)?;
        loop {
            match self.peek() {
                Token::Star => {
                    self.advance();
                    let rhs = self.parse_unary(depth)?;
                    value *= rhs;
                }
                Token::Slash => {
                    self.advance();
                    let rhs = self.parse_unary(depth)?;
                    value /= rhs;
                }
                Token::Percent => {
                    self.advance();
                    let rhs = self.parse_unary(depth)?;
                    value %= rhs;
                }
                _ => break,
            }
        }
        Ok(value)
    }

    fn parse_unary(&mut self, depth: usize) -> Result<f32, String> {
        if depth > MAX_DEPTH {
            return Err("expression nesting too deep".to_string());
        }
        match self.peek() {
            Token::Plus => {
                self.advance();
                self.parse_unary(depth + 1)
            }
            Token::Minus => {
                self.advance();
                let v = self.parse_unary(depth + 1)?;
                Ok(-v)
            }
            _ => self.parse_power(depth),
        }
    }

    fn parse_power(&mut self, depth: usize) -> Result<f32, String> {
        let base = self.parse_primary(depth)?;
        if let Token::Caret = self.peek() {
            self.advance();
            if depth >= MAX_DEPTH {
                return Err("expression nesting too deep".to_string());
            }
            // Right associative, and accepts unary signs in the exponent.
            let exponent = self.parse_unary(depth + 1)?;
            Ok(base.powf(exponent))
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self, depth: usize) -> Result<f32, String> {
        if depth > MAX_DEPTH {
            return Err("expression nesting too deep".to_string());
        }
        match self.advance() {
            Token::Number(n) => Ok(n),
            Token::LParen => {
                let v = self.parse_expr(depth + 1)?;
                match self.advance() {
                    Token::RParen => Ok(v),
                    _ => Err("expected ')'".to_string()),
                }
            }
            Token::Ident(name) => {
                if !matches!(self.peek(), Token::LParen) {
                    return match name.as_str() {
                        "pi" | "π" => Ok(std::f32::consts::PI),
                        "e" => Ok(std::f32::consts::E),
                        "φ" => Ok(PHI),
                        _ => Err(format!(
                            "expected '(' after function or identifier '{}'",
                            name
                        )),
                    };
                }
                self.advance(); // consume '('
                let mut args: Vec<f32> = Vec::new();
                if !matches!(self.peek(), Token::RParen) {
                    loop {
                        if args.len() >= MAX_ARGS {
                            return Err("too many function arguments".to_string());
                        }
                        let arg = self.parse_expr(depth + 1)?;
                        args.push(arg);
                        match self.peek() {
                            Token::Comma => {
                                self.advance();
                            }
                            Token::RParen => break,
                            _ => return Err("expected ',' or ')' in function call".to_string()),
                        }
                    }
                }
                self.advance(); // consume ')'
                self.call_function(&name, &args)
            }
            Token::End => Err("unexpected end of expression".to_string()),
            Token::RParen => Err("unexpected ')'".to_string()),
            Token::Comma => Err("unexpected ','".to_string()),
            Token::Plus | Token::Minus | Token::Star | Token::Slash | Token::Percent
            | Token::Caret => Err("expected a value".to_string()),
        }
    }

    fn call_function(&self, name: &str, args: &[f32]) -> Result<f32, String> {
        let arity = |n: usize| -> Result<(), String> {
            if args.len() != n {
                Err(format!(
                    "function '{}' expects {} argument(s), got {}",
                    name,
                    n,
                    args.len()
                ))
            } else {
                Ok(())
            }
        };

        // Never let a non-finite intermediate argument slip through a function
        // that could mask it (for example `max(asin(2), 0)` or `min(1 / 0, 2)`).
        if args.iter().any(|a| !a.is_finite()) {
            return Err(format!(
                "function '{}' received a non-finite argument",
                name
            ));
        }

        let value = match name {
            "dp" => {
                arity(1)?;
                if self.vars.density <= 0.0 || !self.vars.density.is_finite() {
                    return Err("dp(): density must be positive".to_string());
                }
                args[0] / self.vars.density
            }
            "px" => {
                arity(1)?;
                if self.vars.density <= 0.0 || !self.vars.density.is_finite() {
                    return Err("px(): density must be positive".to_string());
                }
                args[0] * self.vars.density
            }
            "abs" => {
                arity(1)?;
                args[0].abs()
            }
            "sqrt" => {
                arity(1)?;
                args[0].sqrt()
            }
            "round" => {
                arity(1)?;
                args[0].round()
            }
            "floor" => {
                arity(1)?;
                args[0].floor()
            }
            "ceil" => {
                arity(1)?;
                args[0].ceil()
            }
            "sin" => {
                arity(1)?;
                args[0].sin()
            }
            "cos" => {
                arity(1)?;
                args[0].cos()
            }
            "tan" => {
                arity(1)?;
                args[0].tan()
            }
            "asin" => {
                arity(1)?;
                args[0].asin()
            }
            "acos" => {
                arity(1)?;
                args[0].acos()
            }
            "atan" => {
                arity(1)?;
                args[0].atan()
            }
            "atan2" => {
                arity(2)?;
                args[0].atan2(args[1])
            }
            "sinh" => {
                arity(1)?;
                args[0].sinh()
            }
            "cosh" => {
                arity(1)?;
                args[0].cosh()
            }
            "tanh" => {
                arity(1)?;
                args[0].tanh()
            }
            // exp4j exposes natural log as both `log` and `ln`.
            "log" | "ln" => {
                arity(1)?;
                args[0].ln()
            }
            "log10" => {
                arity(1)?;
                args[0].log10()
            }
            "log2" => {
                arity(1)?;
                args[0].log2()
            }
            "exp" => {
                arity(1)?;
                args[0].exp()
            }
            "signum" => {
                arity(1)?;
                // Java's Math.signum (used by exp4j) returns 0 for both zeros.
                if args[0] > 0.0 {
                    1.0
                } else if args[0] < 0.0 {
                    -1.0
                } else {
                    0.0
                }
            }
            "cbrt" => {
                arity(1)?;
                args[0].cbrt()
            }
            "min" => {
                arity(2)?;
                args[0].min(args[1])
            }
            "max" => {
                arity(2)?;
                args[0].max(args[1])
            }
            "pow" => {
                arity(2)?;
                args[0].powf(args[1])
            }
            _ => return Err(format!("unknown function '{}'", name)),
        };
        if !value.is_finite() {
            return Err(format!(
                "function '{}' produced a non-finite result",
                name
            ));
        }
        Ok(value)
    }
}

/// Evaluate a Pojav dynamic expression.
///
/// Examples: `"${margin} * 3 + ${width} * 2"`, `"0.52 * ${screen_width}"`,
/// `"${right} - ${margin}"`, `"49.8 / 2.0"`, `"(1.5 * ${height}) + 4"`.
pub fn eval(expression: &str, vars: &Vars) -> Result<f32, String> {
    let tokens = tokenize(expression, vars)?;
    if tokens.len() <= 1 {
        return Err("empty expression".to_string());
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        vars,
    };
    let value = parser.parse_expr(0)?;
    match parser.peek() {
        Token::End => {}
        _ => return Err("unexpected trailing input".to_string()),
    }
    if !value.is_finite() {
        return Err("expression evaluated to a non-finite value".to_string());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        Vars {
            screen_width: 1920.0,
            screen_height: 1080.0,
            margin: 12.0,
            width: 100.0,
            height: 50.0,
            right: 1820.0,
            bottom: 1030.0,
            preferred_scale: 1.0,
            density: 2.0,
        }
    }

    fn close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "expected {}, got {}", b, a);
    }

    #[test]
    fn basic_arithmetic() {
        let v = vars();
        close(eval("1 + 2", &v).unwrap(), 3.0);
        close(eval("49.8 / 2.0", &v).unwrap(), 24.9);
        close(eval("7 % 4", &v).unwrap(), 3.0);
        close(eval(" 1.5e2 + 2.5E-1 ", &v).unwrap(), 150.25);
        close(eval("2 * 3 + 4", &v).unwrap(), 10.0);
        close(eval("2 + 3 * 4", &v).unwrap(), 14.0);
        close(eval("(2 + 3) * 4", &v).unwrap(), 20.0);
    }

    #[test]
    fn precedence_and_power() {
        let v = vars();
        close(eval("10 - 4 - 3", &v).unwrap(), 3.0);
        close(eval("20 / 5 / 2", &v).unwrap(), 2.0);
        close(eval("2 ^ 3 ^ 2", &v).unwrap(), 512.0);
        close(eval("2 ^ -1", &v).unwrap(), 0.5);
        close(eval("-2 ^ 2", &v).unwrap(), -4.0);
        close(eval("(-2) ^ 2", &v).unwrap(), 4.0);
    }

    #[test]
    fn unary_operators() {
        let v = vars();
        close(eval("-5", &v).unwrap(), -5.0);
        close(eval("--5", &v).unwrap(), 5.0);
        close(eval("+5", &v).unwrap(), 5.0);
        close(eval("3 * -2", &v).unwrap(), -6.0);
        close(eval("-(-(2))", &v).unwrap(), 2.0);
    }

    #[test]
    fn variables() {
        let v = vars();
        close(eval("${margin} * 3 + ${width} * 2", &v).unwrap(), 236.0);
        close(eval("0.52 * ${screen_width}", &v).unwrap(), 998.4);
        close(eval("${right} - ${margin}", &v).unwrap(), 1808.0);
        close(eval("${screen_height} / 2", &v).unwrap(), 540.0);
        close(eval("${preferred_scale} + ${density}", &v).unwrap(), 3.0);
        close(eval("${top} + ${left} + 1", &v).unwrap(), 1.0);
        close(eval("4 + ${margin}", &v).unwrap(), 16.0);
        close(eval("${margin}+${width}", &v).unwrap(), 112.0);
    }

    #[test]
    fn dp_px_functions() {
        let v = vars();
        close(eval("dp(100)", &v).unwrap(), 50.0);
        close(eval("px(50)", &v).unwrap(), 100.0);
        close(eval("dp(px(20))", &v).unwrap(), 20.0);
        close(eval("px(dp(20))", &v).unwrap(), 20.0);
        let mut bad = vars();
        bad.density = 0.0;
        assert!(eval("dp(10)", &bad).is_err());
        assert!(eval("px(10)", &bad).is_err());
        bad.density = -1.0;
        assert!(eval("dp(10)", &bad).is_err());
    }

    #[test]
    fn math_functions() {
        let v = vars();
        close(eval("abs(-3.5)", &v).unwrap(), 3.5);
        close(eval("min(4, 2)", &v).unwrap(), 2.0);
        close(eval("max(4, 2)", &v).unwrap(), 4.0);
        close(eval("sqrt(9)", &v).unwrap(), 3.0);
        close(eval("round(2.5)", &v).unwrap(), 3.0);
        close(eval("floor(2.9)", &v).unwrap(), 2.0);
        close(eval("ceil(2.1)", &v).unwrap(), 3.0);
        close(eval("pow(2, 10)", &v).unwrap(), 1024.0);
        close(eval("sin(0)", &v).unwrap(), 0.0);
        close(eval("cos(0)", &v).unwrap(), 1.0);
        close(eval("tan(0)", &v).unwrap(), 0.0);
        close(eval("max(min(3, 8), 2)", &v).unwrap(), 3.0);
    }

    #[test]
    fn nested_parentheses() {
        let v = vars();
        close(eval("((((1 + 2)) * (3 + (4))))", &v).unwrap(), 21.0);
        close(eval("(1.5 * ${height}) + 4", &v).unwrap(), 79.0);
    }

    #[test]
    fn pojav_generated_expressions() {
        let v = vars();
        close(eval("${margin} * 2 + ${width}", &v).unwrap(), 124.0);
        close(
            eval("${bottom} - ${margin} * 3 - ${height} * 2", &v).unwrap(),
            1030.0 - 36.0 - 100.0,
        );
        close(
            eval("${right} - ${margin} * 2 - ${width}", &v).unwrap(),
            1820.0 - 24.0 - 100.0,
        );
        close(eval("${screen_width} * 0.5", &v).unwrap(), 960.0);
        close(
            eval("(${screen_width} - ${width}) / 2", &v).unwrap(),
            (1920.0 - 100.0) / 2.0,
        );
    }

    #[test]
    fn error_cases() {
        let v = vars();
        assert!(eval("", &v).is_err());
        assert!(eval("   \n ", &v).is_err());
        assert!(eval("${nope} + 1", &v).is_err());
        assert!(eval("${} + 1", &v).is_err());
        assert!(eval("${width + 1", &v).is_err());
        assert!(eval("$width", &v).is_err());
        assert!(eval("foo(1)", &v).is_err());
        assert!(eval("width", &v).is_err());
        assert!(eval("min(1)", &v).is_err());
        assert!(eval("min(1, 2, 3)", &v).is_err());
        assert!(eval("dp(1, 2)", &v).is_err());
        assert!(eval("(1 + 2", &v).is_err());
        assert!(eval("1 + 2)", &v).is_err());
        assert!(eval("1 +", &v).is_err());
        assert!(eval("* 2", &v).is_err());
        assert!(eval("1 2", &v).is_err());
        assert!(eval("1.2.3", &v).is_err());
        assert!(eval("1e", &v).is_err());
        assert!(eval("1 + @", &v).is_err());
        assert!(eval("sqrt(-1)", &v).is_err());
        assert!(eval("1 / 0", &v).is_err());
        assert!(eval("0 / 0", &v).is_err());
        // Length and recursion caps.
        let long = "1 + ".repeat(2000) + "1";
        assert!(eval(&long, &v).is_err());
        let deep = format!("{}1{}", "(".repeat(200), ")".repeat(200));
        assert!(eval(&deep, &v).is_err());
    }

    #[test]
    fn advanced_math_functions() {
        let v = vars();
        close(eval("asin(0.5)", &v).unwrap(), 0.523_598_8);
        close(eval("acos(0.5)", &v).unwrap(), 1.047_197_6);
        close(eval("atan(1)", &v).unwrap(), std::f32::consts::FRAC_PI_4);
        // atan2(y, x), matching Java's Math.atan2 used by exp4j.
        close(eval("atan2(1, 1)", &v).unwrap(), std::f32::consts::FRAC_PI_4);
        close(eval("atan2(1, -1)", &v).unwrap(), 3.0 * std::f32::consts::FRAC_PI_4);
        close(eval("atan2(-1, -1)", &v).unwrap(), -3.0 * std::f32::consts::FRAC_PI_4);
        close(eval("sinh(0)", &v).unwrap(), 0.0);
        close(eval("sinh(1)", &v).unwrap(), 1.175_201_2);
        close(eval("cosh(0)", &v).unwrap(), 1.0);
        close(eval("cosh(1)", &v).unwrap(), 1.543_080_6);
        close(eval("tanh(1)", &v).unwrap(), 0.761_594_2);
        close(eval("log(e)", &v).unwrap(), 1.0);
        close(eval("ln(e)", &v).unwrap(), 1.0);
        close(eval("log(100)", &v).unwrap(), 4.605_170_3);
        close(eval("log10(1000)", &v).unwrap(), 3.0);
        close(eval("log2(8)", &v).unwrap(), 3.0);
        close(eval("exp(0)", &v).unwrap(), 1.0);
        close(eval("exp(1)", &v).unwrap(), std::f32::consts::E);
        close(eval("exp(ln(5))", &v).unwrap(), 5.0);
        close(eval("signum(-3)", &v).unwrap(), -1.0);
        close(eval("signum(0)", &v).unwrap(), 0.0);
        close(eval("signum(7)", &v).unwrap(), 1.0);
        close(eval("cbrt(27)", &v).unwrap(), 3.0);
        close(eval("cbrt(-8)", &v).unwrap(), -2.0);
        close(eval("max(min(3, 8), 2)", &v).unwrap(), 3.0);
    }

    #[test]
    fn constants() {
        let v = vars();
        close(eval("pi", &v).unwrap(), std::f32::consts::PI);
        close(eval("π", &v).unwrap(), std::f32::consts::PI);
        close(eval("e", &v).unwrap(), std::f32::consts::E);
        close(eval("φ", &v).unwrap(), 1.618_034);
        close(eval("2 * pi", &v).unwrap(), 2.0 * std::f32::consts::PI);
        close(eval("π + 1", &v).unwrap(), std::f32::consts::PI + 1.0);
        close(eval("φ ^ 2", &v).unwrap(), 2.618_034);
        close(eval("φ - 1 / φ", &v).unwrap(), 1.0);
        close(eval("sin(pi / 2)", &v).unwrap(), 1.0);
        close(eval("ln(e ^ 3)", &v).unwrap(), 3.0);
    }

    #[test]
    fn advanced_function_errors() {
        let v = vars();
        assert!(eval("asin(2)", &v).is_err());
        assert!(eval("acos(2)", &v).is_err());
        assert!(eval("asin(-2)", &v).is_err());
        assert!(eval("log(0)", &v).is_err());
        assert!(eval("log(-1)", &v).is_err());
        assert!(eval("ln(0)", &v).is_err());
        assert!(eval("log10(0)", &v).is_err());
        assert!(eval("log2(0)", &v).is_err());
        assert!(eval("exp(1000)", &v).is_err());
        assert!(eval("cosh(1000)", &v).is_err());
        // Non-finite intermediates must not be masked by min/max.
        assert!(eval("max(asin(2), 0)", &v).is_err());
        assert!(eval("min(1 / 0, 2)", &v).is_err());
        // Arity checks.
        assert!(eval("asin()", &v).is_err());
        assert!(eval("asin(1, 2)", &v).is_err());
        assert!(eval("atan2(1)", &v).is_err());
        assert!(eval("atan2(1, 2, 3)", &v).is_err());
        assert!(eval("signum()", &v).is_err());
        assert!(eval("signum(1, 2)", &v).is_err());
        assert!(eval("cbrt(1, 2)", &v).is_err());
        assert!(eval("log(1, 2)", &v).is_err());
        assert!(eval("exp()", &v).is_err());
        // Constants cannot be called as functions.
        assert!(eval("pi(2)", &v).is_err());
        assert!(eval("π(2)", &v).is_err());
        assert!(eval("φ()", &v).is_err());
        // Unknown identifiers still fail.
        assert!(eval("tau", &v).is_err());
        assert!(eval("sinh(1) + nope", &v).is_err());
    }

    #[test]
    fn non_finite_variable_rejected() {
        let mut v = vars();
        v.width = f32::INFINITY;
        assert!(eval("${width} + 1", &v).is_err());
        v.width = 10.0;
        v.margin = f32::NAN;
        assert!(eval("${margin} + 1", &v).is_err());
    }
}
