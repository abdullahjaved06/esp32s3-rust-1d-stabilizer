mod gyro;
mod encoder;
mod motor;
mod controller;

use esp_idf_hal::gpio::AnyIOPin; // Added for type safety
use esp_idf_hal::peripherals::Peripherals;
// use esp_idf_hal::gpio::interrupt::enable_isr_service;
use  esp_idf_hal::gpio::enable_isr_service;
use std::sync::mpsc;
use std::thread;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    
    log::info!("Starting the Application...");

    let peripherals = Peripherals::take().expect("Failed to take peripherals");
    // esp_idf_svc::hal::gpio::interrupt::task::enable_isr_service().unwrap();
    esp_idf_svc::sys::link_patches();
    enable_isr_service().unwrap();

    // --- HARDWARE DEFINITIONS ---
    /*MP650 Sensor */
    let sda: AnyIOPin = peripherals.pins.gpio5.into();   //gpio5 -> SDA
    let scl: AnyIOPin = peripherals.pins.gpio6.into();   //gpio6 -> SCL
    let i2c = peripherals.i2c0;
    /*Servo Motor */
    let servo_pin = peripherals.pins.gpio19.into();  //Servo Signal Pin -> gpio 19
    let timer = peripherals.ledc.timer0;
    let channel = peripherals.ledc.channel0;
    /*Rotary Encoder */
    let enc_a: AnyIOPin = peripherals.pins.gpio1.into();  // encoder pin A: gpio1
    let enc_b: AnyIOPin = peripherals.pins.gpio2.into();  // encoder pin B: gpio2
    let enc_sw: AnyIOPin = peripherals.pins.gpio3.into(); // encoder pin C: gpio3

    // --- CHANNEL SETUP ---
    let (tx_gyro, rx_ctrl_gyro) = mpsc::channel::<f32>();
    let (tx_enc, rx_ctrl_enc) = mpsc::channel::<f32>();
    let (tx_ctrl_motor, rx_motor) = mpsc::channel::<f32>();
    
    // a boolean channel for the freeze state
    let (tx_freeze, rx_freeze) = mpsc::channel::<bool>(); 

    // --- SPAWN TASKS ---

    // 1. Gyro Task
    thread::spawn(move || gyro::gyro_task(tx_gyro, sda, scl, i2c));

    // 2. Controller Task (Receives Gyro, Encoder Offset, and Freeze Signal)
    thread::spawn(move || controller::controller_task(rx_ctrl_gyro, rx_ctrl_enc, rx_freeze, tx_ctrl_motor));

    // 3. Motor Task
    thread::spawn(move || {
        motor::motor_task(rx_motor, servo_pin, timer, channel);
    });

    // 4. Encoder Task (Sends Offset and Freeze Signal)
    thread::spawn(move || {
        // Pass BOTH senders and ALL THREE pins
        encoder::encoder_task(tx_enc, tx_freeze, enc_a, enc_b, enc_sw);
    });

    log::info!("All tasks spawned. System running...");
    loop {
        thread::sleep(std::time::Duration::from_secs(100));
    }
}
