use cmas_algos::clustering::{ClusteringBaseOnMinimizationAndQuartilDistance, ClusteringMethods};
use cmas_energy::{AmberEnergyComputer, EnergySystemState, PrmtopParser};
use cmas_metrics::TopologyDistanceComputer;
use cmas_topology::{topology_element::ElementIndex, AtomicSystem, SystemState};
use cmas_utils::error;
use core::error;
use std::fs;
use std::io::Write;
use std::{fs::File, path::Path};

fn get_ids(file_name: String) -> (usize, usize) {
    let file_splited: Vec<&str> = file_name.split(".").collect();
    let ids = file_splited[0];
    let ids: Vec<&str> = ids.split("-").collect();
    let r_id: usize = ids[0].parse().unwrap();
    let n_id: usize = ids[1].parse().unwrap();
    return (r_id, n_id);
}

#[test]
fn graph_clustering() {
    let pdb_str_path = "./assets/dialanine.pdb";
    let prmtop_str_path = "./assets/dialanine.prmtop";

    let pdb_path = Path::new(&pdb_str_path);
    let prmtop_path = Path::new(&prmtop_str_path);

    let mut system = AtomicSystem::load_system(pdb_path);
    system.groupe_bond();
    let prmtop_parser = PrmtopParser::from_file(&prmtop_str_path);

    let energy_computer = AmberEnergyComputer::from_parser(&prmtop_parser, &system);

    let mut clustering_element_index: Vec<ElementIndex> = Vec::new();
    clustering_element_index.push(ElementIndex::new(0,7));
    clustering_element_index.push(ElementIndex::new(0,19));

    // for element in system.iter_element() {
    //     clustering_element_index.push(element.get_index().clone());
    // }

    let clustering_distance_computer = TopologyDistanceComputer::new(clustering_element_index);
    let clustering_methode: ClusteringBaseOnMinimizationAndQuartilDistance =
        ClusteringBaseOnMinimizationAndQuartilDistance::new(clustering_distance_computer, 0.90);

    // --- Load states ---------------------------------------------------------
    //  Loading state from precomputed

    // Loading explorated states.

    let mut explored: Vec<(EnergySystemState, usize, usize)> = Vec::new();
    let explored_dir_path = Path::new("./tests/assets/explored/state/");
    let entries = fs::read_dir(explored_dir_path).unwrap();
    for entry in entries {
        let entry = entry.unwrap();
        // Get the filename as an OsString (OS-native string type)
        let filename = entry.file_name();

        let (r_id, n_id) = get_ids(filename.to_str().unwrap().to_string());

        let path = explored_dir_path.join(filename);
        let state = SystemState::from_state_file(&path);
        let energy = energy_computer.compute_energy_state(&mut system, &state);
        let new_estate = EnergySystemState::new(state, energy);

        explored.push((new_estate, r_id, n_id));
    }

    // Loading minimized states.

    let mut minimized: Vec<(EnergySystemState, usize, usize)> = Vec::new();
    let minimized_dir_path = Path::new("./tests/assets/minimized/state/");
    let entries = fs::read_dir(minimized_dir_path).unwrap();
    for entry in entries {
        let entry = entry.unwrap();
        // Get the filename as an OsString (OS-native string type)
        let filename = entry.file_name();
        let (r_id, n_id) = get_ids(filename.to_str().unwrap().to_string());
        let path = minimized_dir_path.join(filename);
        let state = SystemState::from_state_file(&path);
        let energy = energy_computer.compute_energy_state(&mut system, &state);
        let new_estate = EnergySystemState::new(state, energy);
        minimized.push((new_estate, r_id, n_id));
    }

    // Sort the nodes by node indexes.
    explored.sort_by(|a, b| a.2.cmp(&b.2));
    minimized.sort_by(|a, b| a.2.cmp(&b.2));

    let mut indexes: Vec<(usize, usize)> = Vec::new();
    let mut m: Vec<EnergySystemState> = Vec::new();
    let mut e: Vec<EnergySystemState> = Vec::new();
    for (i_m, i_e) in minimized.into_iter().zip(explored.into_iter()) {
        if i_m.1 != i_e.1 {
            error!("Wrong index");
        }
        if i_m.2 != i_e.2 {
            error!("wrong_index 2 ");
        }
        indexes.push((i_m.1, i_m.2));
        m.push(i_m.0);
        e.push(i_e.0);
    }

    let (clustering, n) = clustering_methode.cluster_by_index(&e, &m);

    // Save clusters results.

    let out_file = Path::new("/tmp/clustering.csv");

    if let Ok(mut fichier) = File::create(out_file) {
        for (c, index) in clustering.into_iter().zip(indexes) {
            _ = fichier.write(format!("{},{},{}\n", index.0, index.1, c).as_bytes());
        }
    }
}
