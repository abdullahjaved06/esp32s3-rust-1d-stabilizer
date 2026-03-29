mod gyro;
mod encoder;
mod motor;
mod controller;

use esp_idf_hal::task::thread::ThreadSpawnConfiguration;
use std::ffi::CStr;
use std::sync::mpsc;
use std::thread;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    
    log::info!("Starting Stabilizer Applicatio...");

    // --- CHANNEL SETUP ---
    let (tx_gyro, rx_ctrl_gyro) = mpsc::channel::<f32>();
    let (tx_enc, rx_ctrl_enc) = mpsc::channel::<f32>();
    let (tx_ctrl_motor, rx_motor) = mpsc::channel::<f32>();

    // --- SPAWN TASKS ---

    // 1. Gyro Task (Core 0 - High Priority)
    ThreadSpawnConfiguration {
        name: Some(CStr::from_bytes_with_nul(b"Gyro_Task\0")?),
        pin_to_core: Some(esp_idf_hal::cpu::Core::Core0),
        ..Default::default()
    }.set()?;
    thread::spawn(move || gyro::gyro_task(tx_gyro));

    // 2. Controller Task (Core 1)
    ThreadSpawnConfiguration {
        name: Some(CStr::from_bytes_with_nul(b"Ctrl_Task\0")?),
        pin_to_core: Some(esp_idf_hal::cpu::Core::Core1),
        ..Default::default()
    }.set()?;
    thread::spawn(move || controller::controller_task(rx_ctrl_gyro, rx_ctrl_enc, tx_ctrl_motor));

    // 3. Motor Task (Core 1)
    thread::spawn(move || motor::motor_task(rx_motor));

    // 4. Encoder Task (Main Thread / Core 0)
    // We can run the encoder on the main thread to save resources
    encoder::encoder_task(tx_enc);

    Ok(())
}