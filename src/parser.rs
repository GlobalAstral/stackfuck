use std::{collections::HashSet, error::Error};

use crate::{api::Processor, token::Token};

#[derive(Clone, Debug)]
#[allow(unused)]
pub enum Literal {
  Str(String),
  Number(u8)
}

#[derive(Clone, Debug)]
pub enum Binary {
  Add, Sub, Mult, Div, Mod, Pow, Not
}

impl Binary {
  pub fn get_precedence(&self) -> i32 {
    match self {
      Binary::Add | Binary::Sub => 0,
      Binary::Mult | Binary::Div | Binary::Mod => 1,
      Binary::Pow => 2,
      Binary::Not => 3,
    }
  }
}

#[derive(Clone, Debug)]
#[allow(unused)]
pub enum Expr {
  Literal(Literal),
  Variable(String),
  Binary(Box<Expr>, Box<Expr>, Binary)
}

#[derive(Debug)]
#[allow(unused)]
pub enum Node {
  Raw(String),
  Scope(Vec<Box<Node>>),
  VarDecl(String, Expr),
  VarSet(String, Expr),
  If(Expr, Box<Node>),
  Loop(Expr, Box<Node>)
}

impl Node {
  #[allow(unused)]
  pub fn output(&self) {
    println!("Node {:?}", self);
  }
}

pub struct Parser {
  base: Processor<Token>,
  output: Vec<Node>,
  vars: HashSet<String>
}

impl Parser {
  pub fn new(i: Vec<Token>) -> Parser {
    Parser { base: Processor::new(i, Token::Invalid, |a: Token,b: Token| a == b), output: vec![], vars: HashSet::new() }
  }

  fn get_operator(&mut self) -> Option<Binary> {
    match self.base.consume() {
      Token::Plus => Some(Binary::Add),
      Token::Minus => Some(Binary::Sub),
      Token::Star => Some(Binary::Mult),
      Token::Slash => Some(Binary::Div),
      Token::Percent => Some(Binary::Mod),
      Token::Caret => Some(Binary::Pow),
      Token::Excl => Some(Binary::Not),
      _ => {
        self.base.undo(1);
        Option::None
      }
    }
  }

  fn parse_expr(&mut self, paren: bool) -> Result<Expr, Box<dyn Error>> {
    if self.base.tryconsume(Token::OpenParen) {
      return self.parse_expr(true)
    }
    let expr: Expr = match self.base.consume() {
      Token::Literal(s) => {
        if s.contains("'") {
          let val: String = s.strip_prefix("'").unwrap_or(s.as_str()).to_string().strip_suffix("'").unwrap_or(s.as_str()).to_string();
          Expr::Literal(Literal::Str(val))
        } else if s.starts_with('-') {
          let str: &str = s.strip_prefix('-').unwrap_or(s.as_str());
          let num: u8 = str::parse(str)?;
          Expr::Literal(Literal::Number(!num + 1))
        } else {
          let num: u8 = str::parse(s.as_str())?;
          Expr::Literal(Literal::Number(num))
        }
      },
      Token::Identifier(name) => {
        if !self.vars.contains(&name) {
          return Err(format!("Variable '{}' does not exist", name).into());
        }
        Expr::Variable(name)
      },
      t => {
        return Err(format!("Invalid Expression '{:?}'", t).into());
      }
    };

    let op: Option<Binary> = self.get_operator();
    if op.is_some() {
      let left: Expr = expr;
      let right: Expr = match self.parse_expr(false) {
        Ok(e) => e,
        Err(e) => {
          return Err(e);
        }
      };

      let op: Binary = op.unwrap();

      let result: Expr = match right {
        Expr::Binary(l, r, o) => {
          if o.get_precedence() > op.get_precedence() {
            Expr::Binary(Box::from(left), Box::new(Expr::Binary(l, r, o)), op)
          } else {
            Expr::Binary(Box::new(Expr::Binary(Box::from(left), l, op)), r, o)
          }
        },
        e => Expr::Binary(Box::from(left), Box::from(e), op)
      };
      return Ok(result);
    }

    if paren && !self.base.tryconsume(Token::CloseParen) {
      return Err("Not closed parenthesis".into());
    }
    Ok(expr)
  }

  fn parse_one(&mut self) -> Result<Node, Box<dyn Error>> {
    match self.base.consume() {
      Token::Raw(code) => Ok(Node::Raw(code.clone())),
      Token::OpenCurly => {
        let mut body: Vec<Box<Node>> = Vec::new();
        let mut found: bool = false;
        let backup: HashSet<String> = self.vars.clone();
        while self.base.has_peek() {
          if self.base.tryconsume(Token::CloseCurly) {
            found = true;
            break;
          }
          let n = match self.parse_one() {
            Ok(n) => n,
            Err(s) => {
              return Err(s);
            }
          };
          body.push(Box::from(n));
        }
        self.vars = backup;
        if !found {
          return Err("Scope not closed".into())
        }
        Ok(Node::Scope(body))
      },
      Token::Var => {
        let name: String = self.base.consume().as_identifier().expect("Expected Identifier");
        if self.vars.contains(&name) {
          return Err(format!("Variable '{}' already exists", name).into());
        }
        if !self.base.tryconsume(Token::Equals) {
          return Err("Expected '='".into());
        }
        let value: Expr = match self.parse_expr(false) {
          Ok(e) => e,
          Err(e) => {
            return Err(e);
          }
        };
        self.vars.insert(name.clone());
        Ok(Node::VarDecl(name, value))
      },
      Token::Identifier(name) => {
        if !self.vars.contains(&name) {
          return Err(format!("Variable '{}' does not exist", name).into());
        }
        if !self.base.tryconsume(Token::Equals) {
          return Err("Expected '='".into());
        }
        let value: Expr = match self.parse_expr(false) {
          Ok(e) => e,
          Err(e) => {
            return Err(e);
          }
        };
        Ok(Node::VarSet(name, value))
      },
      Token::If => {
        let value: Expr = match self.parse_expr(false) {
          Ok(e) => e,
          Err(e) => {
            return Err(e);
          }
        };
        let body = match self.parse_one() {
          Ok(n) => n,
          Err(e) => {
            return Err(e);
          }
        };
        Ok(Node::If(value, Box::from(body)))
      },
      Token::Loop => {
        let value: Expr = match self.parse_expr(false) {
          Ok(e) => e,
          Err(e) => {
            return Err(e);
          }
        };
        let body = match self.parse_one() {
          Ok(n) => n,
          Err(e) => {
            return Err(e);
          }
        };
        Ok(Node::Loop(value, Box::from(body)))
      },
      _ => {
        return Err("Cannot parse Node".into())
      }
    }
  }

  pub fn parse(&mut self) -> Result<&Vec<Node>, Box<dyn Error>> {
    while self.base.has_peek() {
      let node = match self.parse_one() {
        Ok(n) => n,
        Err(e) => {
          return Err(e);
        }
      };
      self.output.push(node);
    }
    Ok(&self.output)
  }
}
