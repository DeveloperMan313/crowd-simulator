use glam::Vec2;
use gpui_kit::private::rand;

#[derive(Copy, Clone)]
pub enum SimActive {
    Paused,
    Reset,
    Running,
}

#[allow(dead_code)]
pub struct SimState {
    pub agents: Vec<Agent>,
    pub dt: f32,
    pub elapsed: f32,
    pub active: SimActive,
}

impl SimState {
    pub fn random() -> SimState {
        let len = rand::random::<i32>() % 64 + 1;

        SimState {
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
            active: SimActive::Reset,
        }
    }
}

#[allow(dead_code)]
pub struct Agent {
    position: Vec2,
    max_speed: f32,
}
