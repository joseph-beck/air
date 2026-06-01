#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Artifact {
  Ch(usize, usize, String),
}

#[derive(Debug, Clone)]
pub struct History {
  artifacts: Vec<Artifact>,
}

impl History {
  pub fn new() -> Self {
    Self { artifacts: Vec::new() }
  }

  pub fn preserve(&mut self, artifact: Artifact) {
    self.artifacts.push(artifact);
  }

  pub fn prod(&mut self, artifact: Artifact) -> bool {
    !self.artifacts.contains(&artifact)
  }

  pub fn clear(&mut self) {
    self.artifacts.clear();
  }
}

impl Default for History {
  fn default() -> Self {
    Self::new()
  }
}
