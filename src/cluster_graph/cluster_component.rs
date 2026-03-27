pub struct ClusterComponent{
    pub nodes: Vec<usize>,
}

impl ClusterComponent{
    pub fn new() -> Self {
        return Self { nodes: Vec::new() };
    }
}
