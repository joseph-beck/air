//! Parser

use crate::{
  peg::{context::ContextBuilder, error::ParserError, grammar::Grammar, history::History, packrat::Packrat},
  tree::cst::Tree,
};

pub struct Parser {}

impl Parser {
  pub fn new() -> Self {
    Self {}
  }

  pub fn parse(&self, input: String, rule_name: String, grammar: Grammar) -> ParserResult {
    let rule = grammar
      .rule(&rule_name)
      .ok_or(ParserError::RuleNotFound(rule_name.to_string()))?;

    let history = History::default();

    let packrat = Packrat::default();

    let mut ctx = ContextBuilder::new(&grammar, &history, &packrat)
      .input(input)
      .position(0)
      .choice_depth(0)
      .current_rule(rule_name)
      .build();

    rule.expression().evaluate(&mut ctx)
  }
}

impl Default for Parser {
  fn default() -> Self {
    Self::new()
  }
}

pub type ParserResult = Result<Tree, ParserError>;
