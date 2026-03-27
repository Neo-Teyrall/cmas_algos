use core::f64;

use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use cmas_energy::AmberEnergyComputer;
use cmas_energy::EnergySystemState;
use cmas_metrics::TopologyDistanceComputer;

use cmas_minimizers::domain::SystemDomain;
use cmas_minimizers::sampler::DomainedSampler;
use cmas_minimizers::{
    sampler::{LatinHypercubeSampling, Sampler},
    Minimizer,
};

use cmas_topology::{AtomicSystem, SystemState};
use cmas_utils::print_title;
use cmas_utils::rand::RngCore;
use crossbeam::channel::unbounded;
use indicatif::ProgressBar;
use indicatif::ProgressStyle;

use crate::clustering::ClusteringMethods;
use crate::igloo::igloo_data::IGLOOData;
use crate::rrt::RRT;

pub struct IGLOO {
    systems: Vec<AtomicSystem>,
    energy_computers: Vec<AmberEnergyComputer>,
    distance_computer: Vec<TopologyDistanceComputer>,
    minimizers: Vec<Box<dyn Minimizer>>,
    sampler: LatinHypercubeSampling,
    samplers: Vec<Box<dyn Sampler>>,
    clustering_methode: ClusteringMethods,
    rrt: RRT,
    rdg: Vec<Box<dyn RngCore + Send + 'static>>,
    out_directory: PathBuf,
}

impl IGLOO {
    pub fn new(
        systems: Vec<AtomicSystem>,
        energy_computers: Vec<AmberEnergyComputer>,
        distance_computer: Vec<TopologyDistanceComputer>,
        minimizers: Vec<Box<dyn Minimizer>>,
        sampler: LatinHypercubeSampling,
        samplers: Vec<Box<dyn Sampler>>,
        clustering_methode: ClusteringMethods,
        rrt: RRT,
        rdg: Vec<Box<dyn RngCore + Send + 'static>>,
    ) -> Self {
        return Self {
            systems,
            energy_computers,
            distance_computer,
            minimizers,
            sampler,
            samplers,
            clustering_methode,
            rrt,
            rdg,
            out_directory: PathBuf::from("./"),
        };
    }

