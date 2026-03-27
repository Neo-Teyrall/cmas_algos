// use std::usize;

// use cmas_topology::SystemState;

// pub struct NodeData{
//     state: SystemState,
//     energy: f64,
// }

// pub struct Node {
//     data : NodeData,
//     index: usize,
//     component: usize,
// }

// impl Node {
//     pub fn new(data:NodeData) -> Self {
//         return Self {
//             data: data,
//             index: usize::MAX,
//             component: usize::MAX,
//         };
//     }

//     // --- Setter and getter ---------------------------------------------------

//     pub fn set_index(&mut self, index: usize) {
//         self.index = index;
//     }

//     pub fn set_component(&mut self, component: usize){
//         self.component = component;
//     }

//     pub fn get_index(&self) -> usize {
//         return self.index;
//     }

//     pub fn get_component(&self) -> usize {
//         return  self.component;
//     }
// }
