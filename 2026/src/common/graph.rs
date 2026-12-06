use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct Graph {
    pub vertices: HashSet<usize>,
    pub edges: HashMap<usize, HashSet<usize>>,
}

impl Graph {
    pub fn new() -> Graph {
        Graph {
            vertices: HashSet::new(),
            edges: HashMap::new(),
        }
    }

    pub fn add_edge(&mut self, v1: usize, v2: usize) {
        self.vertices.insert(v1);
        self.vertices.insert(v2);

        if let Some(edges) = self.edges.get_mut(&v1) {
            edges.insert(v2);
        } else {
            self.edges.insert(v1, HashSet::from([v2]));
        }

        if let Some(edges) = self.edges.get_mut(&v2) {
            edges.insert(v1);
        } else {
            self.edges.insert(v2, HashSet::from([v1]));
        }
    }
}
