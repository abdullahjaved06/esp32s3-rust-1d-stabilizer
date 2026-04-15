use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn controller_task(
    rx_gyro: mpsc::Receiver<f32>,
    rx_encoder: mpsc::Receiver<f32>,
    rx_freeze: mpsc::Receiver<bool>,
    tx_motor: mpsc::Sender<f32>,
) {
    let mut angle: f32 = 0.0;
    let mut threshold: f32 = 2.0;
    let mut frozen = false;

    let mut filtered_cmd: f32 = 90.0;

    loop {
        // 🔥 Drain gyro (keep latest)
        while let Ok(a) = rx_gyro.try_recv() {
            angle = a;
        }

        // 🔥 Drain encoder
        while let Ok(t) = rx_encoder.try_recv() {
            threshold = t.abs();
        }

        // 🔥 Drain freeze
        while let Ok(f) = rx_freeze.try_recv() {
            frozen = f;
        }

        let mut cmd = filtered_cmd;  // ⭐ KEEP LAST POSITION

        if !frozen {
            if angle.abs() >= threshold {
                let gain = -5.0;
                cmd = 90.0 + angle * gain;
            }
            // ❌ NO "else → 90"
        }

        cmd = cmd.clamp(0.0, 180.0);

        // 🔥 smoothing (critical)
        filtered_cmd = 0.85 * filtered_cmd + 0.15 * cmd;

        let _ = tx_motor.send(filtered_cmd);

        thread::sleep(Duration::from_millis(10)); // ⭐ 100 Hz
    }
}