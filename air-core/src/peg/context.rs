//! Context

use crate::peg::{error::ParserError, grammar::Grammar, history::History, packrat::Packrat};

pub struct Context<'a> {
  input: String,
  position: usize,
  choice_depth: usize,
  current_rule: String,
  grammar: &'a Grammar,
  history: &'a History,
  packrat: &'a Packrat,
}

impl<'a> Context<'a> {
  pub fn new(input: String, grammar: &'a Grammar, history: &'a History, packrat: &'a Packrat) -> Self {
    Self {
      input,
      position: 0,
      choice_depth: 0,
      current_rule: String::new(),
      grammar,
      history,
      packrat,
    }
  }

  pub fn input(&self) -> String {
    self.input.clone()
  }

  pub fn end_of_input(&self) -> Result<(), ParserError> {
    if self.position >= self.input.len() {
      return Err(ParserError::EndOfInput);
    }

    Ok(())
  }

  pub fn position(&self) -> usize {
    self.position
  }

  pub fn set_position(&mut self, position: usize) {
    self.position = position;
  }

  pub fn choice_depth(&self) -> usize {
    self.choice_depth
  }

  pub fn set_choice_depth(&mut self, choice_depth: usize) {
    self.choice_depth = choice_depth;
  }

  pub fn increment_choice_depth(&mut self) {
    self.choice_depth += 1;
  }

  pub fn current_rule(&self) -> String {
    self.current_rule.clone()
  }

  pub fn set_current_rule(&mut self, current_rule: String) {
    self.current_rule = current_rule;
  }

  pub fn grammar(&self) -> &'a Grammar {
    self.grammar
  }

  pub fn history(&self) -> &'a History {
    self.history
  }

  pub fn set_history(&mut self, history: &'a History) {
    self.history = history;
  }

  pub fn packrat(&self) -> &'a Packrat {
    self.packrat
  }

  pub fn set_packrat(&mut self, packrat: &'a Packrat) {
    self.packrat = packrat;
  }

  pub fn peek(&self) -> Option<char> {
    self.input.chars().nth(self.position)
  }

  pub fn advance(&mut self) -> Result<(), ParserError> {
    self.end_of_input()?;

    self.position += 1;

    Ok(())
  }
}

pub struct ContextBuilder<'a> {
  input: String,
  position: usize,
  choice_depth: usize,
  current_rule: String,
  grammar: &'a Grammar,
  history: &'a History,
  packrat: &'a Packrat,
}

impl<'a> ContextBuilder<'a> {
  pub fn new(grammar: &'a Grammar, history: &'a History, packrat: &'a Packrat) -> Self {
    Self {
      input: String::new(),
      position: 0,
      choice_depth: 0,
      current_rule: String::new(),
      grammar,
      history,
      packrat,
    }
  }

  pub fn input(mut self, input: String) -> Self {
    self.input = input;
    self
  }

  pub fn position(mut self, position: usize) -> Self {
    self.position = position;
    self
  }

  pub fn choice_depth(mut self, choice_depth: usize) -> Self {
    self.choice_depth = choice_depth;
    self
  }

  pub fn current_rule(mut self, current_rule: String) -> Self {
    self.current_rule = current_rule;
    self
  }

  pub fn grammar(mut self, grammar: &'a Grammar) -> Self {
    self.grammar = grammar;
    self
  }

  pub fn history(mut self, history: &'a History) -> Self {
    self.history = history;
    self
  }

  pub fn packrat(mut self, packrat: &'a Packrat) -> Self {
    self.packrat = packrat;
    self
  }

  pub fn build(self) -> Context<'a> {
    Context {
      input: self.input,
      position: self.position,
      choice_depth: self.choice_depth,
      current_rule: self.current_rule,
      grammar: self.grammar,
      history: self.history,
      packrat: self.packrat,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_context_new() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let ctx = Context::new("abc".to_string(), &grammar, &history, &packrat);
    assert_eq!(ctx.position(), 0);
    assert_eq!(ctx.input(), "abc".to_string());
  }

  #[test]
  fn test_context_end_of_input() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("abc".to_string(), &grammar, &history, &packrat);
    assert!(ctx.end_of_input().is_ok());

    ctx.set_position(2);
    assert!(ctx.end_of_input().is_ok());

    ctx.set_position(3);
    assert!(ctx.end_of_input().is_err());
  }

  #[test]
  fn test_context_peek() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let ctx = Context::new("abc".to_string(), &grammar, &history, &packrat);

    assert_eq!(ctx.peek(), Some('a'));
  }

  #[test]
  fn test_context_advance() {
    let grammar = Grammar::default();
    let history = History::default();
    let packrat = Packrat::default();
    let mut ctx = Context::new("abc".to_string(), &grammar, &history, &packrat);

    assert!(ctx.advance().is_ok());
    assert!(ctx.advance().is_ok());
    assert!(ctx.advance().is_ok());
    assert!(ctx.advance().is_err());
  }
}
