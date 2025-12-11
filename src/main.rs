use std::{env::args, error::Error, fs::File, io::Read};

use crate::{api::{EXT, get_ext}, interpreter::Interpreter, parser::Parser, token::Token, tokenizer::Tokenizer};

mod api;
mod interpreter;
mod token;
mod tokenizer;
mod parser;

fn main() -> Result<(), Box<dyn Error>> {

  let args: Vec<String> = args().collect();

  if args.len() <= 1 {
    return Err(format!("Bad cli arguments, {}", args.join(", ")).into());
  }

  let filename: &String = args.get(1).unwrap();
  assert!(matches!(get_ext(filename), Some(e) if e == EXT), "File should have .{} extension", EXT);

  let pure: bool = args.contains(&"-bf".to_string());

  
  let mut file = match File::open(filename) {
    Err(y) => panic!("Cannot open file {}: {}", filename, y),
    Ok(file) => file
  };

  let mut content: String = String::new();
  match file.read_to_string(&mut content) {
    Err(y) => panic!("Cannot read file {}: {}", filename, y),
    Ok(_) => {}
  }

  #[cfg(test)]
  debug!("FILE CONTENT: '{}'", content);

  if pure {
    let mut inter: Interpreter = Interpreter::new(content);
    return inter.interpret();
  }

  let mut tokenizer: Tokenizer = Tokenizer::new(content.clone());
  let tokens: &Vec<Token> = match tokenizer.tokenize() {
    Ok(s) => s,
    Err(e) => {
      return Err(e);
    }
  };
  #[cfg(test)]
  tokens.iter().for_each(|t| t.output());

  //TODO PREPROCESSOR

  let mut parser: Parser = Parser::new(tokens.clone());
  let nodes: &Vec<parser::Node> = match parser.parse() {
    Ok(s) => s,
    Err(e) => {
      return Err(e);
    }
  };
  #[cfg(test)]
  nodes.iter().for_each(|n| n.output());

  //TODO GENERATOR

  let mut inter: Interpreter = Interpreter::new(content);
  match inter.interpret() {
    Ok(_) => {},
    Err(e) => {
      return Err(e);
    }
  };
  
  Ok(())
}
