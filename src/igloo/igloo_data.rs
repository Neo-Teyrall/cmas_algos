use cmas_energy::EnergySystemState;

pub struct IGLOOData {
    pub data: EnergySystemState,
    pub iteration_id: usize,
    pub root_id: usize,
    pub cluster: usize,
}

impl Clone for IGLOOData {
    fn clone(&self) -> Self {
        return Self {
            data: self.data.clone(),
            iteration_id: self.iteration_id,
            root_id: self.iteration_id,
            cluster: self.cluster,
        };
    }
}

impl IGLOOData {
    pub fn new(state: EnergySystemState) -> Self {
        return Self {
            data: state,
            root_id: usize::MAX,
            cluster: usize::MAX,
            iteration_id: usize::MAX,
        };
    }
}
