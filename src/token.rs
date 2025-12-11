#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[allow(unused)]
pub enum Token {
  Loop,
  OpenCurly,
  CloseCurly,
  Var,
  Equals,
  If,
  Plus,
  Minus,
  Star,
  Slash,
  Percent,
  Caret,
  Excl,
  OpenParen,
  CloseParen,
  Raw(String),
  Literal(String),
  Identifier(String),
  #[default]
  Invalid
}

impl Token {
  #[allow(unused)]
  pub fn output(&self) {
    println!("Token {:?}", self);
  }
  #[allow(unused)]
  pub fn as_raw(&self) -> Option<String> {
    match self {
      Token::Raw(s) => Some(s.clone()),
      _ => Option::None
    }
  }
  #[allow(unused)]
  pub fn as_literal(&self) -> Option<String> {
    match self {
      Token::Literal(s) => Some(s.clone()),
      _ => Option::None
    }
  }
  pub fn as_identifier(&self) -> Option<String> {
    match self {
      Token::Identifier(s) => Some(s.clone()),
      _ => Option::None
    }
  }
}