    pub fn run(&mut self) {
        // Message de lancement.
        print_title!("0 - IGLOO Start");
        // Message de première étape.
        print_title!("1 - Starting Sampling");
        // génère cinquante états.
        let states = self
            .sampler
            .sample(&mut self.rdg[0], &mut self.systems[0], 50);

        // Estimez une distance entre les points.
        let mut d = self.smallest_distance_quartil(&states);
        d = d * 0.2;
        println!("Fisrt distance Set : {}", d);
        self.rrt.set_step(d);

        print_title!("Compute Energies");
        // Calculer l'énergie des États générés aléatoirement.
        let states = self.compute_energies(states);
        // Sauvegarder les États dans une structure propre à l'algorithme.
        let mut data_states: Vec<IGLOOData> = Vec::new();
        for (i, s) in states.into_iter().enumerate() {
            let mut new_data = IGLOOData::new(s);
            new_data.root_id = i;
            new_data.iteration_id = i;
            data_states.push(new_data);
        }

        // Sauvegarder les états échantillonnés.
        self.save_states(
            &data_states,
            &format!(
                "{}/iteration_0/{}",
                self.out_directory.to_str().unwrap(),
                "root".to_string()
            ),
        );

        print_title!("Minimize the initiate  states");

        // Minimiser les états échantillonnés.
        let m_states = self.minimize_state(&data_states);
        print_title!("Set the first exploring  domain");
        // Définir le domaine initial.
        let states = self.set_domain(m_states);

        let mut roots = states;
        let mut old_roots = Vec::new();

        for (i, element) in roots.iter().enumerate() {
            old_roots.push(IGLOOData {
                data: element.0.clone(),
                iteration_id: 0,
                root_id: i,
                cluster: i,
            });
        }

        print_title!("2 - Start iterartion");
        
        for iteration in 0..5 {
            // Create iteration directory.
            let mut out_iteration = self.out_directory.clone();
            out_iteration.push(format!("iteration_{}", iteration));

            println!("2 - {} Iteration =========================", iteration);
            ///// Exploration //////////////////////////////////////////////////
            println!("-- reset_rrt");
            self.rrt.reset();

            println!("-- set_root");
            self.rrt.set_roots(roots);

            println!("-- rrt run");
            self.rrt.run(
                &mut self.systems[0],
                &self.energy_computers[0],
                &self.distance_computer[0],
                &mut self.rdg[0],
            );

            // extract the explored nodes and the explored domain
            let (explored_nodes, explored_domains) = self.extract_explored_nodes();
            ////// Compute Domain //////////////////////////////////////////////
            for (i, domain) in explored_domains.iter().enumerate() {
                self.save_domain(
                    domain,
                    format!(
                        "{}/explored_domain/domain-{}.csv",
                        out_iteration.to_str().unwrap(),
                        i
                    )
                    .as_str(),
                    format!("{}-{}", iteration, i).as_str(),
                );
            }

            self.save_states(
                &explored_nodes,
                &format!(
                    "{}/{}",
                    out_iteration.to_str().unwrap(),
                    "explored".to_string()
                ),
            );

            ///// Minimization /////////////////////////////////////////////////

            let mut minimized_nodes = self.minimize_state(&explored_nodes);

            self.save_states(
                &minimized_nodes,
                &format!(
                    "{}/{}",
                    out_iteration.to_str().unwrap(),
                    "minimized".to_string()
                ),
            );

            minimized_nodes.sort_by(|a, b| a.data.energy.total_cmp(&b.data.energy));

            let max_energy = minimized_nodes.last().unwrap().data.energy;
            let min_energy = minimized_nodes.first().unwrap().data.energy;

            ///// Filter ///////////////////////////////////////////////////////

            let mut cluster = self.cluster(minimized_nodes, explored_nodes);

            //cluster_domain
            let mut cluster_domain: Vec<SystemDomain> = Vec::new();
            self.save_clustering(
                &cluster,
                format!("{}/clustering.csv", out_iteration.to_str().unwrap()).as_str(),
            );

            for states in &cluster {
                let mut new_domain = SystemDomain::from_state(&states.first().unwrap().data.state);
                for s in states {
                    new_domain.extend(&s.data.state);
                }
                cluster_domain.push(new_domain);
            }

            roots = Vec::new();

            self.cluster_analyse(&mut cluster, &mut old_roots);

            old_roots = Vec::new();

            for (i, (mut c, c_d)) in cluster
                .into_iter()
                .zip(cluster_domain.into_iter())
                .enumerate()
            {
                let root_data = c.remove(0);
                old_roots.push(root_data.clone());
                //root_data.root_id = i;
                self.save_state(&root_data, &format!("iteration_{}/root/", iteration + 1));
                let  domain = c_d.inerpolate(&explored_domains[root_data.root_id], 0.7);

                let mut next_it_dir = self.out_directory.clone();
                next_it_dir.push(format!("iteration_{}", iteration + 1));
                next_it_dir.push("domains");
                next_it_dir.push(format!("domain_{}.csv", i));

                self.save_domain(
                    &domain,
                    next_it_dir.to_str().unwrap(),
                    format!("{}-{}", iteration + 1, i).as_str(),
                );
                let mut sampler = Box::new(DomainedSampler::from_domain(domain));
                sampler.set_lock_dihedral(false);
                roots.push((root_data.data, sampler));
            }

            println!("-- set_domain");
            self.update_parameters(max_energy, min_energy);
            println!("-- parametre");
        }
    }

    fn minimize_state(&mut self, states: &Vec<IGLOOData>) -> Vec<IGLOOData> {
        // Setup progress bar
        let counter = Arc::new(AtomicUsize::new(0));
        let pb = ProgressBar::new(states.len() as u64);
        pb.set_style(
            ProgressStyle::with_template(
                "[{elapsed_precise}] {bar:40.cyan/blue} {pos}/{len} {msg}",
            )
            .unwrap(),
        );
        // create unbounded
        let (to_minimize_setter, to_minimize_getter) = unbounded::<&IGLOOData>();
        let (minimized_setter, minimized_getter) = unbounded::<IGLOOData>();

        // copy references in unbonnded
        for state in states.iter() {
            to_minimize_setter.send(state).unwrap();
        }
        // close unbound recever
        drop(to_minimize_setter);

        // paralelise minimization
        std::thread::scope(|scope| {
            for ((((system, minimizer), energy_computer), sampler), rdg) in self
                .systems
                .iter_mut()
                .zip(self.minimizers.iter())
                .zip(self.energy_computers.iter())
                .zip(self.samplers.iter())
                .zip(self.rdg.iter_mut())
            {
                let to_m_getter = to_minimize_getter.clone();
                let m_setter = minimized_setter.clone();
                let counter = counter.clone();
                let pb = pb.clone();
                scope.spawn(move || {
                    // get states
                    while let Ok(state) = to_m_getter.recv() {
                        // minimize states
                        let minimized_state = minimizer.minimize_state(
                            rdg,
                            system,
                            energy_computer,
                            sampler.as_ref(),
                            &state.data.state,
                        );
                        // creat new iglooData container and past the parent information
                        let mut new_data = IGLOOData::new(minimized_state);
                        new_data.cluster = state.cluster;
                        new_data.iteration_id = state.iteration_id;
                        new_data.root_id = state.root_id;

                        // return the new IGLOO data container in the unbound.
                        m_setter.send(new_data).unwrap();

                        // update the progress bar.
                        let done = counter.fetch_add(1, Ordering::Relaxed) + 1;
                        pb.set_position(done as u64);
                    }
                });
            }
        });
        // close the setter once all the thread end.
        drop(minimized_setter);

        // get back all the minimized state in one container
        let mut minimized_states: Vec<IGLOOData> = Vec::new();

        while let Ok(state) = minimized_getter.recv() {
            minimized_states.push(state);
        }

        // sort all the data by their itrearion id
        minimized_states.sort_by(|a, b| a.iteration_id.cmp(&b.iteration_id));

        return minimized_states;
    }

