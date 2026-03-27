// use crate::{GraphComponent, Node, NodeData, NodeIndex};

// pub struct Graph {
//     components: Vec<GraphComponent>,
//     nodes: Vec<Node>,
// }

// impl Graph {
//     pub fn new() -> Self {
//         return Self {
//             components: Vec::new(),
//             nodes: Vec::new(),
//         };
//     }

//     pub fn add_roots(&mut self, data: NodeData) {
//         let node_index = self.add_node(data);
//         let new_component = GraphComponent::from_root(node_index);
//         self.components.push(new_component);
//     }

//     pub fn add_node(&mut self, data: NodeData) -> NodeIndex {
//         let mut new_node = Node::new(data);
//         let new_index = self.nodes.len();
//         new_node.set_index(new_index);
//         self.nodes.push(new_node);
//         return  new_index;
//     }

//     pub fn unsafe_joint_nodes(&mut self, node_index_1: NodeIndex, node_index_2: NodeIndex){
//         {
//             let node1 = &mut self.nodes[node_index_1];
//             node1.add_childs(node_index_2);
//         }
//         {
//             let node2 = &mut self.nodes[node_index_2];
//             node2.set_parent(node_index_1);
//         }
//     }

//     pub fn safe_joint_nodes(&mut self, node_index_1: NodeIndex, node_index_2: NodeIndex){
        
//     }
// }
