use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use gpui_kit::*;

use crate::{
    app::root::RootView,
    features::simulation::components::{
        simulation_panel::simulation_panel, simulation_viewport::SimulationViewport,
    },
    simulation::{r#loop::run_simulation_loop, model::SimState},
};

#[derive(Copy, Clone)]
pub enum SimActive {
    Paused,
    Reset,
    Running,
}

pub struct SimActiveChangeEvent {
    pub active: SimActive,
}

pub struct SimStateChangeEvent {
    pub sim_state: Arc<SimState>,
}

pub struct SimulationView {
    pub root_weak: WeakEntity<RootView>,
    sim_state: Arc<SimState>,
    sim_active: SimActive,
    stop_flag: Arc<AtomicBool>,
    simulation_viewport: Entity<SimulationViewport>,
    _sim_active_subscription: Subscription,
    _release_subscription: Subscription,
}

impl EventEmitter<SimActiveChangeEvent> for SimulationView {}

impl EventEmitter<SimStateChangeEvent> for SimulationView {}

impl SimulationView {
    pub fn new(cx: &mut Context<SimulationView>, root_weak: WeakEntity<RootView>) -> Self {
        let sim_active_subscription =
            cx.subscribe_self::<SimActiveChangeEvent>(|this, event, cx| {
                this.sim_active = event.active;
                match this.sim_active {
                    SimActive::Paused => this.stop_simulation(),
                    SimActive::Reset => this.reset_simulation(),
                    SimActive::Running => this.start_simulation(cx),
                };
                cx.notify();
            });

        let release_subscription = cx.on_release(|this, _| {
            this.stop_simulation();
        });

        let sim_state = Arc::new(SimState::random());
        let self_weak = cx.weak_entity();

        Self {
            root_weak,
            sim_state: sim_state.clone(),
            sim_active: SimActive::Reset,
            stop_flag: Arc::new(AtomicBool::new(false)),
            simulation_viewport: cx.new(|cx| SimulationViewport::new(cx, self_weak, sim_state)),
            _sim_active_subscription: sim_active_subscription,
            _release_subscription: release_subscription,
        }
    }

    fn start_simulation(&mut self, cx: &mut Context<Self>) {
        self.stop_simulation();

        let stop_flag = Arc::new(AtomicBool::new(false));
        let flag_for_loop = stop_flag.clone();
        self.stop_flag = stop_flag;

        let sim_state_for_loop = self.sim_state.as_ref().clone();

        let (tx, rx) = smol::channel::unbounded::<SimState>();

        cx.spawn(async move |this, cx| {
            cx.background_spawn(async move {
                run_simulation_loop(sim_state_for_loop, flag_for_loop, tx)
            })
            .detach();

            while let Ok(sim_state) = rx.recv().await {
                this.update(cx, |this, cx| {
                    this.sim_state = Arc::new(sim_state);
                    cx.emit(SimStateChangeEvent {
                        sim_state: this.sim_state.clone(),
                    });
                })
                .ok();
            }
        })
        .detach();
    }

    fn stop_simulation(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }

    fn reset_simulation(&mut self) {
        self.stop_simulation();
        self.sim_state = Arc::new(SimState::random());
    }
}

impl Render for SimulationView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(simulation_panel(cx))
            .child(self.simulation_viewport.clone().into_any_element())
    }
}
