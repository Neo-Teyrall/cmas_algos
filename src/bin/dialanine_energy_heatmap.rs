use core::f64;
use std::{f64::consts::PI, fs::File, io::Write, path::Path};

use cmas_energy::{AmberEnergyComputer, PrmtopParser};
use cmas_minimizers::{Minimizer, SimpleMinimizer, domain::SystemDomain, sampler::{Sampler, SimpleGaussianSampler}};
use cmas_topology::{AtomicSystem, topology_element::ElementIndex};
use cmas_utils::{rand::{self, RngCore, SeedableRng}};

fn main() {
    let pdb_str_path = format!("{}/assets/dialanine.pdb", env!("CARGO_MANIFEST_DIR"));
    let prmtop_str_path = format!("{}/assets/dialanine.prmtop", env!("CARGO_MANIFEST_DIR"));
    
    let pdb_path = Path::new(&pdb_str_path);
    let _prmtop_path = Path::new(&prmtop_str_path);

    let phi_index = ElementIndex::new(0,7);
    let psi_index =     ElementIndex::new(0,19);

    let mut system = AtomicSystem::load_system(pdb_path);
    system.groupe_bond();

    // --- system --------------------------------------------------------------
    
    let prmtop_parser = PrmtopParser::from_file(&prmtop_str_path);

    // --- energy computer -----------------------------------------------------

    let energy_computer = AmberEnergyComputer::from_parser(&prmtop_parser, &system);
    println!("{system}");
    
    // --- Minimisera ----------------------------------------------------------

    let mut new_minimizer = SimpleMinimizer::new();

    new_minimizer.set_max_iteration(1000000);
    new_minimizer.set_max_consecutive_energy_fail(200);
    new_minimizer.set_max_consecutive_energy_fail(200);

    let minimizer: Box<dyn Minimizer> = Box::new(new_minimizer);

    // --- minimizer sampler ---------------------------------------------------
    
    let mut sampler_domain = SystemDomain::from_system(&system);
    sampler_domain.set_angle_radius(0.05);
    sampler_domain.set_length_radius(0.05);
    sampler_domain.set_dihedral_radius(0.3);
    
    let mut new_sampler = SimpleGaussianSampler::from_domain(sampler_domain);
    new_sampler.set_lock_length(true);
    new_sampler.set_lock_angle(true);
    new_sampler.set_lock_dihedral(false);
    println!("Sampler 1");
    println!("{new_sampler}");

    new_sampler.remove_index(&phi_index);
    new_sampler.remove_index(&psi_index);

    println!("Sampler 2");
    println!("{new_sampler}");

    let sampler: Box<dyn Sampler>  = Box::new(new_sampler);
    
    let mut rdgs: Box<dyn RngCore + Send + 'static> = Box::new(rand::rngs::SmallRng::from_os_rng());


    let resolution = 360;

    let mut energies :Vec<Vec<f64>> = Vec::with_capacity(resolution);


    let  pb = indicatif::ProgressBar::new(resolution as u64);
    let step = PI*2.0/resolution as f64;
    let ref_state = system.state();
    let mut phi_value = PI;
    for phi_i in 0..resolution {
        let mut e = Vec::with_capacity(resolution);

        let mut psi_value = -PI;
        for psi_i in 0..resolution {
            system.lock_element(&phi_index, false);
            system.lock_element(&psi_index, false);
            system.apply_state(&ref_state);
            let mut current_state = system.state();
            current_state.set_data_dihedral(phi_index.topology, phi_index.element, phi_value);
            current_state.set_data_dihedral(psi_index.topology, psi_index.element, psi_value);

            system.apply_state(&current_state);
            system.save_state(&current_state, Path::new(format!("/tmp/phi_psi_{phi_i}_{psi_i:0>2}.pdb").as_str()));
            system.lock_element(&phi_index, true);
            system.lock_element(&psi_index, true);
            
            let state = minimizer.minimize_state(&mut rdgs, &mut system, &energy_computer, sampler.as_ref(), &current_state);
            system.save_state(&state.state, Path::new(format!("/tmp/phi_psi_{phi_i}_{psi_i:0>2}_M.pdb").as_str()));

            e.push(state.energy);
            psi_value += step;
        }
        pb.inc(1);
        phi_value -= step;
        energies.push(e)
    }

    let out_path = Path::new("./dialanine.csv");
      if let Ok(mut fichier) = File::create(out_path) {
          let mut to_write = String::new();

          let mut phi_value = PI;
          
          let mut psi_value = -PI;
          to_write += "_";
          for _ in 0..energies.len(){

              to_write += format!(",{}", psi_value).as_str();
              psi_value += step;
          }
          to_write += "\n";
          
          for l in energies{
              to_write += format!("{}",phi_value).as_str();
              for e in l {
                  to_write += format!(",{}",e).as_str();
              }
              to_write += "\n";
              
              phi_value -= step;
          }
          _ = fichier.write_all(to_write.as_bytes());
        }

}
