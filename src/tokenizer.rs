use std::error::Error;

use crate::{api::Processor, token::Token};


pub struct Tokenizer {
  base: Processor<char>,
  output: Vec<Token>,
  line: usize,
}

impl Tokenizer {
  pub fn new(s: String) -> Tokenizer {
    Tokenizer { base: Processor::new(s.chars().collect(), '\0', |a: char, b: char| a == b), output: vec![], line: 1}
  }
  pub fn tokenize(&mut self) -> Result<&Vec<Token>, Box<dyn Error>> {
    let mut comment: bool = false;
    let mut long_comment: bool = false;
    while self.base.has_peek() {
      if self.base.tryconsume('\n') {
        self.line += 1;
        comment = false;
        continue;
      } 
      if self.base.peek().is_ascii_whitespace() {
        self.base.consume();
        continue;
      } 
      if self.base.tryconsume('#') {
        comment = true;
        continue;
      }
      if self.base.tryconsume('?') {
        long_comment = !long_comment;
        continue;
      } 
      if comment || long_comment {
        self.base.consume();
        continue;
      }

      let tk : Token = match self.base.consume() {
        '$' => {
          let mut buf: String = String::new();
          match self.base.dountil('$', |c: char| buf.push(c)) {
            Err(e) => { return Err(e); },
            Ok(_) => Token::Raw(buf)
          }
        },
        '{' => Token::OpenCurly,
        '}' => Token::CloseCurly,
        '=' => Token::Equals,
        '+' => Token::Plus,
        '-' => Token::Minus,
        '*' => Token::Star,
        '/' => Token::Slash,
        '%' => Token::Percent,
        '^' => Token::Caret,
        '!' => Token::Excl,
        '(' => Token::OpenParen,
        ')' => Token::CloseParen,
        '\'' => {
          let mut buf: String = String::new();
          buf.push('\'');
          match self.base.dountil('\'', |c: char| buf.push(c)) {
            Err(e) => { return Err(e); },
            Ok(_) => { buf.push('\''); Token::Literal(buf) }
          }
        },
        c => {
          if c.is_ascii_alphabetic() {
            let mut buf: String = String::new();
            buf.push(c);
            while self.base.peek().is_ascii_alphanumeric() {
              buf.push(self.base.consume());
            };
            match buf.as_str() {
              "loop" => Token::Loop,
              "var" => Token::Var,
              "if" => Token::If,
              _ => Token::Identifier(buf)
            }
          } else if c.is_ascii_digit() || c == '-' {
            let mut buf: String = String::new();
            buf.push(c);
            while self.base.peek().is_ascii_digit() {
              buf.push(self.base.consume());
            };
            Token::Literal(buf)
          } else {
            return Err(format!("Invalid token '{}'", c).into());
          }
        }
      };
      self.output.push(tk);
    };
    return Ok(&self.output);
  }
}
