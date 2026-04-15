pub const NEUTRAL_SERVO_DEG: f32 = 90.0;
pub const DEFAULT_THRESHOLD_DEG: f32 = 10.0;
pub const MIN_THRESHOLD_DEG: f32 = 1.0;
pub const MAX_THRESHOLD_DEG: f32 = 45.0;
pub const THRESHOLD_STEP_DEG: f32 = 1.0;
pub const PROPORTIONAL_GAIN: f32 = -4.0;
pub const FILTER_ALPHA: f32 = 0.20;
pub const CONTROL_PERIOD_MS: u64 = 10;
pub const TELEMETRY_PERIOD_MS: u64 = 250;
pub const SHORT_PRESS_MS: u64 = 50;
pub const LONG_PRESS_MS: u64 = 1_000;

#[derive(Debug, Clone, Copy)]
pub enum EncoderButtonCommand {
    ToggleFreeze,
    ReturnToNeutral,
}

pub fn correction_command(angle_deg: f32, threshold_deg: f32) -> f32 {
    if angle_deg.abs() < threshold_deg {
        return NEUTRAL_SERVO_DEG;
    }

    (NEUTRAL_SERVO_DEG + angle_deg * PROPORTIONAL_GAIN).clamp(0.0, 180.0)
}
