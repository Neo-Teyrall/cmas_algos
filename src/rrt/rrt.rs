use cmas_energy::{AmberEnergyComputer, EnergySystemState};
use cmas_metrics::TopologyDistanceComputer;
use cmas_minimizers::sampler::Sampler;
use cmas_topology::AtomicSystem;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use crate::rrt::RRTGraph;

use super::rrt_region::RRTRegion;

pub struct RRT {
    n_n_distance_step: f64,
    // graphs: Vec<RRTGraph>,
    regions: Vec<RRTRegion>,

    // graph_sampler: Vec<Box<dyn Sampler>>,
    max_iteration: usize,
    max_energy: f64,
    max_fail: usize,
    current_iteration: usize,
}

impl RRT {
    pub fn new(step: f64) -> Self {
        return Self {
            n_n_distance_step: step,
            //graphs: Vec::new(),
            regions: Vec::new(),
            //graph_sampler: Vec::new(),
            max_iteration: 1000,
            max_energy: 100.0,
            max_fail: 20,
            current_iteration: 0,
        };
    }

    // --- setter and getter ---------------------------------------------------

    pub fn set_max_energy(&mut self, max_energy: f64) -> () {
        self.max_energy = max_energy;
    }

    pub fn get_max_energy(&self) -> f64 {
        return self.max_energy;
    }

    pub fn set_max_iteration(&mut self, max_iteration: usize) {
        self.max_iteration = max_iteration;
    }

    pub fn set_step(&mut self, step: f64) {
        self.n_n_distance_step = step;
        for i in self.regions.iter_mut(){
            i.step = step;
        }
    }

    pub fn get_step(&self) -> f64 {
        return self.n_n_distance_step;
    }

    // --- Initialisaton  ------------------------------------------------------

    pub fn reset(&mut self) {
        // self.graphs = Vec::new();
        self.regions = Vec::new();
        self.current_iteration = 0;
        // self.graph_sampler = Vec::new();
    }

    pub fn set_roots(&mut self, roots: Vec<(EnergySystemState, Box<dyn Sampler>)>) {
        self.reset();
        println!("nombre de root: {}", roots.len());
        self.add_roots(roots);
    }

    pub fn add_root(&mut self, root: (EnergySystemState, Box<dyn Sampler>)) {
        let graph = RRTGraph::new_from_data(root.0);
        self.regions.push(RRTRegion {
            max_energy: self.max_energy,
            step: self.n_n_distance_step,
            graph,
            sampler: root.1,
            max_node_extension_fail: self.max_fail,
        });
        // self.graphs.push(graph);
        // self.graph_sampler.push(root.1);
    }

    pub fn add_roots(&mut self, roots: Vec<(EnergySystemState, Box<dyn Sampler>)>) {
        for root in roots {
            self.add_root(root);
        }
    }

    /// check if all the graph are locked.
    fn graphs_are_locked(&self) -> bool {
        for r in &self.regions {
            if !r.graph.is_locked() {
                return false;
            }
        }
        return false;
    }

    /// check if the run has to continue.
    fn continue_run(&self) -> bool {
        if self.graphs_are_locked() {
            println!("");
            println!("");
            println!("");
            println!("- - - - - all_graphs are locked");
            return false;
        }

        if self.max_iteration < self.current_iteration {
            println!("");
            println!("");
            println!("");
            println!("- - - - - all_iteration_passes");
            return false;
        }

        return true;
    }

    /// extract all the datas from the node resulting in the clearing of  the
    /// data.
    pub fn extract_datas(&mut self) -> Vec<EnergySystemState> {
        let out = self.extract_data_by_root().into_iter().flatten().collect();
        return out;
    }

    pub fn extract_data_by_root(&mut self) -> Vec<Vec<EnergySystemState>> {
        let mut out: Vec<Vec<EnergySystemState>> = Vec::new();
        let regions = std::mem::take(&mut self.regions);
        for mut r in regions {
            out.push(r.graph.extracts_data());
        }

        return out;
    }

