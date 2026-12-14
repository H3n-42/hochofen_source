//! Furnace onboard LED — slow pulsing glow while the furnace is active.

use embedded_hal::digital::OutputPin;

/// Pulsing furnace indicator on a single GPIO (e.g. the onboard LED).
pub struct FurnaceLed<P: OutputPin> {
    pin: P,
    /// Elapsed time in milliseconds since last toggle decision.
    elapsed_ms: u32,
    /// Current on/off state.
    on: bool,
}

impl<P: OutputPin> FurnaceLed<P> {
    pub fn new(pin: P) -> Self {
        Self {
            pin,
            elapsed_ms: 0,
            on: false,
        }
    }

    /// Advance the pulse by `dt_ms` milliseconds and update the LED.
    ///
    /// The furnace LED breathes with a ~2 second period (1 s on, 1 s off).
    pub fn update(&mut self, dt_ms: u32) {
        self.elapsed_ms += dt_ms;
        const HALF_PERIOD_MS: u32 = 1000;

        if self.elapsed_ms >= HALF_PERIOD_MS {
            self.elapsed_ms = 0;
            self.on = !self.on;
            if self.on {
                let _ = self.pin.set_high();
            } else {
                let _ = self.pin.set_low();
            }
        }
    }
}
