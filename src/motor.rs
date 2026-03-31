use std::thread;
use std::time::Duration;
use esp_idf_hal::ledc::config::TimerConfig;
use esp_idf_hal::ledc::*;
use esp_idf_hal::gpio::AnyIOPin;
use esp_idf_hal::units::FromValueType;

pub fn motor_task(
    _rx: std::sync::mpsc::Receiver<f32>, 
    pin: AnyIOPin, 
    timer: esp_idf_hal::ledc::TIMER0,   
    channel: esp_idf_hal::ledc::CHANNEL0 
) {
    log::info!("!!! MOTOR TEST MODE: Sweeping Servo !!!");

    // 1. Setup PWM Timer (50Hz)
    let timer_config = TimerConfig::new()
        .frequency(esp_idf_hal::units::FromValueType::Hz(50).into())
        .resolution(Resolution::Bits14);
    let timer_driver = LedcTimerDriver::new(timer, &timer_config).unwrap();

    // 2. Setup Channel
    let mut driver = LedcDriver::new(channel, timer_driver, pin).unwrap();
    let max_duty = driver.get_max_duty();

    // 3. Define our test positions (Duty cycles for 1ms, 1.5ms, 2ms)
    // At 14-bit resolution (16384), these are roughly:
    let left = (max_duty as f32 * 0.05) as u32;   // 5% - 90 degrees Left
    let center = (max_duty as f32 * 0.075) as u32; // 7.5% - Center
    let right = (max_duty as f32 * 0.10) as u32;  // 10% - 90 degrees Right

    loop {
        log::info!("Moving LEFT");
        driver.set_duty(left).unwrap();
        thread::sleep(Duration::from_millis(2000));

        log::info!("Moving CENTER");
        driver.set_duty(center).unwrap();
        thread::sleep(Duration::from_millis(2000));

        log::info!("Moving RIGHT");
        driver.set_duty(right).unwrap();
        thread::sleep(Duration::from_millis(2000));
    }
}