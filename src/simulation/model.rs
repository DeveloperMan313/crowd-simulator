use glam::Vec2;
use gpui_kit::private::rand;

#[derive(Copy, Clone)]
pub enum SimState {
    Paused,
    Reset,
    Running,
}

#[allow(dead_code)]
pub struct Simulation {
    pub agents: Vec<Agent>,
    pub dt: f32,
    pub elapsed: f32,
    pub state: SimState,
}

impl Simulation {
    pub fn random() -> Simulation {
        let len = rand::random::<i32>() % 64 + 1;

        Simulation {
            agents: (1..len)
                .map(|_| Agent {
                    position: Vec2 {
                        x: rand::random::<f32>() % 100.0,
                        y: rand::random::<f32>() % 100.0,
                    },
                    max_speed: rand::random::<f32>() % 10.0 + 2.0,
                })
                .collect(),
            dt: 0.1,
            elapsed: 0.0,
            state: SimState::Reset,
        }
    }
}

#[allow(dead_code)]
pub struct Agent {
    position: Vec2,
    max_speed: f32,
}
