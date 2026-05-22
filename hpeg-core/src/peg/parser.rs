//! Parser

use crate::peg::{context::Context, grammar::Grammar};

pub struct Parser {
  grammar: Grammar,
}

impl Parser {
  pub fn new(grammar: Grammar) -> Self {
    Self { grammar }
  }

  pub fn parse(&self, input: String, rule_name: String) -> Result<(), ()> {
    let rule = self.grammar.rule(&rule_name).ok_or(())?;

    let mut ctx = Context::new(input);

    rule.expression().evaluate(&mut ctx)
  }
}

impl Default for Parser {
  fn default() -> Self {
    Self {
      grammar: Grammar::default(),
    }
  }
}
