use cmas_energy::EnergySystemState;

pub struct RRTNode {
    data: EnergySystemState,
    index: usize,
    component: usize,
    n_extension_fail: usize,
    locked: bool,
}

impl RRTNode {
    pub fn new(data: EnergySystemState) -> Self {
        return Self {
            data,
            index: usize::MAX,
            component: usize::MAX,
            n_extension_fail: 0,
            locked: false,
        };
    }

    pub fn set_index(&mut self, index: usize){
        self.index = index;
    }

    pub fn set_component(&mut self, index: usize){
        self.component = index;
    }

    pub fn get_index(&self) -> usize{
        return self.index;

    }

    pub fn get_component(&self) -> usize{
        return self.component;
    }

    pub fn get_node_data(&self) -> &EnergySystemState{
        return &self.data;
    }

    pub fn extract_data(self) -> EnergySystemState{
        let RRTNode { data, .. } = self;
        return data;
    }

    pub fn is_lock(&self) -> bool{
        return self.locked;
    }

    pub fn increment_fail(&mut self) {
        return self.n_extension_fail += 1;
    }

    pub fn try_lock(&mut self, limite: usize) -> bool {
        if limite <= self.n_extension_fail{
            self.locked = true;
            return true;
        }
        return false;
    }

}
