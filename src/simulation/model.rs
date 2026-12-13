use std::thread;

use glam::Vec2;
use gpui_kit::private::rand::{self, Rng};

#[allow(dead_code)]
#[derive(Clone)]
pub struct SimState {
    pub agents: Vec<Agent>,
    pub iteration: i64,
    pub elapsed: f32,
    pub dt: f32,
    pub num_threads: usize,
}

impl SimState {
    pub fn random() -> SimState {
        let mut rng = rand::rng();

        let len: usize = rng.random_range(1..10);

        SimState {
            agents: (0..len)
                .map(|_| Agent {
                    position: Vec2 {
                        x: rng.random_range(0.0..100.0),
                        y: rng.random_range(0.0..100.0),
                    },
                    max_speed: rng.random_range(2.0..12.0),
                    radius: rng.random_range(0.20..0.35),
                })
                .collect(),
            iteration: 0,
            elapsed: 0.0,
            dt: 0.01,
            num_threads: thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
        }
    }
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct Agent {
    pub position: Vec2,
    pub max_speed: f32,
    pub radius: f32,
}
