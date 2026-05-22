//! Context

pub struct Context {
  input: String,
  position: usize,
}

impl Context {
  pub fn new(input: String) -> Self {
    Self { input, position: 0 }
  }

  pub fn position(&self) -> usize {
    self.position
  }

  pub fn set_position(&mut self, position: usize) {
    self.position = position;
  }

  pub fn input(&self) -> String {
    self.input.clone()
  }

  pub fn peek(&self) -> Option<char> {
    self.input.chars().nth(self.position)
  }

  pub fn advance(&mut self) -> Result<(), ()> {
    self.position += 1;

    if self.position > self.input.len() {
      return Err(());
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_context_new() {
    let ctx = Context::new("abc".to_string());
    assert_eq!(ctx.position(), 0);
    assert_eq!(ctx.input(), "abc".to_string());
  }

  #[test]
  fn test_context_peek() {
    let ctx = Context::new("abc".to_string());

    assert_eq!(ctx.peek(), Some('a'));
  }

  #[test]
  fn test_context_advance() {
    let mut ctx = Context::new("abc".to_string());
    assert!(ctx.advance().is_ok());
    assert_eq!(ctx.position(), 1);

    assert!(ctx.advance().is_ok());
    assert_eq!(ctx.position(), 2);

    assert!(ctx.advance().is_ok());
    assert_eq!(ctx.position(), 3);

    assert!(ctx.advance().is_err());
  }
}