    fn compute_energies(&mut self, states: Vec<SystemState>) -> Vec<EnergySystemState> {
        let mut e_states: Vec<EnergySystemState> = Vec::new();
        for i in states {
            let energy = self.energy_computers[0].compute_energy_state(&mut self.systems[0], &i);
            e_states.push(EnergySystemState::new(i, energy));
        }
        return e_states;
    }

    fn set_domain(&self, states: Vec<IGLOOData>) -> Vec<(EnergySystemState, Box<dyn Sampler>)> {
        let mut out: Vec<(EnergySystemState, Box<dyn Sampler>)> = Vec::new();
        for state in states {
            if state.data.energy > self.rrt.get_max_energy() {
                println!("eneregy : {}", state.data.energy);
                continue;
            }
            let mut domain = SystemDomain::from_state(&state.data.state);
            domain.set_dihedral_radius(f64::consts::PI - 0.1);
            let mut sampler = DomainedSampler::from_domain(domain);
            sampler.set_lock_dihedral(false);
            out.push((state.data, Box::new(sampler)));
        }
        return out;
    }

    fn cluster(
        &self,
        mut minimized_states: Vec<IGLOOData>,
        mut explored_states: Vec<IGLOOData>,
    ) -> Vec<Vec<IGLOOData>> {
        minimized_states.sort_by(|a, b| a.iteration_id.cmp(&b.iteration_id));
        explored_states.sort_by(|a, b| a.iteration_id.cmp(&b.iteration_id));

        let mut minimized_datas: Vec<EnergySystemState> = Vec::new();
        let mut minimized_root: Vec<usize> = Vec::new();
        let mut minimized_id: Vec<usize> = Vec::new();

        for s in minimized_states.into_iter() {
            minimized_datas.push(s.data);
            minimized_root.push(s.root_id);
            minimized_id.push(s.iteration_id);
        }

        let mut explored_datas: Vec<EnergySystemState> = Vec::new();
        let mut explored_root: Vec<usize> = Vec::new();
        let mut explored_id: Vec<usize> = Vec::new();

        for s in explored_states.into_iter() {
            explored_datas.push(s.data);
            explored_root.push(s.root_id);
            explored_id.push(s.iteration_id);
        }

        let (clusters, n) = match self.clustering_methode {
            ClusteringMethods::SimpleDistance(ref sd) => sd.compute_cluster_index(&minimized_datas),
            ClusteringMethods::GraphMinimizedDistance(ref gmd) => {
                gmd.cluster_by_index(&explored_datas, &minimized_datas)
            } //
              //_ => error!("The clustering  set in not supported by IGLOO"),
        };

        let mut out: Vec<Vec<IGLOOData>> = Vec::new();
        for _ in 0..n {
            out.push(Vec::new());
        }
        for (((d, r), id), c) in minimized_datas
            .into_iter()
            .zip(minimized_root.into_iter())
            .zip(minimized_id.into_iter())
            .zip(clusters.into_iter())
        {
            let mut new_data = IGLOOData::new(d);
            new_data.cluster = c;
            new_data.root_id = r;
            new_data.iteration_id = id;
            out[c].push(new_data);
        }

        for v in &mut out {
            v.sort_by(|a, b| a.data.energy.total_cmp(&b.data.energy));
        }

        return out;
    }

    fn update_parameters(&mut self, max_energy: f64, min_energy: f64) {
        // Update
        // TODO update rrt
        self.rrt.set_step(self.rrt.get_step() * 0.5);
        println!("{min_energy} + ({max_energy} - {min_energy}) * 0.5");

        self.rrt
            .set_max_energy(min_energy + (max_energy - min_energy) * 0.8);

        println!("max_energy : {}", self.rrt.get_max_energy());
    }

    // --- Setter and getter ---------------------------------------------------

    pub fn set_out_directory(&mut self, out_directory: String) -> () {
        self.out_directory = PathBuf::from(out_directory);
    }

    fn save_states(&mut self, states: &Vec<IGLOOData>, dir_name: &str) {
        for node in states {
            self.save_state(node, dir_name);
        }
    }

