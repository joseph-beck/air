//! Parser

use crate::peg::{context::Context, grammar::Grammar, history::History};

pub struct Parser {}

impl Parser {
  pub fn new() -> Self {
    Self {}
  }

  pub fn parse(&self, input: String, rule_name: String, grammar: Grammar) -> Result<(), ()> {
    let rule = grammar.rule(&rule_name).ok_or(())?;

    let history = History::default();

    let mut ctx = Context::new(input, rule_name, &grammar, &history);

    rule.expression().evaluate(&mut ctx)
  }
}
