use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub fn run_simulation_loop(stop_flag: Arc<AtomicBool>) {
    let mut i = 0;
    loop {
        if stop_flag.load(Ordering::Relaxed) {
            break;
        }
        i += 1;
        println!("loop {}", i);
    }
}
