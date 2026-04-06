use std::sync::mpsc;

pub fn controller_task(
    rx_gyro: mpsc::Receiver<f32>, 
    rx_encoder: mpsc::Receiver<f32>, 
    rx_freeze: mpsc::Receiver<bool>, // New channel from encoder_task
    tx_motor: mpsc::Sender<f32>
) {
    let mut offset = 0.0;
    let mut frozen = false;

    loop {
        // 1. Update Offset
        while let Ok(new_offset) = rx_encoder.try_recv() {
            offset = new_offset;
        }
        
        // 2. Update Freeze State
        while let Ok(state) = rx_freeze.try_recv() {
            frozen = state;
            if frozen { log::warn!("MOTOR FROZEN"); }
            else { log::info!("MOTOR ACTIVE"); }
        }

        // 3. Process Gyro
        if let Ok(angle) = rx_gyro.recv() {
            if !frozen {
                let command = 90.0 + (angle * 5.0) + offset;
                let _ = tx_motor.send(command);
            }
        }
    }
}