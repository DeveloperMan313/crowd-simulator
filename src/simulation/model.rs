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
        let len: usize = rand::rng().random_range(1..10);

        SimState {
            agents: (0..len)
                .map(|_| Agent {
                    position: Vec2 {
                        x: rand::random::<f32>() % 100.0,
                        y: rand::random::<f32>() % 100.0,
                    },
                    max_speed: rand::random::<f32>() % 10.0 + 2.0,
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
}