    fn save_state(&mut self, state: &IGLOOData, dir: &str) {
        let mut out_directory = self.out_directory.clone();
        out_directory.push(dir);
        // PDB
        out_directory.push("PDB");

        out_directory.push(format!("{}-{}.pdb", state.root_id, state.iteration_id));
        self.systems[0].save_state(&state.data.state, &out_directory);
        out_directory.pop();

        out_directory.pop();

        // statev
        out_directory.push("state");

        out_directory.push(format!("{}-{}.state", state.root_id, state.iteration_id));
        state.data.state.save(&out_directory);
        out_directory.pop();

        out_directory.pop();
    }

    fn smallest_distance_quartil(&self, node: &Vec<SystemState>) -> f64 {
        let mut distance: Vec<f64> = Vec::with_capacity(node.len());

        for i in 0..node.len() {
            let state_i = &node[i];
            let mut distance_ij = f64::MAX;
            for j in 0..node.len() {
                if i == j {
                    continue;
                }
                let state_j = &node[j];
                let new_distance = self.distance_computer[0].distance(state_i, state_j);
                if new_distance < distance_ij {
                    distance_ij = new_distance;
                }
            }
            distance.push(distance_ij);
        }

        distance.sort_by(|a, b| a.total_cmp(b));
        println!("DISTANCE: ");
        println!("{:?}", distance);
        return distance[distance.len() * 0.5 as usize];
    }

    fn extract_explored_nodes(&mut self) -> (Vec<IGLOOData>, Vec<SystemDomain>) {
        // extract all the nodes
        let extracted_nodes = self.rrt.extract_data_by_root();
        // estimate the explored domains
        let mut explored_domain: Vec<SystemDomain> = Vec::new();

        for states in &extracted_nodes {
            let mut new_domain = SystemDomain::from_state(&states.first().unwrap().state);
            for state in states {
                new_domain.extend(&state.state);
            }
            explored_domain.push(new_domain);
        }
        // store data in IGLOOData container
        let mut new_nodes: Vec<IGLOOData> = Vec::new();
        let mut state_id_cpt = 0;
        for (i, states) in extracted_nodes.into_iter().enumerate() {
            for state in states.into_iter() {
                let mut new_data = IGLOOData::new(state);
                // the id of the roots from witch the rrt tree start
                new_data.root_id = i;
                // a itrearion unique  id
                new_data.iteration_id = state_id_cpt;
                new_nodes.push(new_data);
                state_id_cpt += 1;
            }
        }

        println!("{} node extracted from rrt Trees", new_nodes.len());
        return (new_nodes, explored_domain);
    }

    fn cluster_analyse(&self, nodes: &mut Vec<Vec<IGLOOData>>, root: &mut Vec<IGLOOData>) {
        root.sort_by(|a, b| a.cluster.cmp(&b.cluster));

        let mut mono_cluster_root: Vec<(usize, usize)> = Vec::new();
        for i in root.iter() {
            let root = i.root_id;
            let mut populated_cluster = Vec::new();
            for cluster in nodes.iter() {
                for node in cluster {
                    if node.root_id == root {
                        populated_cluster.push(node.cluster);
                    }
                }
            }
            if populated_cluster.len() == 1 {
                mono_cluster_root.push((root, populated_cluster[0]));
            }
        }
        println!("Number of mono cluster: {}", mono_cluster_root.len());
        let mut c_to_remove = Vec::new();
        for cluster in mono_cluster_root {
            let r = cluster.0;
            let c = cluster.1;
            let root_e = root[r].data.energy;
            let mut as_minimize = false;
            for node in &nodes[c] {
                if node.data.energy < root_e - 1.0 {
                    as_minimize = true;
                }
            }
            if as_minimize {
                c_to_remove.push(c);
            }
        }

        c_to_remove.sort();
        c_to_remove.reverse();

        println!(
            "Removing {} cluster that does not evolve",
            c_to_remove.len()
        );
        for i in c_to_remove {
            nodes.remove(i);
        }
    }

    fn save_domain(&self, domain: &SystemDomain, file_path: &str, id: &str) {
        domain.save_to_csv(&Path::new(file_path), id);
    }

    fn save_clustering(&self, clustering: &Vec<Vec<IGLOOData>>, file_path: &str) {
        let path = Path::new(file_path);

        if let Some(parent) = path.parent() {
            _ = fs::create_dir_all(parent);
        }

        if let Ok(mut fichier) = File::create(path) {
            for cluster in clustering.iter() {
                for state in cluster.iter() {
                    let line = format!(
                        "{},{},{}\n",
                        state.cluster, state.root_id, state.iteration_id
                    );
                    _ = fichier.write(line.as_bytes());
                }
            }
        } else {
            cmas_utils::warning!("Imposible de creer le fichier {}", path.to_str().unwrap());
        }
    }
}