    /// launch the algo
    pub fn run(
        &mut self,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        distance_computer: &TopologyDistanceComputer,
        rdg: &mut dyn cmas_utils::rand::RngCore,
    ) {
        let (pb_iteration, pb_node, pb_graph) = self.init_pb();

        while self.continue_run() {
            self.update_pb(&pb_iteration, &pb_node, &pb_graph);

            for current_graph in 0..self.regions.len() {
                if self.regions[current_graph].graph.is_locked() {
                    continue;
                }

                self.iteration(
                    system,
                    energy_computer,
                    distance_computer,
                    rdg,
                    current_graph,
                );
            }
            self.current_iteration += 1;
        }
    }

    /// add a node to a tree
    pub fn iteration(
        &mut self,
        system: &mut AtomicSystem,
        energy_computer: &AmberEnergyComputer,
        distance_computer: &TopologyDistanceComputer,
        rdg: &mut dyn cmas_utils::rand::RngCore,
        region_index: usize,
    ) {
        if let Some((closest_node_index, state)) =
            self.regions[region_index].iteration(rdg, system, distance_computer, energy_computer)
        {
            let mut close_to_a_region = false;

            // verify if the state in not closes to an other region
            for region_j in 0..self.regions.len() {
                if region_index == region_j {
                    continue;
                }
                let max_distance = self.regions[region_j]
                    .step
                    .max(self.regions[region_index].step);
                if self.regions[region_j].too_close(&state, distance_computer, max_distance) {
                    close_to_a_region = true;
                    self.regions[region_index].add_fail(closest_node_index);
                    break;
                }
            }

            // if the system in not closes to the other region the node is add
            // to the regions
            if !close_to_a_region {
                self.regions[region_index].add_node(state);
            }
        } // else {
            // no nods has been created
            //self.current_extension_fail += 1;
        // }
     
    }
    //     self.current_iteration += 1;
    // if let Some((closest_node_index, state)) = self.regions[region_i].iteration(
    //     rdg,
    //     system,
    //     distance_computer,
    //     energy_computer,
    // ) {

    //     let mut close_to_a_region = false;

    //     // verify if the state in not closes to an other region
    //     for region_j in 0..self.regions.len() {
    //         if region_i == region_j {
    //             continue;
    //         }
    //         let max_distance =
    //             self.regions[region_j].step.max(self.regions[region_i].step);
    //         if self.regions[region_j].too_close(&state, distance_computer, max_distance)
    //         {
    //             close_to_a_region = true;
    //             self.regions[region_i].add_fail(closest_node_index);
    //             break;
    //         }
    //     }

    // let rd_state = self.regions[region_index].iteration(rdg, system, distance_computer, energy_computer);
    // // generate random state
    // let random_state = self.graph_sampler[graph_index].sample(rdg, system);

    // // find closest file
    // let (closes_state, distance) =
    //     self.find_closest_states(graph_index, distance_computer, &random_state);

    // let interpolation_factor = (self.n_n_distance_step / distance).min(1.0);

    // let new_state = SystemState::from_interpolartion(
    //     &self.graphs[graph_index]
    //         .get_node(closes_state)
    //         .get_node_data()
    //         .state,
    //     &random_state,
    //     interpolation_factor,
    // );

    // let distance = distance_computer.distance(
    //     &self.graphs[graph_index]
    //         .get_node(closes_state)
    //         .get_node_data()
    //         .state,
    //     &new_state,
    // );

    // if distance < self.n_n_distance_step * 0.9 {
    //     self.graphs[graph_index].incrment_node_fail(closes_state, self.max_fail);
    //     return;
    // }

    // system.apply_state(&new_state);
    // let new_state_energy = energy_computer.compute_energy(&system);
    // let new_node_data = EnergySystemState::new(new_state, new_state_energy);

