use std::sync::mpsc;
use std::time::Duration;

pub fn controller_task(
    rx_gyro: mpsc::Receiver<f32>, 
    rx_encoder: mpsc::Receiver<f32>, 
    tx_motor: mpsc::Sender<f32>
) {
    log::info!("Controller Task (Relay) started");
    
    let mut current_threshold = 0.0;

    loop {
        // 1. Check for threshold updates from encoder
        while let Ok(new_thresh) = rx_encoder.try_recv() {
            current_threshold = new_thresh;
        }

        // 2. Use recv_timeout instead of recv
        // This prevents the thread from "hanging" forever if the gyro is dead
        match rx_gyro.recv_timeout(Duration::from_millis(100)) {
            Ok(angle) => {
                let motor_command = angle + current_threshold; 
                let _ = tx_motor.send(motor_command);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // No gyro data received, just keep the loop alive
                // This allows the task to "yield" so the Watchdog is happy
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        // 3. Mandatory sleep to satisfy the Watchdog
        std::thread::sleep(Duration::from_millis(10));
    }
}