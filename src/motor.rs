use std::sync::mpsc;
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

    loop {
        if let Ok(cmd) = rx.recv() {
            let duty_percent = (cmd / 180.0 * 0.05) + 0.05;
            let duty = (duty_percent * max_duty) as u32;

            let _ = driver.set_duty(duty);
        }
    }
}