use std::{error::Error, io::{Read, stdin}};

use crate::api::Processor;

const STACK_SIZE: usize = 1024;

pub struct Interpreter {
  base: Processor<char>,
  line: usize,
  pointer: usize,
  stack: [u8; STACK_SIZE],
}

#[allow(non_snake_case)]
impl Interpreter {
  pub fn new(s: String) -> Interpreter {
    Interpreter { base: Processor::new(s.chars().collect(), '\0', |a: char, b: char| a == b), line: 0 , pointer: 0, stack: [0; STACK_SIZE]}
  }

  pub fn interpret(&mut self) -> Result<(), Box<dyn Error>> {
    self.base.peek = 0;
    while self.base.has_peek() {
      match self.base.consume() {
        '>' => {
          self.pointer = (self.pointer + 1) % STACK_SIZE;
        },
        '<' => {
          self.pointer = (self.pointer + STACK_SIZE - 1) % STACK_SIZE;
        },
        '+' => {
          self.stack[self.pointer] += 1;
        },
        '-' => {
          self.stack[self.pointer] -= 1;
        },
        '[' => {
          let loop_start: usize = self.base.peek;

          let mut open_brackets: usize = 1;
          while self.base.has_peek() && open_brackets > 0 {
            match self.base.consume() {
              '[' => open_brackets += 1,
              ']' => open_brackets -= 1,
              _ => {}
            }
          }

          if open_brackets != 0 {
            let ln: usize = self.line;
            return Err(format!("Loop was not closed at line {}", ln).into());
          }

          let loop_end: usize = self.base.peek-1;
          
          let sub: Vec<char> = self.base.content[loop_start..loop_end].to_vec();          
          
          let prev_content: Vec<char> = self.base.content.clone();
          let prev_peek: usize = self.base.peek;

          self.base.content = sub;
          self.base.peek = 0;

          while self.stack[self.pointer] != 0 {
            match self.interpret() {
              Ok(_) => {},
              Err(e) => {
                return Err(e);
              }
            };
          }
          self.base.content = prev_content;
          self.base.peek = prev_peek;
          
        },
        ',' => {
          let input: Option<u8> = stdin().bytes().next().and_then(|r: Result<u8, std::io::Error>| r.ok());
          self.stack[self.pointer] = input.unwrap_or(self.stack[self.pointer]);
        },
        '.' => {
          let value: u8 = self.stack[self.pointer];
          print!("{}", value as char);
        },
        '\n' => {
          self.line += 1;
        },
        _ => { }
      }
    }
    Ok(())
  }
  
}

