use gpui_kit::*;

use crate::features::{simulation::view::SimulationView, welcome::view::welcome_view};

#[derive(Copy, Clone)]
pub enum AppView {
    Simulation,
    Welcome,
}

#[derive(Clone)]
pub struct AppViewChangeEvent {
    pub view: AppView,
}

pub struct RootView {
    view: AppView,
    simulation_view: Option<Entity<SimulationView>>,
    _subscription: Subscription,
}

impl EventEmitter<AppViewChangeEvent> for RootView {}

impl RootView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let subscription = cx.subscribe_self(|this, event, cx| {
            this.view = event.view;
            this.simulation_view = match this.view {
                AppView::Simulation => {
                    let self_weak = cx.weak_entity();
                    Some(cx.new(|cx| SimulationView::new(cx, self_weak)))
                }
                AppView::Welcome => None,
            };
            cx.notify();
        });

        Self {
            view: AppView::Welcome,
            simulation_view: None,
            _subscription: subscription,
        }
    }
}

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(match self.view {
            AppView::Simulation => self.simulation_view.clone().unwrap().into_any_element(),
            AppView::Welcome => welcome_view(cx).into_any_element(),
        })
    }
}
