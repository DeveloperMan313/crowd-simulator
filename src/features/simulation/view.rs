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
        model::{SimState, Simulation},
    },
};

pub struct SimStateChangeEvent {
    pub state: SimState,
}

pub struct SimulationView {
    pub root_weak: WeakEntity<RootView>,
    simulation: Simulation,
    simulation_task: Option<Task<()>>,
    stop_flag: Arc<AtomicBool>,
    _sim_state_subscription: Subscription,
    _release_subscription: Subscription,
}

impl EventEmitter<SimStateChangeEvent> for SimulationView {}

impl SimulationView {
    pub fn new(cx: &mut Context<SimulationView>, root_weak: WeakEntity<RootView>) -> Self {
        let sim_state_subscription = cx.subscribe_self::<SimStateChangeEvent>(|this, event, cx| {
            this.simulation.state = event.state;
            match this.simulation.state {
                SimState::Paused => this.stop_simulation(),
                SimState::Reset => this.reset_simulation(),
                SimState::Running => this.start_simulation(cx),
            };
            cx.notify();
        });

        let release_subscription = cx.on_release(|this, _| {
            this.stop_simulation();
        });

        Self {
            root_weak,
            simulation: Simulation::random(),
            simulation_task: None,
            stop_flag: Arc::new(AtomicBool::new(false)),
            _sim_state_subscription: sim_state_subscription,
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

        self.simulation_task = Some(task);
    }

    fn stop_simulation(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        self.simulation_task = None;
    }

    fn reset_simulation(&mut self) {
        self.stop_simulation();
        self.simulation = Simulation::random();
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
