use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use esp_idf_hal::gpio::*;

static BUTTON_INTERRUPT_TRIGGERED: AtomicBool = AtomicBool::new(false);

#[inline]
fn decode_quadrature(prev: (Level, Level), curr: (Level, Level)) -> i8 {
    match (prev, curr) {
        ((Level::Low,  Level::Low),  (Level::Low,  Level::High)) => 1,
        ((Level::Low,  Level::High), (Level::High, Level::High)) => 1,
        ((Level::High, Level::High), (Level::High, Level::Low)) => 1,
        ((Level::High, Level::Low),  (Level::Low,  Level::Low)) => 1,

        ((Level::Low,  Level::Low),  (Level::High, Level::Low)) => -1,
        ((Level::High, Level::Low),  (Level::High, Level::High)) => -1,
        ((Level::High, Level::High), (Level::Low,  Level::High)) => -1,
        ((Level::Low,  Level::High), (Level::Low,  Level::Low)) => -1,

        _ => 0,
    }
}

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

    // Interrupt setup
    if let Err(e) = sw.set_interrupt_type(InterruptType::AnyEdge) {
        log::error!("Interrupt config failed: {:?}", e);
    }

    unsafe {
        if let Err(e) = sw.subscribe(|| {
            BUTTON_INTERRUPT_TRIGGERED.store(true, Ordering::SeqCst);
        }) {
            log::error!("ISR subscribe failed: {:?}", e);
        }
    }

    if let Err(e) = sw.enable_interrupt() {
        log::error!("Interrupt enable failed: {:?}", e);
    }

    let mut counter: f32 = 0.0;
    let mut is_frozen = false;

    let mut press_start: Option<Instant> = None;

    let mut last_state = (a.get_level(), b.get_level());
    let mut last_change = Instant::now();

    let debounce = Duration::from_micros(2000); // 2ms debounce

    log::info!("Encoder started (Rotation + ISR button)");

    loop {
        // ---------------- BUTTON ISR ----------------
        if BUTTON_INTERRUPT_TRIGGERED.swap(false, Ordering::SeqCst) {
            let current_sw = sw.get_level();

            if current_sw == Level::Low {
                if press_start.is_none() {
                    press_start = Some(Instant::now());
                }
            } else {
                if let Some(start) = press_start {
                    let duration = start.elapsed();
                    press_start = None;

                    if duration > Duration::from_millis(1000) {
                        // LONG PRESS → reset
                        counter = 0.0;
                        is_frozen = false;

                         if let Err(e) = tx_val.send(counter) {
                            log::error!("Encoder send failed: {:?}", e);
                        }
                        if let Err(e) = tx_state.send(is_frozen) {
                            log::error!("Freeze command send failed: {:?}", e);

                        }

                        log::info!("Long press → reset");
                    } else if duration > Duration::from_millis(50) {
                        // SHORT PRESS → toggle freeze
                        is_frozen = !is_frozen;

                        if let Err(e) = tx_state.send(is_frozen) {
                            log::error!("Freeze command send failed: {:?}", e);

                        }

                        log::info!("Short press → freeze toggle: {}", is_frozen);
                    }
                }
            }

            if let Err(e) = sw.enable_interrupt() {
                log::error!("Interrupt re-enable failed: {:?}", e);
            }
        }

        // ---------------- ROTATION ----------------
        let current_state = (a.get_level(), b.get_level());

        if current_state != last_state {
            if last_change.elapsed() >= debounce {
                let delta = decode_quadrature(last_state, current_state);

                if delta != 0 && !is_frozen {
                    counter += delta as f32;

                    if let Err(e) = tx_val.send(counter) {
                        log::error!("Encoder send failed: {:?}", e);
                    }

                    log::info!("Rotation: {}", counter);
                }

                last_state = current_state;
                last_change = Instant::now();
            }
        }

        // ---------------- SAFE SLEEP ----------------
        std::thread::sleep(Duration::from_millis(10));
    }
}