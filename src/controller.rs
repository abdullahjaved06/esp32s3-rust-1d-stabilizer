use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn controller_task(
    rx_gyro: mpsc::Receiver<f32>,
    rx_encoder: mpsc::Receiver<f32>,
    rx_freeze: mpsc::Receiver<bool>,
    tx_motor: mpsc::Sender<f32>,
) {
    // ---------------- STATE ----------------
    let mut angle: f32 = 0.0;
    let mut encoder_offset: f32 = 0.0;
    let mut frozen = false;

    let mut filtered_cmd: f32 = 90.0;

    // default threshold
    let mut threshold: f32 = 2.0;

    // gyro calibration range: -87- + 90
    let gyro_range = 80.0;

    loop {
        // 1. Get the latest data from channels
        while let Ok(a) = rx_gyro.try_recv() { angle = a; }
        while let Ok(t) = rx_encoder.try_recv() { threshold = t.abs(); }
        while let Ok(f) = rx_freeze.try_recv() { frozen = f; }

        //  Decide the "Target" position
        let mut target_cmd = 90.0; // Default to neutral

        if frozen {
            // If frozen, we don't calculate anything, just hold the last smoothed value
            target_cmd = filtered_cmd;
        } else {
            //  Only move if the angle is bigger than the threshold
            if angle.abs() >= threshold {
                // Move opposite to the tilt
                let gain = -4.0; // Gain
                target_cmd = 90.0 + (angle * gain);
            } else {
                // Requirement: Stay at neutral (90) if tilt is small
                target_cmd = 90.0;
            }
        }

        //  Safety Clamp (Stay between 0 and 180 degrees)
        target_cmd = target_cmd.clamp(0.0, 180.0);

        //  Smoothing (Low-pass filter)
        // This makes the motor move smoothly instead of jumping
        filtered_cmd = 0.85 * filtered_cmd + 0.15 * target_cmd;

        //  Send to Motor Task
        if let Err(e)= tx_motor.send(filtered_cmd) {
            log::error!(" Command send failed: {:?}", e);

        }

        thread::sleep(Duration::from_millis(10)); // 100Hz loop
    }
}