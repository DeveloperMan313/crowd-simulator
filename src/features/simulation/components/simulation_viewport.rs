use std::sync::Arc;

use gpui_kit::*;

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
        let sim_state_cache = self.sim_state_cache.clone();
        let scale = 10;

        canvas(
            move |bounds, _, _| (bounds, sim_state_cache, scale),
            |_, (bounds, sim_state_cache, scale), window, _| {
                for agent in sim_state_cache.agents.iter() {
                    let scaled_radius = px(agent.radius) * scale;
                    let center = point(
                        bounds.origin.x + px(agent.position.x) * scale,
                        bounds.origin.y + px(agent.position.y) * scale,
                    );
                    let radii = point(scaled_radius, scaled_radius);
                    let left = center - point(scaled_radius, px(0.0));
                    let right = center + point(scaled_radius, px(0.0));
                    let mut circle = PathBuilder::fill();
                    circle.move_to(left);
                    circle.arc_to(radii, px(0.0), false, true, right);
                    circle.arc_to(radii, px(0.0), false, true, left);
                    if let Ok(circle) = circle.build() {
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            window.paint_path(circle, rgb(0x3b82f6));
                        });
                    }
                }
            },
        )
        .size_full()
    }
}
