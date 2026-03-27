
use std::{path::Path};

use cmas_algos::{ rrt::{RRT}};
use cmas_energy::{AmberEnergyComputer, EnergySystemState, PrmtopParser};
use cmas_metrics::TopologyDistanceComputer;
use cmas_minimizers::{domain::SystemDomain, sampler::{DomainedSampler, Sampler}};
use cmas_topology::AtomicSystem;
use cmas_utils::{print_title, rand};

#[test]
fn rrt_build() {
    let mut rrt = RRT::new(5.0);

    print_title!("Creat systeme");
    let mut system = AtomicSystem::load_system("./tests/data/tri_ala.pdb");
    system.save(&Path::new("/tmp/rrt_first.pdb"));
    print_title!("Creat prmtop");
    let prmtop = PrmtopParser::from_file("./tests/data/tri_ala.prmtop");

    print_title!("Energy computer");
    let eneregy_computer = AmberEnergyComputer::from_parser(&prmtop, &system);

    let mut vec = Vec::new();
    for bond in system.iter_element(){
        vec.push(bond.get_index().clone());
    }

    print_title!("Distance Computer");
    let distance_computer = TopologyDistanceComputer::new(vec);

    print_title!("Domain");
    let mut domain = SystemDomain::from_system(&system);

    domain.set_angle_radius(0.2);
    domain.set_dihedral_radius(3.0);
    domain.set_length_radius(0.1);
    println!("domain: {}", domain);

    print_title!("Sampler");
    let mut  sampler = DomainedSampler::from_domain(domain);
    sampler.set_lock_dihedral(false);
    let sampler : Box<dyn Sampler>= Box::new(sampler);
    println!("Sampler : {}", sampler);
    print_title!("rdg");
    let mut  rdg : Box<dyn rand::RngCore>= Box::new(cmas_utils::rand::rng());

    print_title!("Root energy");
    let root_energy = eneregy_computer.compute_energy(&system);
    let root = system.state();
    let data = EnergySystemState::new(root, root_energy);
    print_title!("Add root");
    rrt.add_root((data, sampler));

    print_title!("run");
    rrt.run(&mut system, &eneregy_computer, &distance_computer, &mut rdg);

    let mut datas = rrt.extract_datas();
    let mut states = Vec::new();
    while let Some(state) = datas.pop(){
        states.push(state.state);
    }

    system.save_states(&states, Path::new("/tmp/rrt.pdb"));
}
