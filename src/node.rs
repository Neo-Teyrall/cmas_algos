
use cmas_energy::EnergySystemState;
pub type NodeIndex = usize;


pub struct Node {
    data : EnergySystemState,
    index: NodeIndex,
    parent: NodeIndex,
    childs: Vec<NodeIndex>,
}

impl Node {
    pub fn new(data:EnergySystemState) -> Self {
        return Self {
            data: data,
            index: usize::MAX,
            parent: usize::MAX,
            childs: Vec::new(),
        };
    }

    // --- Setter and getter ---------------------------------------------------

    pub fn set_index(&mut self, index: NodeIndex) {
        self.index = index;
    }

    pub fn set_parent(&mut self, parent: NodeIndex) {
        self.parent = parent;
    }

    pub fn add_childs(&mut self, child: NodeIndex) {
        self.childs.push(child);
    }

    pub fn remove_index(&mut self, child: NodeIndex) -> bool {
        if let Some(index) = self.childs.iter().position(|&x| x == child) {
            self.childs.remove(index);
            return true;
        } else {
            return false;
        }
    }

    pub fn get_data(&self) -> &EnergySystemState{
        return &self.data;
    }
}
