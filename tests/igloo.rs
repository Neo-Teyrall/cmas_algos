use cmas_algos::{
    clustering::{
        ClusteringBaseOnMinimizationAndQuartilDistance, ClusteringMethods, SimpleDistanceClustering,
    },
    igloo::IGLOO,
    rrt::RRT,
};
use cmas_energy::{AmberEnergyComputer, PrmtopParser};
use cmas_metrics::TopologyDistanceComputer;
use cmas_minimizers::{
    Minimizer, SimpleMinimizer, domain::SystemDomain, sampler::{DomainedSampler, LatinHypercubeSampling, Sampler, SimpleGaussianSampler}
};
use cmas_topology::{topology_element::ElementIndex, AtomicSystem};
use cmas_utils::{
    nalgebra::Vector3,
    rand::{self, RngCore, SeedableRng},
};
use core::f64;
use std::path::Path;

#[test]
fn igloo() {
    // let pdb_path_string = "./tests/data/tri_ala.pdb";
    // let prmtop_path_string = "./tests/data/tri_ala.prmtop";

    let pdb_path_string = "./assets/dialanine.pdb";
    let prmtop_path_string = "./assets/dialanine.prmtop";
    let n_thread: usize = 6;

    let pdb_path = Path::new(pdb_path_string);
    //let prmtop_path = Path::new(prmtop_path_string);

    // --- Systems -------------------------------------------------------------
    let mut systems: Vec<AtomicSystem> = Vec::new();
    for _ in 0..n_thread {
        let new_system = AtomicSystem::load_system(&pdb_path);
        systems.push(new_system);
    }

    // --- EnergyComputer ------------------------------------------------------

    let mut energy_computers: Vec<AmberEnergyComputer> = Vec::new();

    let prmtop_parser = PrmtopParser::from_file(&prmtop_path_string);

    for i in 0..n_thread {
        let new_energy_computer = AmberEnergyComputer::from_parser(&prmtop_parser, &systems[i]);
        energy_computers.push(new_energy_computer);
    }

    // --- Distance Computer ----------------------------------------------------

    let mut distance_computers: Vec<TopologyDistanceComputer> = Vec::new();

    for i in 0..n_thread {
        let mut bonds_index: Vec<ElementIndex> = Vec::new();
        for bond in systems[i].iter_element() {
            bonds_index.push(bond.get_index().clone());
        }

        let new_distance_computer = TopologyDistanceComputer::new(bonds_index);
        distance_computers.push(new_distance_computer);
    }

    // --- Minimizers ----------------------------------------------------------

    let mut minimizers: Vec<Box<dyn Minimizer>> = Vec::new();

    for _ in 0..n_thread {
        let mut new_minimizer = SimpleMinimizer::new();

        new_minimizer.set_max_iteration(100000);
        new_minimizer.set_max_consecutive_energy_fail(200);
        new_minimizer.set_max_consecutive_energy_fail(200);

        minimizers.push(Box::new(new_minimizer));
    }

    // --- Large Domain Sampler  -----------------------------------------------

    let mut large_sampler_domain = SystemDomain::from_system(&systems[0]);
    large_sampler_domain.set_dihedral_radius(f64::consts::PI - 0.1);
    large_sampler_domain.set_length_radius(0.0001);
    large_sampler_domain.set_angle_radius(0.0001);
    large_sampler_domain.set_translation_radius(Vector3::new(0.1, 0.1, 0.1));
    large_sampler_domain.set_orientation_radius(0.1);

    let mut large_domain_index: Vec<ElementIndex> = Vec::new();
    for element in systems[0].iter_element() {
        large_domain_index.push(element.get_index().clone());
    }
    let large_sampler: LatinHypercubeSampling =
        LatinHypercubeSampling::new(large_sampler_domain, large_domain_index);

    // --- UniformSampler ------------------------------------------------------
    let mut samplers: Vec<Box<dyn Sampler>> = Vec::new();
    for i in 0..n_thread {
        let mut sampler_domain = SystemDomain::from_system(&systems[i]);

        sampler_domain.set_dihedral_radius(f64::consts::PI);

        let mut new_sampler = SimpleGaussianSampler::from_domain(sampler_domain);
        new_sampler.set_dihedral_sigma(0.2);
        new_sampler.set_lock_dihedral(false); 
        samplers.push(Box::new(new_sampler));
    }

    // --- Clustering Methode --------------------------------------------------
    let mut clustering_element_index: Vec<ElementIndex> = Vec::new();

    for element in systems[0].iter_element() {
        if (element.get_element_index() == 7) || (element.get_element_index() == 19){
            clustering_element_index.push(element.get_index().clone());
        }
    }
    let clustering_distance_computer = TopologyDistanceComputer::new(clustering_element_index);
    let clustering_methode: ClusteringMethods = ClusteringMethods::GraphMinimizedDistance(
        ClusteringBaseOnMinimizationAndQuartilDistance::new(clustering_distance_computer, 0.90),
    );

    // let clustering_methode: ClusteringMethods = ClusteringMethods::SimpleDistance(
    //     SimpleDistanceClustering::new(15.0,clustering_distance_computer),
    // );


    // --- random generator ----------------------------------------------------
    let mut rdgs: Vec<Box<dyn RngCore + Send + 'static>> = Vec::new();
    for _ in 0..n_thread {
        rdgs.push(Box::new(rand::rngs::SmallRng::from_os_rng()));
    }
    
    let mut rrt = RRT::new(3.);
    rrt.set_max_energy(200.0);
    rrt.set_max_iteration(200);
    let mut igloo = IGLOO::new(
        systems,
        energy_computers,
        distance_computers,
        minimizers,
        large_sampler,
        samplers,
        clustering_methode,
        rrt,
        rdgs,
    );

    igloo.set_out_directory("/tmp/IGLOO_test".to_string());
    igloo.run();
}
