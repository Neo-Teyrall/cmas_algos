use core::f64;
use std::usize;

use cmas_energy::EnergySystemState;
use cmas_metrics::TopologyDistanceComputer;
use cmas_utils::warning;

pub struct ClusteringBaseOnMinimizationAndQuartilDistance {
    dist_comp: TopologyDistanceComputer,
    distance_quartile: f64,
    minimal_cluster_size: usize,
}

impl ClusteringBaseOnMinimizationAndQuartilDistance {
    pub fn new(dist_comp: TopologyDistanceComputer, q: f64) -> Self {
        return Self {
            dist_comp,
            distance_quartile: q,
            minimal_cluster_size: 5,
        };
    }
    pub fn cluster_by_index(
        &self,
        raw_state: &Vec<EnergySystemState>,
        minimized_state: &Vec<EnergySystemState>,
    ) -> (Vec<usize>, usize) {
        println!("start");

        // estimate the node to node distance.
        let distance = self.quartile_distance(minimized_state);
        println!("quartil computed");
        // estimate the node proximity
        println!("compute groupe");
        let pb = indicatif::ProgressBar::new(raw_state.len() as u64);
        let mut groupes: Vec<Vec<usize>> = Vec::with_capacity(minimized_state.len());
        for (i, state_i) in minimized_state.iter().enumerate() {
            let mut state_groupes = Vec::new();
            for ((j, state_j), r_state_j) in
                minimized_state.iter().enumerate().zip(raw_state.iter())
            {
                if i == j {
                    continue;
                }
                let distance_to_minimized = self.dist_comp.distance(&state_i.state, &state_j.state);
                let distance_to_raw = self.dist_comp.distance(&state_i.state, &r_state_j.state);

                if distance_to_minimized < distance && distance_to_minimized <= distance_to_raw {
                    state_groupes.push(j);
                }
            }
            pb.inc(1);
            groupes.push(state_groupes);
        }
        println!("Groups Computed ");
        println!("Energy sorting. ");
        let mut sort_energy_index = Vec::from_iter(0..minimized_state.len());
        sort_energy_index.sort_by(|&a, &b| {
            minimized_state[a]
                .energy
                .total_cmp(&minimized_state[b].energy)
        });
        let mut is_grouped = vec![false; minimized_state.len()];

        println!("Compute clusters. ");

        let mut clustering_by_index = vec![usize::MAX; minimized_state.len()];
        let mut current_cluster = 0;
        for i in sort_energy_index {
            if !is_grouped[i] {
                let mut cluster = Vec::new();
                cluster = Self::recursive_grouping(i, &mut is_grouped, &groupes, cluster);
                //final_groupe.puseh(cluster);
                if cluster.len() <= self.minimal_cluster_size {
                    for i in cluster {
                        clustering_by_index[i] = usize::MAX;
                    }
                } else {
                    for i in cluster {
                        clustering_by_index[i] = current_cluster;
                    }
                    current_cluster += 1;
                }
            }
        }

        // Merge node that is not in a cluster.
        let mut change_to_cluster: Vec<(usize, usize)> = Vec::new();
        for (i, c) in clustering_by_index.iter().enumerate() {
            if *c == usize::MAX {
                let state = &minimized_state[i];
                let mut closest_cluster = usize::MAX;
                let mut distance = f64::MAX;
                for (j, s) in minimized_state.iter().enumerate() {
                    if clustering_by_index[j] != usize::MAX {
                        let new_distance = self.dist_comp.distance(&state.state, &s.state);
                        if new_distance < distance {
                            distance = new_distance;
                            closest_cluster = clustering_by_index[j];
                        }
                    }
                }
                if closest_cluster == usize::MAX {
                    warning!(
                        "impossible de trouver un cluster proche ({}, {})",
                        i,
                        closest_cluster
                    );
                }
                change_to_cluster.push((i, closest_cluster));
            }
        }

        for (i, c) in change_to_cluster {
            clustering_by_index[i] = c;
        }

        println!("Finished !");
        return (clustering_by_index, current_cluster);
    }

    fn recursive_grouping(
        i: usize,
        is_grouped: &mut Vec<bool>,
        groupes: &Vec<Vec<usize>>,
        mut current_cluter: Vec<usize>,
    ) -> Vec<usize> {
        if !is_grouped[i] {
            current_cluter.push(i);
            is_grouped[i] = true;
        } else {
            return current_cluter;
        }

        for j in &groupes[i] {
            current_cluter =
                Self::recursive_grouping(j.clone(), is_grouped, groupes, current_cluter);
        }

        return current_cluter;
    }

    fn quartile_distance(&self, states: &Vec<EnergySystemState>) -> f64 {
        let mut distance: Vec<f64> = Vec::with_capacity(states.len());
        let pb = indicatif::ProgressBar::new(states.len() as u64);
        for i in 0..states.len() {
            let state_i = &states[i];
            let mut distance_ij = f64::MAX;
            for j in 0..states.len() {
                if i == j {
                    continue;
                }
                let state_j = &states[j];
                let new_distance = self.dist_comp.distance(&state_i.state, &state_j.state);
                if new_distance < distance_ij {
                    distance_ij = new_distance;
                }
            }
            distance.push(distance_ij);
            pb.inc(1);
        }

        distance.sort_by(|a, b| a.total_cmp(b));
        return distance[((distance.len() - 1) as f64 * self.distance_quartile) as usize];
    }
}
