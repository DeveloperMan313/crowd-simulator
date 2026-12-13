use std::sync::Arc;

use glam::Vec2;
use gpui_kit::{component::label::Label, *};

use crate::{
    features::simulation::view::{SimStateChangeEvent, SimulationView},
    simulation::model::SimState,
};

pub struct SimulationViewport {
    sim_state_cache: Arc<SimState>,
}

impl SimulationViewport {
    pub fn new(
        cx: &mut Context<SimulationViewport>,
        simulation_view_weak: WeakEntity<SimulationView>,
        sim_state: Arc<SimState>,
    ) -> Self {
        cx.subscribe::<SimulationView, SimStateChangeEvent>(
            &simulation_view_weak.upgrade().unwrap(),
            |this, _, event, cx| {
                this.sim_state_cache = event.sim_state.clone();
                cx.notify();
                println!("iter {}:", this.sim_state_cache.iteration);
                for (i, agent) in this.sim_state_cache.agents.iter().enumerate() {
                    println!("agent {} pos: {}", i, agent.position);
                }
                println!();
            },
        )
        .detach();

        SimulationViewport {
            sim_state_cache: sim_state,
        }
    }
}

impl Render for SimulationViewport {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let avg_pos = self
            .sim_state_cache
            .agents
            .iter()
            .map(|a| a.position)
            .sum::<Vec2>()
            / (self.sim_state_cache.agents.len() as f32);

        div()
            .size_full()
            .flex()
            .justify_center()
            .items_center()
            .child(Label::new(format!("Median position: {}", avg_pos)).text_lg())
    }
}
