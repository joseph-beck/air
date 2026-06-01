pub enum Tree {
  Node(String, Vec<Tree>),
  Leaf(String),
}

impl Tree {
  pub fn new_node(name: String, children: Vec<Tree>) -> Self {
    Tree::Node(name, children)
  }

  pub fn new_leaf(value: String) -> Self {
    Tree::Leaf(value)
  }
}
