use std::sync::mpsc;
use std::time::Duration;

use esp_idf_hal::ledc::*;
use esp_idf_hal::gpio::AnyIOPin;
use esp_idf_hal::units::FromValueType;

pub fn motor_task(
    rx: mpsc::Receiver<f32>,
    pin: AnyIOPin,
    timer: TIMER0,
    channel: CHANNEL0,
) {
    let timer_config = config::TimerConfig::new()
        .frequency(50.Hz().into())
        .resolution(Resolution::Bits14);

    let timer_driver = LedcTimerDriver::new(timer, &timer_config).unwrap();
    let mut driver = LedcDriver::new(channel, timer_driver, pin).unwrap();

    let max_duty = driver.get_max_duty() as f32;

    //  range for servo
    let min = 0.04;   // ~0.8 ms
    let max = 0.11;   // ~2.2 ms

    loop {
        if let Ok(cmd) = rx.recv() {
            let cmd = cmd.clamp(0.0, 180.0);

            let duty_percent = min + (cmd / 180.0) * (max - min);
            let duty = (duty_percent * max_duty) as u32;

            if let Err(e) = driver.set_duty(duty) {
            log::error!("PWM set_duty failed: {:?}", e);
        }
        }
    }
}