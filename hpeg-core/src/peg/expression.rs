//! Expression

use crate::peg::context::Context;

pub trait Expression {
  fn evaluate(&self, ctx: &mut Context) -> Result<(), ()>;
}

pub struct Char {
  c: char,
}

impl Expression for Char {
  fn evaluate(&self, ctx: &mut Context) -> Result<(), ()> {
    match self.c == ctx.peek().unwrap() {
      true => {
        ctx.advance()?;
        Ok(())
      }
      false => Err(()),
    }
  }
}

pub struct Choice {
  expressions: Vec<Box<dyn Expression>>,
}

impl Expression for Choice {
  fn evaluate(&self, ctx: &mut Context) -> Result<(), ()> {
    let position = ctx.position();

    for expr in &self.expressions {
      if expr.evaluate(ctx).is_err() {
        ctx.set_position(position);
        continue;
      }

      return Ok(());
    }

    Err(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_char_evaluate() {
    let mut ctx = Context::new("a".to_string());
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string());
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_choice_evaluate() {
    let mut ctx = Context::new("a".to_string());
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string());
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("c".to_string());
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_err());
  }
}
