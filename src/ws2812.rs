//! WS2812 addressable LED strip driver using PIO.
//!
//! Drives a chain of WS2812 (NeoPixel) LEDs from a single GPIO data pin
//! via a PIO state machine. Each LED receives a 24-bit GRB color value.

use pio::{
    Assembler, JmpCondition, OutDestination, SetDestination, SideSet, Wrap,
    RP2040_MAX_PROGRAM_SIZE,
};

#[cfg(rp2040)]
use rp2040_hal as hal;
#[cfg(rp2350)]
use rp235x_hal as hal;

use hal::{
    pac::PIO0,
    pio::{
        PIOBuilder, PIOExt, PinDir, PinState, Running, ShiftDirection, StateMachine, Tx,
        ValidStateMachine,
    },
};

/// One RGB color for a single WS2812 LED.
#[derive(Clone, Copy, Default, defmt::Format)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const BLACK: Self = Self::new(0, 0, 0);

    /// Pack into a 24-bit GRB word as expected by WS2812 (sent MSB first).
    fn to_grb_word(self) -> u32 {
        ((self.g as u32) << 16) | ((self.r as u32) << 8) | (self.b as u32)
    }
}

/// WS2812 PIO program assembled at compile time.
///
/// Timing: SM clock = sys_clk / 8 = 150 MHz / 8 = 18.75 MHz -> 53.33 ns/cycle.
/// Each bit takes 23 cycles ~= 1.227 us (~815 kHz, within WS2812 tolerance).
///
///   T1 = 7  (high duration for a '0' bit)
///   T2 = 8  (low tail after the high pulse)
///   T3 = 8  (initial low before branching on the bit value)
fn ws2812_program() -> pio::Program<{ RP2040_MAX_PROGRAM_SIZE }> {
    let mut a =
        Assembler::<{ RP2040_MAX_PROGRAM_SIZE }>::new_with_side_set(SideSet::new(false, 1, false));

    // Set the data pin direction to output once at startup.
    a.set(SetDestination::PINDIRS, 1);

    let mut bitloop = a.label();
    let mut do_zero = a.label();

    a.bind(&mut bitloop);
    // out x, 1  side 0 [T3-1=7]
    a.out_with_delay_and_side_set(OutDestination::X, 1, 7, 0);
    // jmp !x, do_zero  side 1 [T1-1=6]
    a.jmp_with_delay_and_side_set(JmpCondition::XIsZero, &mut do_zero, 6, 1);
    // do_one: jmp bitloop  side 1 [T2-1=7]
    a.jmp_with_delay_and_side_set(JmpCondition::Always, &mut bitloop, 7, 1);
    // do_zero: nop  side 0 [T2-1=7]
    a.bind(&mut do_zero);
    a.nop_with_delay_and_side_set(7, 0);

    let prog = a.assemble_program();
    // Wrap from the last instruction (index 4) back to bitloop (index 1).
    prog.set_wrap(Wrap {
        source: 4,
        target: 1,
    })
}

/// Handle to a running WS2812 driver on one PIO state machine.
pub struct Ws2812<SM: ValidStateMachine> {
    tx: Tx<SM>,
    sm: StateMachine<SM, Running>,
}

impl<SM: ValidStateMachine> Ws2812<SM> {
    /// Send a frame of colors to the strip. `pixels.len()` = number of LEDs.
    /// Blocks until all data has been pushed into the TX FIFO.
    ///
    /// After the last pixel, waits for the TX FIFO to drain so the strip
    /// sees the required >50 µs reset (low) period before the next frame.
    pub fn write(&mut self, pixels: &[Rgb]) {
        for px in pixels {
            while !self.tx.write(px.to_grb_word()) {
                core::hint::spin_loop();
            }
        }
        // Wait for all data to be shifted out so the line goes low
        // (autopull stalls on empty FIFO → line stays low = reset pulse).
        while !self.tx.is_empty() {
            core::hint::spin_loop();
        }
    }
}

/// Initialize a WS2812 driver on PIO0 SM0 using the given data pin.
///
/// `data_pin_num` is the GPIO number (e.g. 0 for GP0) already configured
/// to `FunctionPio0`.
pub fn ws2812_init(
    pio: PIO0,
    resets: &mut hal::pac::RESETS,
    data_pin_num: u8,
) -> Ws2812<(PIO0, hal::pio::SM0)> {
    let (mut pio, sm0, _sm1, _sm2, _sm3) = pio.split(resets);

    let program = ws2812_program();
    let installed = pio.install(&program).unwrap();

    let (mut sm, _rx, tx) = PIOBuilder::from_installed_program(installed)
        .out_pins(data_pin_num, 1)
        .set_pins(data_pin_num, 1)
        .side_set_pin_base(data_pin_num)
        .autopull(true)
        .pull_threshold(24)
        .out_shift_direction(ShiftDirection::Left)
        .clock_divisor_fixed_point(8, 0)
        .build(sm0);

    // Belt-and-suspenders: also set the pin direction via the SM.
    sm.set_pindirs([(data_pin_num, PinDir::Output)]);
    // Drive the line low initially.
    sm.set_pins([(data_pin_num, PinState::Low)]);

    let sm = sm.start();

    Ws2812 { tx, sm }
}
