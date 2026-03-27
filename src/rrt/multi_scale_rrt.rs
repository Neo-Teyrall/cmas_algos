use cmas_energy::{AmberEnergyComputer, EnergySystemState};
use cmas_metrics::TopologyDistanceComputer;
use cmas_minimizers::sampler::Sampler;
use cmas_topology::AtomicSystem;
use cmas_utils::rand::RngCore;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use super::{RRTGraph, RRTRegion};

/// MultiScaleRRt is an structures that contain multiple RRTRegion and
/// iteratively execute exploration of each ones and take attention that the
/// RRT region Does not explore the same location twice. .
pub struct MultiScaleRRT {
    regions: Vec<RRTRegion>,
    max_iteration: usize,
    max_extension_fail: usize,
    current_extension_fail: usize,
    current_iteration: usize,
}

impl MultiScaleRRT {

    /// The basic constructor. 
    pub fn new() -> Self {
        return Self {
            regions: Vec::new(),
            max_iteration: 200,
            max_extension_fail: 300,
            current_extension_fail: 0,
            current_iteration: 0,
        };
    }

    // --- Setter ang getter ---------------------------------------------------

    pub fn set_max_iteration(&mut self, max_iteration: usize) -> () {
        self.max_iteration = max_iteration;
    }

    pub fn set_max_extension_fail(&mut self, max_extension_fail: usize) -> () {
        self.max_extension_fail = max_extension_fail;
    }

    // --- Regions -------------------------------------------------------------


    pub fn reset(&mut self) {
        self.regions = Vec::new();
        self.current_iteration = 0;
        self.current_extension_fail = 0;
    }

    pub fn extract_datas(&mut self) -> Vec<EnergySystemState> {
        let out = self.extract_data_by_root().into_iter().flatten().collect();
        return out;
    }

    pub fn extract_data_by_root(&mut self) -> Vec<Vec<EnergySystemState>>{
        let mut out : Vec<Vec<EnergySystemState>> = Vec::new();
        let regions = std::mem::take(&mut self.regions);
        for mut r in regions {
            out.push(r.graph.extracts_data());
        }

        self.regions = Vec::new();
        return out;
    }

    pub fn add_region(
        &mut self,
        state: EnergySystemState,
        sampler: Box<dyn Sampler>,
        max_enregy: f64,
        step: f64,
        max_node_extension_fail: usize,
    ) {
        let graph = RRTGraph::new_from_data(state);

        self.regions.push(RRTRegion {
            max_energy: max_enregy,
            step: step,
            graph: graph,
            sampler: sampler,
            max_node_extension_fail: max_node_extension_fail,
        });
    }

    pub fn add_regions(
        &mut self,
        regions: Vec<(EnergySystemState, Box<dyn Sampler>, f64, f64, usize)>,
    ) {
        self.reset();
        for region in regions {
            self.add_region(region.0, region.1, region.2, region.3, region.4);
        }
    }

    // --- Run -----------------------------------------------------------------

    pub fn run(
        &mut self,
        rdg: &mut dyn RngCore,
        system: &mut AtomicSystem,
        distance_computer: &TopologyDistanceComputer,
        energy_computer: &AmberEnergyComputer,
    ) {
        self.current_extension_fail = 0;
        self.current_iteration = 0;
        // initalize pb bar
        let (pb_iteration, pb_node, pb_graph) = self.init_pb();

        while self.continue_run() {
            // update progress bar
            self.update_pb(&pb_iteration, &pb_node, &pb_graph);

            for region_i in 0..self.regions.len() {
                // is the graph valide,
                if self.regions[region_i].graph.is_locked() {
                    continue;
                }

                // generate a node and get is closest_node_index
                if let Some((closest_node_index, state)) = self.regions[region_i].iteration(
                    rdg,
                    system,
                    distance_computer,
                    energy_computer,
                ) {
                    let mut close_to_a_region = false;

                    // verify if the state in not closes to an other region
                    for region_j in 0..self.regions.len() {
                        if region_i == region_j {
                            continue;
                        }
                        let max_distance =
                            self.regions[region_j].step.max(self.regions[region_i].step);
                        if self.regions[region_j].too_close(&state, distance_computer, max_distance)
                        {
                            close_to_a_region = true;
                            self.regions[region_i].add_fail(closest_node_index);
                            break;
                        }
                    }

                    // if the system in not closes to the other region the node is add to the regions
                    if !close_to_a_region {
                        self.regions[region_i].add_node(state);
                    }
                } else {
                    // no nods has been created
                    self.current_extension_fail += 1;
                }
            }
            self.current_iteration += 1;
        }
    }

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

    /// check if the run has to continue.
    fn continue_run(&self) -> bool {
        if self.graphs_are_locked() {
            println!("- - - - - graphs are locked");
            return false;
        }

        if self.max_iteration < self.current_iteration {
            return false;
        }

        if self.max_extension_fail <= self.current_extension_fail {
            return false;
        }

        return true;
    }

    fn graphs_are_locked(&self) -> bool {
        for region in &self.regions {
            if !region.graph.is_locked() {
                return false;
            }
        }
        return false;
    }
}
