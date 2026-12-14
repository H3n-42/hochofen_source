//! Molten iron flow animation on a WS2812 LED strip.
//!
//! A bright "head" of molten iron travels from the furnace end (LED 0)
//! down the strip with a fading tail, like a comet. The animation loops
//! continuously while the furnace is running.

use crate::ws2812::Rgb;

/// Number of LEDs in the iron stream strip.
pub const NUM_LEDS: usize = 16;

/// Color palette for the iron flow, from hottest (head) to coolest (tail end).
/// Each step is one LED position behind the head.
const PALETTE: [Rgb; NUM_LEDS] = [
    Rgb::new(255, 255, 220), // white-hot
    Rgb::new(255, 240, 160), //
    Rgb::new(255, 220, 100), //
    Rgb::new(255, 200, 60),  //
    Rgb::new(255, 180, 30),  //
    Rgb::new(255, 155, 15),  //
    Rgb::new(240, 130, 8),   //
    Rgb::new(220, 105, 4),   //
    Rgb::new(195, 80, 2),    //
    Rgb::new(165, 60, 1),    //
    Rgb::new(135, 45, 0),    //
    Rgb::new(105, 32, 0),    //
    Rgb::new(75, 22, 0),     //
    Rgb::new(48, 14, 0),     //
    Rgb::new(28, 8, 0),      //
    Rgb::new(14, 4, 0),      // nearly dark
];

/// Iron flow animation state.
pub struct IronFlow {
    /// Current head position (0 = furnace tap hole).
    head: usize,
    /// Frame buffer written to the strip each update.
    frame: [Rgb; NUM_LEDS],
}

impl IronFlow {
    pub fn new() -> Self {
        Self {
            head: 0,
            frame: [Rgb::BLACK; NUM_LEDS],
        }
    }

    /// Advance the animation by one step and return the new frame.
    ///
    /// The head moves one LED forward; each LED behind the head shows
    /// the palette color for its distance from the head. When the head
    /// reaches the end, it wraps back to 0 (continuous pour).
    pub fn step(&mut self) -> &[Rgb; NUM_LEDS] {
        self.head = (self.head + 1) % NUM_LEDS;

        for i in 0..NUM_LEDS {
            // Distance behind the head (wrapping).
            let dist = (self.head + NUM_LEDS - i) % NUM_LEDS;
            self.frame[i] = if dist < NUM_LEDS {
                PALETTE[dist]
            } else {
                Rgb::BLACK
            };
        }

        &self.frame
    }

    /// Current frame without advancing.
    pub fn frame(&self) -> &[Rgb; NUM_LEDS] {
        &self.frame
    }
}
