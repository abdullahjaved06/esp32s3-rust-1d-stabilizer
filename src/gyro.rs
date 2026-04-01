use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use esp_idf_hal::i2c::*;
use esp_idf_hal::units::FromValueType; // This helps with .kHz()
use mpu6050::*;

pub fn gyro_task(
    tx: mpsc::Sender<f32>, 
    sda: esp_idf_hal::gpio::AnyIOPin, 
    scl: esp_idf_hal::gpio::AnyIOPin, 
    i2c_peripheral: I2C0
) {
    log::info!("Gyro Task: Initializing I2C...");

    // Fix: Specify 400 as u32 so .kHz() works
    let config = I2cConfig::new().baudrate(400_u32.kHz().into());
    let i2c = I2cDriver::new(i2c_peripheral, sda, scl, &config)
        .expect("Failed to initialize I2C driver");

    let mut delay = esp_idf_hal::delay::FreeRtos;
    let mut mpu = Mpu6050::new(i2c);

    if let Err(e) = mpu.init(&mut delay) {
        log::error!("Failed to init MPU6050: {:?}", e);
        // Instead of returning, sleep so the thread doesn't die instantly
        loop { std::thread::sleep(Duration::from_secs(1)); }
    }

    log::info!("MPU6050 Initialized Successfully!");

    loop {
        // Fix: Method name is get_acc_angles
        match mpu.get_acc_angles() {
            Ok(angles) => {
                let tilt = angles.x; 
                log::info!("--> RAW GYRO ANGLE: {:.2}", tilt);
                if let Err(_) = tx.send(tilt) {
                    break;
                }
            }
            Err(e) => log::error!("Error reading MPU6050: {:?}", e),
        }

        thread::sleep(Duration::from_millis(1000));
    }
}