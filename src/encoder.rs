use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn encoder_task(tx: mpsc::Sender<f32>) {
    log::info!("Encoder Task started!");
    loop {
        //read gpio pins here..
        let simulated_threshold = 5.0;
        log::info!("simulated_threshold");
        let _ = tx.send(simulated_threshold);
        thread::sleep(Duration::from_millis(900));
    }
}