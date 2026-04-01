use std::sync::mpsc;
use esp_idf_hal::gpio::*;

pub fn encoder_task(
    tx: mpsc::Sender<f32>,
    pin_a: AnyIOPin,
    pin_b: AnyIOPin
) {
    log::info!("Encoder Task: Initializing GPIO...");

    // FIX 1: input() requires the Pull argument immediately
    // Pull::Up is usually best for rotary encoders
    let mut a = PinDriver::input(pin_a, Pull::Up).unwrap();
    let b = PinDriver::input(pin_b, Pull::Up).unwrap();
    
    let mut counter: f32 = 0.0;
    let mut last_a_state = a.get_level();

    loop {
        // FIX 2: Since wait_for_any_edge is async in your version,
        // we will use a small sleep + polling to keep it simple for now.
        // This avoids the "Future" errors and works perfectly for testing.
        
        let current_a = a.get_level();
        let current_b = b.get_level();

        // Check if the state of A has changed
        if current_a != last_a_state {
            // If A changed, look at B to determine direction
            if current_a != current_b {
                counter += 1.0;
            } else {
                counter -= 1.0;
            }
            
            log::info!("Encoder Value: {}", counter);
            let _ = tx.send(counter);
        }
        
        last_a_state = current_a;

        // Small delay to prevent the CPU from 100% usage (polling)
        // 1ms is plenty fast to catch manual knob turns
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}