use cmas_energy::EnergySystemState;
use crate::rrt::rrt_node::RRTNode;

// a unicompenent graph
pub struct RRTGraph {
    nodes: Vec<RRTNode>,
    n_locked_node: usize,
}

impl RRTGraph {

    pub fn new_from_data(data: EnergySystemState) -> Self {
        let mut new_node = RRTNode::new(data);
        new_node.set_index(0);

        return Self {
            nodes: vec![new_node],
            n_locked_node: 0,
        };
    }


    pub fn new_from_node(mut node: RRTNode) -> Self {
        node.set_index(0);
        return Self {
            nodes: vec![node],
            n_locked_node: 0,
        };
    }

    pub fn extracts_data(&mut self) -> Vec<EnergySystemState> {
        let mut out : Vec<EnergySystemState> = Vec::new();
        while let Some(node) = self.nodes.pop() {
            out.push(RRTNode::extract_data(node));
        }

        out.reverse();
        return out;
    }

    pub fn incrment_node_fail(&mut self, index: usize, max_fail: usize){
        self.nodes[index].increment_fail();
        if self.nodes[index].try_lock(max_fail){
            self.n_locked_node += 1;
        }
        
    }
    pub fn get_node(&self, index: usize) -> &RRTNode {
        return &self.nodes[index];
    }

    /// iter throu all the node of a component
    pub fn iter_node(&self) -> impl Iterator<Item = &RRTNode> {
        return self.nodes.iter();
    }

    pub fn iter_mut_node(&mut self) -> impl Iterator<Item = &mut RRTNode> {
        return self.nodes.iter_mut();
    }
    pub fn add_node_from_data(&mut self, data: EnergySystemState){
        let node = RRTNode::new(data);
        self.add_node(node);
    }

    /// ajoute un noeud dans un composant donnée
    pub fn add_node(&mut self, mut node: RRTNode) {
        let index = self.nodes.len();
        node.set_index(index);

        self.nodes.push(node);
    }

    pub fn is_locked(&self) -> bool{
        if self.n_locked_node >= self.nodes.len(){
            return  true;
        }
        return  false;

    }

    pub fn get_n_node(&self) -> usize{
        return self.nodes.len();
    }

    pub fn get_n_locked_node(&self) -> usize {
        return self.n_locked_node;
    }




}
