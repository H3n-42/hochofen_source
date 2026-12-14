//! Blast furnace simulation with WS2812 iron-flow LED strip.
//!
//! Hardware:
//!   - GP0  → WS2812 data line (16-LED strip showing flowing molten iron)
//!   - GP25 → onboard LED (pulsing furnace indicator)
//!
//! Runs on Raspberry Pi Pico (RP2040, Cortex-M0+) or Pico 2 (RP2350, Cortex-M33).

#![no_std]
#![no_main]

mod furnace;
mod iron_flow;
mod ws2812;

use defmt::*;
use defmt_rtt as _;
use embedded_hal::delay::DelayNs;
#[cfg(target_arch = "riscv32")]
use panic_halt as _;
#[cfg(target_arch = "arm")]
use panic_probe as _;

use hal::entry;

#[cfg(rp2350)]
use rp235x_hal as hal;

#[cfg(rp2040)]
use rp2040_hal as hal;

#[unsafe(link_section = ".boot2")]
#[used]
#[cfg(rp2040)]
pub static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_W25Q080;

#[unsafe(link_section = ".start_block")]
#[used]
#[cfg(rp2350)]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

/// External crystal on the Pico board is 12 MHz.
const XTAL_FREQ_HZ: u32 = 12_000_000u32;

/// GPIO pin used for the WS2812 data line.
const WS2812_DATA_PIN: u8 = 0;

/// Number of LEDs on the strip.
const NUM_LEDS: usize = iron_flow::NUM_LEDS;

/// Frame duration for the main loop (33 ms ≈ 30 fps).
const FRAME_DURATION_US: u32 = 33_000;

/// How many frames between each iron-flow step (slower = smoother pour).
const FLOW_STEP_EVERY_FRAMES: u32 = 3;

#[entry]
fn main() -> ! {
    info!("Hochofen starting");

    let mut pac = hal::pac::Peripherals::take().unwrap();

    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap();

    #[cfg(rp2040)]
    let mut timer = hal::Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    #[cfg(rp2350)]
    let mut timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);

    let sio = hal::Sio::new(pac.SIO);

    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // GP0 → PIO0 function for WS2812 data line.
    let _ws2812_pin = pins.gpio0.into_function::<hal::gpio::FunctionPio0>();

    // GP25 → onboard LED for furnace indicator.
    let mut furnace_pin = pins.gpio25.into_push_pull_output();

    // Diagnostic: blink LED 3 times fast to confirm we reach this point.
    use embedded_hal::digital::OutputPin;
    for _ in 0..3 {
        let _ = furnace_pin.set_high();
        timer.delay_ms(100);
        let _ = furnace_pin.set_low();
        timer.delay_ms(100);
    }

    // Initialize WS2812 driver on PIO0 SM0.
    let mut strip = ws2812::ws2812_init(pac.PIO0, &mut pac.RESETS, WS2812_DATA_PIN);

    // Initialize furnace LED and iron flow animation.
    let mut furnace_led = furnace::FurnaceLed::new(furnace_pin);
    let mut iron_flow = iron_flow::IronFlow::new();

    // ── Startup self-test: light all LEDs solid colors sequentially ──
    info!("Self-test: red");
    strip.write(&[ws2812::Rgb::new(80, 0, 0); NUM_LEDS]);
    timer.delay_ms(500);

    info!("Self-test: green");
    strip.write(&[ws2812::Rgb::new(0, 80, 0); NUM_LEDS]);
    timer.delay_ms(500);

    info!("Self-test: blue");
    strip.write(&[ws2812::Rgb::new(0, 0, 80); NUM_LEDS]);
    timer.delay_ms(500);

    info!("Self-test: off");
    strip.write(&[ws2812::Rgb::BLACK; NUM_LEDS]);
    timer.delay_ms(200);

    info!("Self-test passed, entering main loop");

    let mut last_frame = timer.get_counter();
    let mut frame_count: u32 = 0;

    loop {
        let now = timer.get_counter();
        let elapsed = now - last_frame;
        let elapsed_us = elapsed.to_micros() as u32;

        if elapsed_us >= FRAME_DURATION_US {
            last_frame = now;
            frame_count += 1;

            // Advance iron flow animation every N frames.
            if frame_count % FLOW_STEP_EVERY_FRAMES == 0 {
                let frame = iron_flow.step();
                strip.write(frame);
            }

            // Update furnace LED pulse.
            furnace_led.update(FRAME_DURATION_US / 1000);

            if frame_count % 30 == 0 {
                info!("frame={}", frame_count);
            }
        }
    }
}

/// Program metadata for `picotool info`
#[unsafe(link_section = ".bi_entries")]
#[used]
pub static PICOTOOL_ENTRIES: [hal::binary_info::EntryAddr; 5] = [
    hal::binary_info::rp_cargo_bin_name!(),
    hal::binary_info::rp_cargo_version!(),
    hal::binary_info::rp_program_description!(c"Blast Furnace LED Simulation"),
    hal::binary_info::rp_cargo_homepage_url!(),
    hal::binary_info::rp_program_build_attribute!(),
];
