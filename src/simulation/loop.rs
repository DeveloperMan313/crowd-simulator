use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use glam::Vec2;

use crate::simulation::model::{Agent, SimState};

pub fn run_simulation_loop(mut sim_state: SimState, stop_flag: Arc<AtomicBool>) -> SimState {
    let mut i = 0;
    let mut agents_1 = sim_state.agents;
    let mut agents_2 = agents_1.clone();
    let chunk_size = agents_1.len().div_ceil(sim_state.num_threads);

    loop {
        if stop_flag.load(Ordering::Relaxed) {
            break;
        }
        run_iteration(&agents_1, &mut agents_2, sim_state.dt, chunk_size);
        run_iteration(&agents_2, &mut agents_1, sim_state.dt, chunk_size);
        sim_state.elapsed += sim_state.dt * 2.0;
        i += 1;
        println!("iter {}:", i);
        for (i, agent) in agents_1.iter().enumerate() {
            println!("agent {} pos: {}", i, agent.position);
        }
        println!();
        thread::sleep(Duration::from_millis(10)); // for demo
    }

    SimState {
        agents: agents_1,
        ..sim_state
    }
}

fn run_iteration(agents_from: &[Agent], agents_to: &mut [Agent], dt: f32, chunk_size: usize) {
    thread::scope(|s| {
        let chunks_to = agents_to.chunks_mut(chunk_size);

        for chunk_to in chunks_to {
            s.spawn(move || {
                for agent_to in chunk_to.iter_mut() {
                    simulate_agent(agents_from, agent_to, dt);
                }
            });
        }
    });
}

// demo: agent moves to average point of all agents
fn simulate_agent(agents_from: &[Agent], agent_to: &mut Agent, dt: f32) {
    let avg_pos = agents_from.iter().map(|a| a.position).sum::<Vec2>() / (agents_from.len() as f32);
    agent_to.position += (avg_pos - agent_to.position).normalize() * agent_to.max_speed * dt;
}
