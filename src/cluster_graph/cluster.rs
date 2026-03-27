use crate::cluster_graph::Node;
use crate::cluster_graph::ClusterComponent;

// use super::node::NodeData;

// pub struct Cluster {
//     nodes: Vec<Node>,
//     components: Vec<ClusterComponent>,
// }

// impl Cluster {

//     pub fn new() -> Self {
//         return Self {
//             nodes: Vec::new(),
//             components: Vec::new(),
//         };
//     }

//     /// iter throu all the node of a component
//     pub fn iter_node(&self) -> impl Iterator<Item = &Node> {
//         return self.nodes.iter();
//     }

//     /// iter throu all the node of a component
//     pub fn iter_component_node(&self, component: usize) -> impl Iterator<Item = &Node> {
//         return self.components[component].nodes.iter().map(move |&i| &self.nodes[i]);
//     }

//     /// ajout un noeud dans un nouveaux composant
//     pub fn add_root(&mut self, data: NodeData){
//         let mut new_node = Node::new(data);

//         let new_node_index = self.nodes.len();
//         new_node.set_index(new_node_index);
//         self.nodes.push(new_node);

//         let mut component = ClusterComponent::new();
//         component.nodes.push(new_node_index);
//         self.components.push(component);
//     }

//     /// ajoute un noeud dans un composant donnée
//     pub fn add_node(&mut self, data: NodeData, component: usize){
//         let mut new_node = Node::new(data);
//         let index = self.nodes.len();
//         new_node.set_index(index);
//         new_node.set_component(component);

//         self.nodes.push(new_node);
//         self.components[component].nodes.push(index);
//     }

//     /// ajoute un noeud en le connectand a un autres
//     pub fn extand_nodes(&mut self, reference: usize, other: NodeData){
//         self.add_node(other,self.nodes[reference].get_component());
//     }

//     /// joint two component.
//     pub fn joint_component(&mut self, component1: usize, component2: usize) {
//         if component1 < component2 {
//           self.joint_compo(component1, component2);
//         } else {
//             self.joint_compo(component2, component1);
//         }
//     }

//     fn joint_compo(&mut self, c_index_1: usize, c_index_2: usize){
//         let c2 = self.components.remove(c_index_2);
//         let start = self.components[c_index_1].nodes.len();
//         self.components[c_index_1].nodes.extend(c2.nodes);
//         for i in start..self.components[c_index_1].nodes.len(){
//             self.nodes[self.components[c_index_1].nodes[i]].set_component(c_index_1);
//         }
//     }
// }
