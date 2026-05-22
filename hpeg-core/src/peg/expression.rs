//! Expression

use crate::peg::{context::Context, error::ParserError, parser::ParserResult};

pub trait Expression {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult;
}

pub struct Char {
  c: char,
}

impl Expression for Char {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    match self.c == ctx.peek().unwrap() {
      true => {
        ctx.advance()?;
        ctx.set_choice_depth(0);
        Ok(())
      }
      false => Err(ParserError::FailedToMatchChar(
        self.c.to_string(),
        ctx.peek().unwrap().to_string(),
      )),
    }
  }
}

pub struct Choice {
  expressions: Vec<Box<dyn Expression>>,
}

impl Expression for Choice {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    let position = ctx.position();
    let history = ctx.history();

    for expr in &self.expressions {
      if expr.evaluate(ctx).is_err() {
        ctx.set_position(position);
        ctx.set_history(history);
        continue;
      }

      return Ok(());
    }

    Err(ParserError::FailedToMatchChoice)
  }
}

pub struct Sequence {
  expressions: Vec<Box<dyn Expression>>,
}

impl Expression for Sequence {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    for expr in &self.expressions {
      if expr.evaluate(ctx).is_err() {
        return Err(ParserError::FailedToMatchSequence);
      }
    }

    Ok(())
  }
}

pub struct Named {
  name: String,
}

impl Expression for Named {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    let rule = ctx
      .grammar()
      .rule(&self.name)
      .ok_or(ParserError::RuleNotFound(self.name.to_string()))?;

    ctx.set_current_rule(self.name.to_string());
    ctx.increment_choice_depth();

    rule.expression().evaluate(ctx)
  }
}

#[cfg(test)]
mod tests {
  use crate::peg::{grammar::Grammar, history::History, rule::Rule};

  use super::*;

  #[test]
  fn test_char_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history);
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string(), &grammar, &history);
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_choice_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string(), &grammar, &history);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("c".to_string(), &grammar, &history);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_sequence_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let mut ctx = Context::new("ab".to_string(), &grammar, &history);
    let expr = Sequence {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("ac".to_string(), &grammar, &history);
    let expr = Sequence {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_named_evaluate() {
    let grammar = Grammar::new(vec![]);
    let history = History::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history);
    let expr = Named { name: "A".to_string() };

    assert!(expr.evaluate(&mut ctx).is_err());

    let rule = Rule::new("A".to_string(), Box::new(Char { c: 'a' }));
    let grammar = Grammar::new(vec![rule]);
    let mut ctx = Context::new("a".to_string(), &grammar, &history);
    let expr = Named { name: "A".to_string() };

    assert!(expr.evaluate(&mut ctx).is_ok());
  }
}
