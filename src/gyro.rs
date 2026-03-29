use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn gyro_task(tx: mpsc::Sender<f32>) {
    // println!("Gyro Task started!");
    log::info!("Gyro Task started!");
    loop {
        // read data here...
        let simulated_angle = 0.0;
        log::info!("simulated_angle");
        // log::info!(simulated_angle);
        let _ = tx.send(simulated_angle);
        thread::sleep(Duration::from_millis(900)); //sleep for 100 ms
    }
}