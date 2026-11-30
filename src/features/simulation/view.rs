use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use gpui_kit::*;

use crate::{
    app::root::RootView,
    features::simulation::components::{
        simulation_panel::simulation_panel, simulation_viewport::simulation_viewport,
    },
    simulation::{
        r#loop::run_simulation_loop,
        model::{SimActive, SimState},
    },
};

pub struct SimActiveChangeEvent {
    pub active: SimActive,
}

pub struct SimulationView {
    pub root_weak: WeakEntity<RootView>,
    sim_state: SimState,
    sim_task: Option<Task<()>>,
    stop_flag: Arc<AtomicBool>,
    _sim_active_subscription: Subscription,
    _release_subscription: Subscription,
}

impl EventEmitter<SimActiveChangeEvent> for SimulationView {}

impl SimulationView {
    pub fn new(cx: &mut Context<SimulationView>, root_weak: WeakEntity<RootView>) -> Self {
        let sim_active_subscription =
            cx.subscribe_self::<SimActiveChangeEvent>(|this, event, cx| {
                this.sim_state.active = event.active;
                match this.sim_state.active {
                    SimActive::Paused => this.stop_simulation(),
                    SimActive::Reset => this.reset_simulation(),
                    SimActive::Running => this.start_simulation(cx),
                };
                cx.notify();
            });

        let release_subscription = cx.on_release(|this, _| {
            this.stop_simulation();
        });

        Self {
            root_weak,
            sim_state: SimState::random(),
            sim_task: None,
            stop_flag: Arc::new(AtomicBool::new(false)),
            _sim_active_subscription: sim_active_subscription,
            _release_subscription: release_subscription,
        }
    }

    fn start_simulation(&mut self, cx: &mut Context<Self>) {
        self.stop_simulation();

        let stop_flag = Arc::new(AtomicBool::new(false));
        let flag_for_loop = stop_flag.clone();
        self.stop_flag = stop_flag;

        let task = cx.background_spawn(async move {
            run_simulation_loop(flag_for_loop);
        });

        self.sim_task = Some(task);
    }

    fn stop_simulation(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.sim_task = None;
    }

    fn reset_simulation(&mut self) {
        self.stop_simulation();
        self.sim_state = SimState::random();
    }
}

impl Render for SimulationView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(simulation_panel(cx))
            .child(simulation_viewport())
    }
}
