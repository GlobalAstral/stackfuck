use std::{error::Error, fmt::{Debug}, path::Path};

pub const EXT: &str = "stfk";

pub fn get_ext(path: &str) -> Option<&str> {
  Path::new(path).extension()?.to_str()
}

#[macro_export]
macro_rules! debug {
  ($($arg:tt)*) => {{
    use colored::*;
    let s: String = format!("{:?}", format!($($arg)*));
    eprintln!("{}", format!("DEBUG $ {}", s.strip_prefix('"').unwrap_or(&s).strip_suffix('"').unwrap_or(&s)).yellow());
  }};
}

pub struct Processor<I> where I: Default + Clone + Debug {
  pub content: Vec<I>,
  pub peek: usize,
  idefault: I,
  #[allow(unused)]
  equals: fn(I, I) -> bool
}

#[allow(unused)]
impl<I> Processor<I> where I: Default + Clone + Debug {
  pub fn new(i: Vec<I>, d: I, f: fn(I, I) -> bool) -> Processor<I> { Processor { content: i, peek: 0, idefault: d, equals: f } }
  pub fn has_peek(&self) -> bool { self.peek < self.content.len() }
  pub fn peek(&self) -> &I {  self.content.get(self.peek).unwrap_or(&self.idefault) }
  pub fn consume(&mut self) -> I { let c : &I = self.content.get(self.peek).unwrap_or(&self.idefault); self.peek += 1; return c.clone(); }
  pub fn tryconsume(&mut self, ch: I) -> bool { if (self.equals)(self.peek().clone(), ch) { self.consume(); return true; } return false; }
  pub fn dountil<F>(&mut self, ch: I, mut f: F) -> Result<(), Box<dyn Error>> where F: FnMut(I) {
    let mut closed: bool = false;
    while self.has_peek() {
      if self.tryconsume(ch.clone()) {
        closed = true;
        break;
      }
      let c = {
        let tmp = self.consume();
        tmp
      };
      f(c);
    }
    if !closed {
      return Err(format!("Expected a {:?}", ch).into());
    }
    return Ok(());
  }
  pub fn undo(&mut self, i: usize) {
    self.peek -= i;
  }
}
