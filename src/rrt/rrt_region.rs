use cmas_energy::{AmberEnergyComputer, EnergySystemState};
use cmas_metrics::TopologyDistanceComputer;
use cmas_minimizers::sampler::Sampler;
use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::rand::RngCore;

use super::{RRTGraph, RRTNode};

/// RT region is RT algorithm apply to one region. 
pub struct RRTRegion {
    pub max_energy: f64,
    pub step: f64,
    pub graph: RRTGraph,
    pub sampler: Box<dyn Sampler>,
    pub max_node_extension_fail: usize,
}

impl RRTRegion {
    /// add a node to the RRT graphs. 
    pub fn add_node(&mut self, state: EnergySystemState) {
        let rrt_node = RRTNode::new(state);
        self.graph.add_node(rrt_node);
    }

    /// In agreement fails for the given node. 
    pub fn add_fail(&mut self, node_index: usize) {
        self.graph
            .incrment_node_fail(node_index, self.max_node_extension_fail);
    }

    /// Execute one iteration of RRT algorithm. 
    pub fn iteration(
        &mut self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        distance_computer: &TopologyDistanceComputer,
        energy_computer: &AmberEnergyComputer,
    ) -> Option<(usize, EnergySystemState)> {
        let rd_state = self.generate_random_state(rdg, system);

        let (closest_node, distance) = self.find_closest_states(distance_computer, &rd_state);

        if distance < self.step * 0.9 {
            // println!("RRT : region distance between the rd_state and the cl_node is too_short");
            self.add_fail(closest_node);
            return Option::None;
        }

        let new_state = self.interpolate_state(closest_node, distance, rd_state);

        let energy_state = energy_computer.compute_energy_state(system, &new_state);
        let new_state = EnergySystemState::new(new_state, energy_state);

        if !self.is_valide_node(&new_state) {
            
            self.add_fail(closest_node);
            return Option::None;
        }
        return Option::Some((closest_node, new_state));
    }

    /// generate a random state. 
    fn generate_random_state(
        &self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
    ) -> SystemState {
        let random_state = self.sampler.sample(rdg, system);
        return random_state;
    }

    /// find the closet states in the givens graph
    fn find_closest_states(
        &mut self,
        distance_computer: &TopologyDistanceComputer,
        state: &SystemState,
    ) -> (usize, f64) {
        let mut close_node = self.graph.get_node(0);
        let mut distance = distance_computer.distance(&close_node.get_node_data().state, state);
        for node in self.graph.iter_node() {
            if node.is_lock() {
                continue;
            }
            let current_distance = distance_computer.distance(&node.get_node_data().state, state);

            if current_distance < distance {
                distance = current_distance;
                close_node = node;
            }
        }
        return (close_node.get_index(), distance);
    }
    /// Interpolate between two states. 
    fn interpolate_state(
        &self,
        closest_node_index: usize,
        distance: f64,
        random_state: SystemState,
    ) -> SystemState {
        let interpolation_factor = (self.step / distance).min(1.0);
        let new_state = SystemState::from_interpolartion(
            &self
                .graph
                .get_node(closest_node_index)
                .get_node_data()
                .state,
            &random_state,
            interpolation_factor,
        );

        return new_state;
    }
    /// verify if the node is valide. 
    fn is_valide_node(&self, state: &EnergySystemState) -> bool {
        if self.max_energy < state.energy {
            //println!(" RRT : the energy of the new node is too hight");
            return false;
        }
        return true;
    }

    /// check if the node in too close to the graph
    pub fn  too_close(
        &self,
        node: &EnergySystemState,
        distance_computer: &TopologyDistanceComputer,
        distance: f64,
    ) -> bool {
        for n in self.graph.iter_node() {
            if distance_computer.distance(&node.state, &n.get_node_data().state) < distance {
                return true;
            }
        }
        return false;
    }
}
