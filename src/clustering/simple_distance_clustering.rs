use std::usize;

use cmas_energy::EnergySystemState;
use cmas_metrics::TopologyDistanceComputer;

pub struct SimpleDistanceClustering {
    distance: f64,
    distance_computer: TopologyDistanceComputer,
}

impl SimpleDistanceClustering {
    pub fn new(distance: f64, distance_computer: TopologyDistanceComputer) -> Self {
        return Self {
            distance,
            distance_computer,
        };
    }

    pub fn compute_cluster(
        &self,
        mut states: Vec<EnergySystemState>,
    ) -> Vec<Vec<EnergySystemState>> {
        states.sort_by(|a, b| a.energy.total_cmp(&b.energy));

        let (mut clusters, n_cluster) = self.compute_cluster_index(&states);
        let mut out: Vec<Vec<EnergySystemState>> = Vec::new();

        for _ in 0..n_cluster {
            out.push(Vec::new());
        }

        while 0 < states.len() {
            let state = states.pop().unwrap();
            let cluster = clusters.pop().unwrap();
            out[cluster].insert(0,state);
        }

        return out;
    }

    pub fn compute_cluster_index(&self, states: &Vec<EnergySystemState>) -> (Vec<usize>, usize) {
        println!("filter");
        let mut energy_sorted_indexes = Vec::from_iter(0..states.len());

        let mut out: Vec<usize> = vec![usize::MAX; energy_sorted_indexes.len()];
        let mut n_cluster = 0;
        while 0 < energy_sorted_indexes.len() {

            let root = energy_sorted_indexes.remove(0);
            out[root] = n_cluster;
            
            let mut i = 0;
            while i < energy_sorted_indexes.len() {
                //println!("{} : {}", i, energy_sorted_indexes.len());
                if self
                    .distance_computer
                    .distance(&states[root].state, &states[energy_sorted_indexes[i]].state)
                    < self.distance
                {
                    out[energy_sorted_indexes[i]] = n_cluster;
                    energy_sorted_indexes.remove(i);
                } else {
                    i += 1;
                }
            }
            n_cluster += 1;
        }
        return (out, n_cluster);
    }
}