    // if self.max_energy < new_node_data.energy {
    //     self.graphs[graph_index].incrment_node_fail(closes_state, self.max_fail);
    //     return;
    // }

    // let new_node = RRTNode::new(new_node_data);

    // if self.is_valid(&new_node, graph_index, distance_computer) {
    //     self.graphs[graph_index].add_node(new_node);
    // } else {
    //     self.graphs[graph_index].incrment_node_fail(closes_state, self.max_fail);
    // }
    // }

    // /// find the closet states in the givens graph
    //  fn find_closest_states(
    //     &mut self,
    //     graph_index: usize,
    //     distance_computer: &TopologyDistanceComputer,
    //     state: &SystemState,
    // ) -> (usize, f64) {
    //     let graph = &self.regions[graph_index].graph;
    //     let mut close_node = graph.get_node(0);
    //     let mut distance = distance_computer.distance(&close_node.get_node_data().state, state);
    //     for node in graph.iter_node() {
    //         if node.is_lock() {
    //             continue;
    //         }
    //         let current_distance = distance_computer.distance(&node.get_node_data().state, state);

    //         if current_distance < distance {
    //             distance = current_distance;
    //             close_node = node;
    //         }
    //     }
    //     return (close_node.get_index(), distance);
    // }

    // /// Check if node is valide
    // fn is_valid(
    //     &self,
    //     new_node: &RRTNode,
    //     current_component: usize,
    //     distance_computer: &TopologyDistanceComputer,
    // ) -> bool {
    //     for g_index in 0..self.regions.len() {
    //         if g_index == current_component {
    //             continue;
    //         }
    //         if self.too_close(new_node, &self.regions[g_index].graph, distance_computer) {
    //             return false;
    //         }
    //     }
    //     return true;
    // }

    // /// check if the node in too close to the graph
    // fn too_close(
    //     &self,
    //     node: &RRTNode,
    //     graph: &RRTGraph,
    //     distance_computer: &TopologyDistanceComputer,
    // ) -> bool {
    //     for n in graph.iter_node() {
    //         if distance_computer.distance(&node.get_node_data().state, &n.get_node_data().state)
    //             < self.n_n_distance_step
    //         {
    //             return true;
    //         }
    //     }
    //     return false;
    // }

    fn init_pb(&self) -> (ProgressBar, ProgressBar, ProgressBar) {
        let mpb = MultiProgress::new();
        let pb_iteration = ProgressBar::new(self.max_iteration as u64);
        pb_iteration.set_style(
            ProgressStyle::with_template(
                "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}",
            )
            .unwrap(),
        );

        let pb_node = ProgressBar::new(self.regions.len() as u64);
        pb_node.set_style(
            ProgressStyle::with_template(
                "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}",
            )
            .unwrap(),
        );
        let pb_graph = ProgressBar::new(self.regions.len() as u64);
        pb_graph.set_style(
            ProgressStyle::with_template(
                "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}",
            )
            .unwrap(),
        );

        let pb_iteration = mpb.add(pb_iteration);
        let pb_node = mpb.add(pb_node);
        let pb_graph = mpb.add(pb_graph);

        return (pb_iteration, pb_node, pb_graph);
    }

    fn update_pb(&self, pb_iteration: &ProgressBar, pb_node: &ProgressBar, pb_graph: &ProgressBar) {
        pb_iteration.set_position(self.current_iteration as u64);
        {
            let mut n_blocked = 0;
            let mut n_node = 0;
            let mut n_graph = 0;
            for r in &self.regions {
                n_blocked += r.graph.get_n_locked_node();
                n_node += r.graph.get_n_node();
                if r.graph.is_locked() {
                    n_graph += 1;
                }
            }

            pb_node.set_length(n_node as u64);
            pb_node.set_position(n_blocked as u64);
            pb_graph.set_position(n_graph);
        }
    }
}
