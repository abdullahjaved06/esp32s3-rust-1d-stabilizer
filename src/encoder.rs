
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Instant, Duration};
use esp_idf_hal::gpio::*;

static BUTTON_INTERRUPT_TRIGGERED: AtomicBool = AtomicBool::new(false);

pub fn encoder_task(
    tx_val: mpsc::Sender<f32>,
    tx_state: mpsc::Sender<bool>,
    pin_a: AnyIOPin,
    pin_b: AnyIOPin,
    pin_sw: AnyIOPin,
) {
    let mut a = PinDriver::input(pin_a, Pull::Up).unwrap();
    let b = PinDriver::input(pin_b, Pull::Up).unwrap();
    let mut sw = PinDriver::input(pin_sw, Pull::Up).unwrap();

    // 1. Settign up the Interrupt Type:
    sw.set_interrupt_type(InterruptType::AnyEdge).unwrap();

    //2. SUBSCRIBE: Register the ISR:
    unsafe {
        sw.subscribe(|| {
            BUTTON_INTERRUPT_TRIGGERED.store(true, Ordering::Relaxed);
        }).unwrap();
    }
    //3. Enable the interrupt hardware
    sw.enable_interrupt().unwrap();

    let mut counter: f32 = 0.0;
    let mut last_a_state = a.get_level();
    let mut press_start: Option<Instant> = None;
    let mut is_frozen = false;

    log::info!("Encoder Started: Interrupt (Button) + Polling (Rotation)");

    loop {
    
    if BUTTON_INTERRUPT_TRIGGERED.swap(false, Ordering::Relaxed) {
        // If we are here, a HARDWARE INTERRUPT actually happened!
        let current_sw = sw.get_level();
        
        if current_sw == Level::Low && press_start.is_none() {
            press_start = Some(Instant::now());
        } else if current_sw == Level::High && press_start.is_some() {
            let duration = press_start.unwrap().elapsed();
            press_start = None;

            if duration > Duration::from_millis(1000) {
                log::info!("ISR EVENT: Long Press - Resetting");
                counter = 0.0;
                is_frozen = false;
                let _ = tx_val.send(counter);
                let _ = tx_state.send(is_frozen);
            } else if duration > Duration::from_millis(50) {
                log::info!("ISR EVENT: Short Press - Toggling Freeze");
                is_frozen = !is_frozen;
                let _ = tx_state.send(is_frozen);
            }
            // let _ = sw.enable_interrupt();  // if re-enable interrupt is requried.
        }
    }

    //  THE ROTATION POLLING
    let current_a = a.get_level();
    if current_a != last_a_state {
        let current_b = b.get_level();
        if current_a != current_b {
            counter += 1.0;
        } else {
            counter -= 1.0;
        }
        log::info!("Rotation: {}", counter);
        let _ = tx_val.send(counter);
        last_a_state = current_a;
    }

    std::thread::sleep(Duration::from_millis(10)); // 10ms delay.
}
}