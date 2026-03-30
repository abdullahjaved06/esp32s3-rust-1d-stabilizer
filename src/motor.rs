use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn motor_task(rx: mpsc::Receiver<f32>) {
    log::info!("Motor Task started on Core 1");
    loop {
        // Block until we get a new command from the Controller
        if let Ok(target_pos) = rx.recv() {
            // Eventually: PWM logic to move servo to target_pos
            // log::info!("[Motor] Setting PWM to: {:.2}", target_pos);
        }
    }
}