mod gyro;
mod encoder;
mod motor;
mod controller;

use esp_idf_hal::gpio::AnyIOPin; // Added for type safety
use esp_idf_hal::peripherals::Peripherals;
use std::sync::mpsc;
use std::thread;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    
    log::info!("Starting Stabilizer (Gyro Test Mode)...");

    // 1. Get the hardware access
    let peripherals = Peripherals::take().expect("Failed to take peripherals");

    // 2. Define Gyro Hardware (Explicitly tell Rust these are AnyIOPin)
    let sda: AnyIOPin = peripherals.pins.gpio5.into(); 
    let scl: AnyIOPin = peripherals.pins.gpio6.into();
    let i2c = peripherals.i2c0;

    // --- CHANNEL SETUP ---
    let (tx_gyro, rx_ctrl_gyro) = mpsc::channel::<f32>();
    let (tx_enc, rx_ctrl_enc) = mpsc::channel::<f32>();
    let (tx_ctrl_motor, rx_motor) = mpsc::channel::<f32>();

    let servo_pin = peripherals.pins.gpio19.into();
    let timer = peripherals.ledc.timer0;
    let channel = peripherals.ledc.channel0;

    let enc_a: AnyIOPin = peripherals.pins.gpio1.into();
    let enc_b: AnyIOPin = peripherals.pins.gpio2.into();
    // --- SPAWN TASKS ---

    // 1. Gyro Task: This is the only one with hardware for now
    thread::spawn(move || gyro::gyro_task(tx_gyro, sda, scl, i2c));

    // 2. Controller Task: Just passes data through
    thread::spawn(move || controller::controller_task(rx_ctrl_gyro, rx_ctrl_enc, tx_ctrl_motor));

    // 3. Motor Task: 
    thread::spawn(move || {
        motor::motor_task(rx_motor, servo_pin, timer, channel);
    });

    // 4. Encoder Task: Using your "1 argument" version on the main thread
    thread::spawn(move || {
        encoder::encoder_task(tx_enc, enc_a, enc_b);
    });
    // Keep the main thread alive or let it sleep
    log::info!("All tasks spawned. System running...");
    loop {
        thread::sleep(std::time::Duration::from_secs(100));
    }
}
