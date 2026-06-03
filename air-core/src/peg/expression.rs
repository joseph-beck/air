//! Expression

use crate::{
  peg::{context::Context, error::ParserError, parser::ParserResult},
  tree::cst::Tree,
};

pub trait Expression {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult;
}

pub struct Char {
  c: char,
}

impl Expression for Char {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    ctx.end_of_input()?;

    match self.c == ctx.peek().unwrap() {
      true => {
        ctx.advance()?;
        ctx.set_choice_depth(0);
        Ok(Tree::new_leaf(self.c.to_string()))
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
      match expr.evaluate(ctx) {
        Ok(node) => {
          let tree = Tree::new_node("choice".to_string(), vec![node]);
          return Ok(tree);
        }
        Err(_) => {
          ctx.set_position(position);
          ctx.set_history(history);
          continue;
        }
      }
    }

    Err(ParserError::FailedToMatchChoice)
  }
}

pub struct Sequence {
  expressions: Vec<Box<dyn Expression>>,
}

impl Expression for Sequence {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    let mut nodes = Vec::new();

    for expr in &self.expressions {
      match expr.evaluate(ctx) {
        Ok(node) => nodes.push(node),
        Err(e) => return Err(e),
      }
    }

    Ok(Tree::new_node("sequence".to_string(), nodes))
  }
}

pub struct Not {
  expression: Box<dyn Expression>,
}

impl Expression for Not {
  fn evaluate(&self, ctx: &mut Context) -> ParserResult {
    match self.expression.evaluate(ctx) {
      Ok(_) => Err(ParserError::FailedToMatchNot),
      Err(_) => Ok(Tree::new_node("not".to_string(), vec![])),
    }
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

    match rule.expression().evaluate(ctx) {
      Ok(node) => {
        ctx.set_choice_depth(0);
        Ok(Tree::new_node(self.name.to_string(), vec![node]))
      }
      Err(e) => Err(e),
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::peg::{grammar::Grammar, history::History, packrat::Packrat, rule::Rule};

  use super::*;

  #[test]
  fn test_char_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string(), &grammar, &history, &packrat);
    let expr = Char { c: 'a' };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_choice_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("b".to_string(), &grammar, &history, &packrat);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("c".to_string(), &grammar, &history, &packrat);
    let expr = Choice {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_sequence_evaluate() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("ab".to_string(), &grammar, &history, &packrat);
    let expr = Sequence {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_ok());

    let mut ctx = Context::new("ac".to_string(), &grammar, &history, &packrat);
    let expr = Sequence {
      expressions: vec![Box::new(Char { c: 'a' }), Box::new(Char { c: 'b' })],
    };

    assert!(expr.evaluate(&mut ctx).is_err());
  }

  #[test]
  fn test_not_evaluate() {
    let grammar = Grammar::new(vec![]);
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Not {
      expression: Box::new(Char { c: 'a' }),
    };

    assert!(expr.evaluate(&mut ctx).is_err());

    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Not {
      expression: Box::new(Char { c: 'b' }),
    };

    assert!(expr.evaluate(&mut ctx).is_ok());
  }

  #[test]
  fn test_named_evaluate() {
    let grammar = Grammar::new(vec![]);
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Named { name: "a".to_string() };

    assert!(expr.evaluate(&mut ctx).is_err());

    let rule = Rule::new("a".to_string(), Box::new(Char { c: 'a' }));
    let grammar = Grammar::new(vec![rule]);
    let mut ctx = Context::new("a".to_string(), &grammar, &history, &packrat);
    let expr = Named { name: "a".to_string() };

    assert!(expr.evaluate(&mut ctx).is_ok());
  }
}
