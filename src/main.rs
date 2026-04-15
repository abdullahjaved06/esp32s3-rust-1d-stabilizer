mod gyro;
mod encoder;
mod motor;
mod controller;

use esp_idf_hal::gpio::AnyIOPin;
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::gpio::enable_isr_service;
use esp_idf_hal::cpu::Core;
use esp_idf_hal::task::thread::ThreadSpawnConfiguration;

use std::ffi::CStr;

use std::sync::mpsc;
use std::thread;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::log::EspLogger::initialize_default();
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();
    enable_isr_service().unwrap();

    // -------- CHANNELS --------
    let (tx_gyro,   rx_gyro)   = mpsc::channel::<f32>();
    let (tx_enc,    rx_enc)    = mpsc::channel::<f32>();
    let (tx_freeze, rx_freeze) = mpsc::channel::<bool>();
    let (tx_motor,  rx_motor)  = mpsc::channel::<f32>();

    // -------- GYRO → Core 0, high priority --------
    let sda: AnyIOPin = peripherals.pins.gpio5.into();
    let scl: AnyIOPin = peripherals.pins.gpio6.into();
    let i2c = peripherals.i2c0;

    ThreadSpawnConfiguration {
        name: Some(c"gyro_task"),
        stack_size: 4096,
        priority: 15,                        // high: sensor must not miss samples
        pin_to_core: Some(Core::Core0),
        ..Default::default()
    }.set().unwrap();

    thread::spawn(move || {
        gyro::gyro_task(tx_gyro, sda, scl, i2c);
    });

    // -------- ENCODER → Core 0, medium priority --------
    ThreadSpawnConfiguration {
        name: Some(c"encoder_task"),
        stack_size: 4096,
        priority: 10,
        pin_to_core: Some(Core::Core0),
        ..Default::default()
    }.set().unwrap();

    thread::spawn(move || {
        encoder::encoder_task(
            tx_enc,
            tx_freeze,
            peripherals.pins.gpio4.into(),
            peripherals.pins.gpio2.into(),
            peripherals.pins.gpio3.into(),
        );
    });

    // -------- MOTOR → Core 1, high priority --------
    ThreadSpawnConfiguration {
        name: Some(c"motor_task"),
        stack_size: 4096,
        priority: 15,                        // high: PWM timing sensitive
        pin_to_core: Some(Core::Core1),
        ..Default::default()
    }.set().unwrap();

    thread::spawn(move || {
        motor::motor_task(
            rx_motor,
            peripherals.pins.gpio7.into(),
            peripherals.ledc.timer0,
            peripherals.ledc.channel0,
        );
    });

    // -------- CONTROLLER → Core 1, highest priority --------
    ThreadSpawnConfiguration {
        name: Some(c"controller"),
        stack_size: 8192,                    // larger: does float math + logic
        priority: 20,                        // highest: real-time decisions
        pin_to_core: Some(Core::Core1),
        ..Default::default()
    }.set().unwrap();

    thread::spawn(move || {
        controller::controller_task(rx_gyro, rx_enc, rx_freeze, tx_motor);
    });

    // Main loop — just keeps main thread alive
    loop {
        thread::sleep(std::time::Duration::from_secs(100));
    }
}