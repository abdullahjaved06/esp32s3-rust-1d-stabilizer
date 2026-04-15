# One-Dimensional Stabilizer on ESP32-S3

This project implements a one-dimensional stabilizer using Rust on ESP-IDF for the ESP32-S3. The system reads the tilt angle from an MPU6050, compares it against a configurable threshold, and commands a servo motor to compensate in the opposite direction.

The implementation follows the project requirements from `project.pdf`:

- gyroscope integration with angle estimation relative to a startup reference,
- servo control with proportional correction,
- runtime threshold adjustment using a rotary encoder,
- conditional actuation only when the threshold is exceeded,
- short press to freeze/unfreeze motor updates,
- long press to return the servo to the neutral position.

## System Architecture

The application is split into independent RTOS tasks that communicate through channels:

- `gyro_task` on `Core0`: reads the MPU6050 over I2C, calibrates the startup reference, and publishes the estimated angle.
- `encoder_task` on `Core0`: reads the rotary encoder, updates the threshold, and sends button commands.
- `controller_task` on `Core1`: applies the threshold logic, proportional control, smoothing, and telemetry reporting.
- `motor_task` on `Core1`: converts servo angle commands into PWM duty cycles.

This separation keeps the design modular and makes the control flow easy to explain during the demo.

## Control Behavior

- Default threshold: `10 deg`
- Threshold range: `1 deg` to `45 deg`
- Control loop period: `10 ms`
- Gyroscope sampling period: `5 ms`
- Servo neutral position: `90 deg`

Behavior:

- If `|angle| < threshold`, the servo returns to neutral.
- If `|angle| >= threshold`, the servo moves proportionally in the opposite direction.
- A short button press toggles freeze mode, keeping the current servo position.
- A long button press sends the servo back to neutral and keeps it there until the next short press resumes tracking.

## Wiring Used in Code

Update these pins if your hardware wiring is different:

- MPU6050 SDA: `GPIO5`
- MPU6050 SCL: `GPIO6`
- Rotary encoder A: `GPIO4`
- Rotary encoder B: `GPIO2`
- Rotary encoder switch: `GPIO3`
- Servo signal: `GPIO7`

Important: power the MPU6050 with `3.3V` only.

## Serial Monitor Output

The controller periodically prints telemetry to the serial monitor:

- measured angle,
- active threshold,
- servo command,
- controller state (`active` or `frozen`).

This makes debugging and live demonstration easier.

## Build and Flash

Make sure the ESP-IDF Rust toolchain is installed, then run:

```bash
cargo build
```

To flash and monitor on the board:

```bash
cargo run
```

## Demo Notes

For the defense/demo, a simple presentation flow is:

1. Power the board while the system is in its reference orientation.
2. Show the threshold changing with the encoder.
3. Tilt the sensor below the threshold and show that the servo stays neutral.
4. Tilt beyond the threshold and show proportional correction.
5. Short press the encoder button to freeze the servo.
6. Long press the encoder button to return the servo to neutral.

## Project Files

- `src/main.rs`: task creation, pin configuration, channel setup
- `src/gyro.rs`: MPU6050 acquisition and angle estimation
- `src/encoder.rs`: rotary encoder and button handling
- `src/controller.rs`: threshold logic and motor command generation
- `src/motor.rs`: PWM-based servo control
- `src/control.rs`: shared constants and control commands
