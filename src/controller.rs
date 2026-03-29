use std::sync::mpsc;

pub fn controller_task(
    rx_gyro: mpsc::Receiver<f32>, 
    rx_encoder: mpsc::Receiver<f32>, 
    tx_motor: mpsc::Sender<f32>
) {
    log::info!("Controller Task (Relay) started");
    
    let mut current_threshold = 0.0;

    loop {
        // 1. Check for threshold updates from encoder (non-blocking)
        if let Ok(new_thresh) = rx_encoder.try_recv() {
            current_threshold = new_thresh;
        }

        // 2. Wait for new Gyro data (blocking)
        if let Ok(angle) = rx_gyro.recv() {
            // 3. Calculation (The PID logic goes here)
            let motor_command = angle + current_threshold; 
            
            // 4. Send to Motor
            let _ = tx_motor.send(motor_command);
        }
    }
}