use std::io::{self, Write};
use std::collections::HashMap;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Ident(String),
    Comma,
    Caret,
    Equal,
    Eof,
}

struct Lexer {
    input: Vec<u8>,
    pos: usize,
}

impl Lexer {
    fn new(input: &[u8]) -> Self {
        Self {
            input: input.to_vec(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn advance(&mut self) -> Option<u8> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    fn lex(&mut self) -> Result<Vec<Token>> {
        let mut toks = Vec::new();
        while let Some(c) = self.advance() {
            match c {
                b'0'..=b'9' => {
                    let start = self.pos - 1;
                    while let Some(b'0'..=b'9' | b'.') = self.peek() {
                        self.advance();
                    }
                    let end = self.pos;
                    toks.push(
                        Token::Num(
                            str::from_utf8(&self.input[start..end])?.parse()?
                        )
                    );
                },
                b'+' => toks.push(Token::Plus),
                b'-' => toks.push(Token::Minus),
                b'*' => toks.push(Token::Star),
                b'/' => toks.push(Token::Slash),
                b'(' => toks.push(Token::LParen),
                b')' => toks.push(Token::RParen),
                b'a'..b'z' | b'A'..b'Z' | b'_' => {
                    let start = self.pos - 1;
                    while let Some(b'a'..b'z' | b'A'..b'Z' | b'_' | b'0'..b'9') = self.peek() {
                        self.advance();
                    }
                    let end = self.pos;
                    toks.push(
                        Token::Ident(
                            str::from_utf8(&self.input[start..end])?.to_string()
                        )
                    );
                },
                b',' => toks.push(Token::Comma),
                b'^' => toks.push(Token::Caret),
                b'=' => toks.push(Token::Equal),
                b' ' | b'\r' | b'\n' | b'\t' => {},
                _ => return Err(format!("Invaild character: {}", char::from(c)).into()),
            }
        }
        toks.push(Token::Eof);
        Ok(toks)
    }
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(toks: &[Token]) -> Self {
        Self {
            toks: toks.to_vec(),
            pos: 0,
        }
    }

    fn peek(&self) -> &Token {
        self.toks.get(self.pos).unwrap()
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn expect(&mut self, expect: Token) -> Result<()> {
        let got = self.advance();
        if got == expect {
            Ok(())
        } else {
            Err(format!("Unexpected token: {got:#?}; expected: {expect:#?}").into())
        }
    }

    fn parse(&mut self) -> Result<Expr> {
        let expr = self.parse_expr()?;
        self.expect(Token::Eof)?;
        Ok(expr)
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek() {
                Token::Plus => Operator::Add,
                Token::Minus => Operator::Sub,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn parse_term(&mut self) -> Result<Expr> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Token::Star => Operator::Mul,
                Token::Slash => Operator::Div,
                _ => return Ok(left),
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
    }

    fn parse_unary(&mut self) -> Result<Expr> {
        match self.peek() {
            Token::Plus => {
                self.advance();
                let op = Operator::Add;
                let body = self.parse_power()?;
                Ok(Expr::Unary(op, Box::new(body)))
            },
            Token::Minus => {
                self.advance();
                let op = Operator::Sub;
                let body = self.parse_power()?;
                Ok(Expr::Unary(op, Box::new(body)))
            },
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr> {
        let base = self.parse_atom()?;
        if *self.peek() == Token::Caret {
            self.advance();
            let exponent = self.parse_expr()?;
            return Ok(Expr::Binary(Operator::Power, Box::new(base), Box::new(exponent)))
        }
        Ok(base)
    }

    fn parse_atom(&mut self) -> Result<Expr> {
        let tok = self.advance();
        match tok {
            Token::Num(n) => Ok(Expr::Num(n)),
            Token::LParen => {
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            },
            Token::Ident(name) => {
                let mut args = Vec::new();
                if *self.peek() == Token::LParen {
                    self.advance();
                    loop {
                        let arg = self.parse_expr()?;
                        args.push(arg);
                        match self.peek() {
                            Token::Comma => self.advance(),
                            _ => break,
                        };
                    }
                    self.expect(Token::RParen)?;
                    Ok(Expr::Call(name, args))
                } else {
                    if *self.peek() == Token::Equal {
                        self.advance();
                        let expr = self.parse_expr()?;
                        return Ok(Expr::Assign(name, Box::new(expr)));
                    }
                    Ok(Expr::Value(name))
                }
            },
            _ => Err(format!("Unexpected token: {tok:#?}").into()),
        }
    }
}

#[derive(Debug)]
enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Power,
}

#[derive(Debug)]
enum Expr {
    Num(f64),
    Unary(Operator, Box<Expr>),
    Binary(Operator, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Value(String),
    Assign(String, Box<Expr>),
}

impl Expr {
    fn eval(&self, consts: &HashMap<String, f64>, vars: &mut HashMap<String, f64>) -> Result<f64> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Binary(op, left, right) => {
                let left = left.eval(consts, vars)?;
                let right = right.eval(consts, vars)?;
                return Ok(
                    match op {
                        Operator::Add => left + right,
                        Operator::Sub => left - right,
                        Operator::Mul => left * right,
                        Operator::Div => left / right,
                        Operator::Power => left.powf(right),
                    }
                )
            },
            Expr::Unary(op, body) => {
                let body = body.eval(consts, vars)?;
                return Ok(
                    match op {
                        Operator::Add => body,
                        Operator::Sub => -body,
                        _ => unreachable!(),
                    }
                )
            }
            Expr::Call(fun, args) => {
                match (fun.as_str(), args.as_slice()) {
                    ("abs", [x]) => Ok(x.eval(consts, vars)?.abs()),
                    ("cos", [x]) => Ok(x.eval(consts, vars)?.cos()),
                    ("sin", [x]) => Ok(x.eval(consts, vars)?.sin()),
                    ("tan", [x]) => Ok(x.eval(consts, vars)?.tan()),
                    ("rad", [x]) => Ok(x.eval(consts, vars)?.to_radians()),
                    _ => Err(format!("Unknown function or wrong argument(s): {fun}({args:?})").into()),
                }
            },
            Expr::Value(name) => {
                if let Some(v) = consts.get(name) {
                    return Ok(*v);
                }
                if let Some(v) = vars.get(name) {
                    return Ok(*v);
                }
                Err(format!("Unknown constant: {name}").into())
            },
            Expr::Assign(name, expr) => {
                let res = expr.eval(consts, vars)?;
                if let Some(old) = vars.insert(name.clone(), res) {
                    println!("Warning: Overwrite old value: {old}");
                }
                Ok(res)
            },
        }
    }
}

fn main() -> Result<()> {
    // let input = "1+2*(3-4)"; // -1
    let consts = HashMap::from([
        ("pi".into(), std::f64::consts::PI),
        ("e".into(),  std::f64::consts::E),
    ]);
    let mut vars = HashMap::new();
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();
    loop {
        input.clear();
        write!(stdout, "> ")?;
        stdout.flush()?;
        stdin.read_line(&mut input)?;
        if input.starts_with(":") {
            match input.trim() {
                ":quit" => return Ok(()),
                _ => eprintln!("Error: Unknown command {input}"),
            }
            continue;
        }
        let mut lexer = Lexer::new(input.as_bytes());
        let toks = match lexer.lex() {
            Ok(toks) => toks,
            Err(e) => {
                eprintln!("Error: {e:#?}");
                continue;
            }
        };
        let mut parser = Parser::new(&toks);
        let expr = match parser.parse() {
            Ok(expr) => expr,
            Err(e) => {
                eprintln!("Error: {e:#?}");
                continue;
            }
        };
        match expr.eval(&consts, &mut vars) {
            Ok(v) => println!("{v}"),
            Err(e) => {
                eprintln!("Error: {e:#?}");
                continue;
            }
        }
    }
}
