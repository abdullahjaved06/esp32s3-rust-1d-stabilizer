# ESP32 1D Stabilizer (Gyroscope-Based Servo Control)

## Overview

This project implements a real-time embedded stabilization system using the ESP32-S3.

A **MPU6050 gyroscope + accelerometer** is used to estimate tilt angle, and a servo motor actively compensates for this motion by rotating in the opposite direction.

The system behaves like a simple 1D stabilizer:
when the device tilts, the servo reacts proportionally to counteract the movement.

A rotary encoder is used as a live tuning interface to adjust system sensitivity (threshold), and its push button is used for runtime control of system state.

---

## Key Features

- Real-time tilt estimation using MPU6050 (I2C)
- Complementary filter (sensor fusion: gyro + accelerometer)
- Proportional servo control with deadband threshold
- Runtime-adjustable sensitivity via rotary encoder
- Freeze/unfreeze control (state hold)
- System reset to neutral (90°)
- Multi-threaded design using Rust + ESP-IDF 

---

## Hardware Components

- ESP32-S3
- MPU6050 (I2C sensor)
- Servo motor 
- Rotary encoder with push button
- External 5V power supply for servo (optional)



---

## Wiring

### MPU6050 (I2C)
- SDA → GPIO 5  
- SCL → GPIO 6  
- VCC → 3.3V  
- GND → GND  

### Servo Motor (PWM via LEDC)
- Signal → GPIO 7  
- VCC → 5V external supply  
- GND → Common ground  

### Rotary Encoder
- A → GPIO 4  
- B → GPIO 2  
- Button → GPIO 3  

---

## System Architecture

The system follows a modular real-time pipeline:

Gyroscope → Controller → Motor  
Encoder → Controller  

Each component runs in a **separate RTOS task**, and communication is handled using Rust `mpsc` channels to avoid shared memory issues.

---

## Gyroscope Processing

The MPU6050 provides:
- Angular velocity (gyroscope)
- Acceleration (accelerometer)

However:
- Gyroscope alone drifts over time
- Accelerometer is noisy under motion

### Sensor Fusion (Complementary Filter)

To solve this tradeoff, a complementary filter is used:

θ = α(θ + ω·dt) + (1 - α)θ_acc  

In implementation:

θ = 0.90(θ + gyro·dt) + 0.10(acc_angle)  

### Interpretation:
- Gyro → fast response (short-term motion)
- Accelerometer → long-term stability (drift correction)

This provides stable and smooth angle estimation.

---

## Motor Control (Servo)

The servo is controlled using PWM at 50Hz (20ms period).

Servo position is mapped from angle:

- 0°   → left limit  
- 90°  → neutral  
- 180° → right limit  

### Mapping concept:

servo_angle = 90 + normalized_angle × 90  

Where normalized angle is derived from measured tilt.

---

## Control Strategy

A simple proportional + threshold-based controller is used.

### Why threshold is used?

Small movements around zero are ignored to:
- reduce jitter
- avoid motor oscillation
- filter sensor noise

### Control logic:

- If |angle| < threshold → no movement (deadzone)
- If |angle| ≥ threshold → proportional correction

---

## Rotary Encoder Design

The encoder serves two roles:

### 1. Rotation (Polling)

- Implemented using GPIO polling
- No interrupts used for rotation

**Reason:**
- Encoder produces frequent transitions
- Interrupt-based handling would overload CPU
- Polling at fixed interval is more stable for real-time loop

---

### 2. Button (Interrupt)

- Interrupt used for push button only
- Detects:
  - Short press → toggle freeze
  - Long press (>1s) → reset system

**Why interrupts are used here?**
- Button events are asynchronous
- Must not be missed
- Timing matters for long press detection

---

## Unsafe Usage (Important Design Decision)

Some ESP-IDF GPIO interrupt APIs require `unsafe` Rust blocks. but it is used carefully.

### Why unsafe was required:

- ISR (interrupt service routines) run outside Rust safety guarantees
- ESP-IDF requires raw callback registration
- Rust cannot guarantee lifetime safety in ISR context

### Design evolution:

Initial implementation used encoder A/B interrupts, but this caused:
- unstable readings
- missed transitions
- race conditions

### Final design choice:
- Rotation → polling (stable + deterministic)
- Button → interrupt (event-driven + reliable)

This hybrid design improved system stability significantly.

---

## Threading Model

| Task            | Core | Priority | Function |
|-----------------|------|----------|----------|
| gyro_task       | 0    | High     | sensor reading |
| encoder_task    | 0    | Medium   | user input |
| controller_task | 1    | Highest  | control logic |
| motor_task      | 1    | High     | PWM output |

---

## Real-Time Considerations

- Non-blocking communication (`try_recv`)
- Fixed loop timing (10ms control cycle)
- ISR kept minimal (no heavy computation)
- Watchdog sensitivity considered

---

## Stability Improvements

- Deadband filtering (threshold logic)
- Complementary filter for drift reduction
- Encoder debouncing
- Output smoothing (low-pass filter)

filtered_output = 0.85·previous + 0.15·new  

---

## Known Limitations

- Encoder may still show minor jitter under fast rotation
- Gyro drift depends on calibration quality
- No PID controller implemented (only proportional control)

---

## Build & Run

```bash
cargo build
cargo run

- the proejct size will be big, so you have to remove these files and do a cargo clean, in order to share with someone.
rm -rf .embuild/
rm -rf target/
cargo clean