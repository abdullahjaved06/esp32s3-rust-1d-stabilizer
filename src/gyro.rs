use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use esp_idf_hal::i2c::*;
use esp_idf_hal::gpio::AnyIOPin;
use esp_idf_hal::units::FromValueType;
use mpu6050::*;

pub fn gyro_task(
    tx: mpsc::Sender<f32>,
    sda: AnyIOPin,
    scl: AnyIOPin,
    i2c_peripheral: I2C0,
) {
    let config = I2cConfig::new().baudrate(400_u32.kHz().into());
    let i2c = I2cDriver::new(i2c_peripheral, sda, scl, &config).unwrap();

    let mut delay = esp_idf_hal::delay::FreeRtos;
    let mut mpu = Mpu6050::new(i2c);
    mpu.init(&mut delay).unwrap();

    let mut angle: f32 = 0.0;
    let mut last = Instant::now();

    use std::f32::consts::PI;

    loop {
        let dt = last.elapsed().as_secs_f32();
        last = Instant::now();

        if let Ok(gyro) = mpu.get_gyro() {
            if let Ok(acc) = mpu.get_acc_angles() {

                let gyro_rate = gyro.x * 180.0 / PI;
                let accel_angle = acc.x * 180.0 / PI;

                angle = 0.90 * (angle + gyro_rate * dt)
                      + 0.10 * accel_angle;

                // send to controller 
                if let Err(e) = tx.send(angle) {
                log::error!("Gyro send failed: {:?}", e);
                }
                // log::info!("angle: {}",angle); // it can slow down, just for debugging.
            }
        }

        thread::sleep(Duration::from_millis(10)); 
    }
}