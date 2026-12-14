# Hochofen — Blast Furnace LED Simulation

WS2812 iron-flow animation on a Raspberry Pi Pico (RP2040).

- **GP0** → WS2812 data line (16-LED strip)
- **GP25** → onboard LED (pulsing furnace indicator)

See [WIRING.md](WIRING.md) for the full wiring diagram and power budget.

## Prerequisites

```bash
rustup target add thumbv6m-none-eabi
cargo install elf2uf2-rs
cargo install flip-link        # linker, required by .cargo/config.toml
```

## Compile

```bash
cargo build --release --target thumbv6m-none-eabi
```

The chip is selected via the `.pico-rs` file in the project root:

| `.pico-rs` contents | Target | Board |
|---|---|---|
| `rp2040` | `thumbv6m-none-eabi` | Raspberry Pi Pico (RP2040) |
| `rp2350` | `thumbv8m.main-none-eabihf` | Raspberry Pi Pico 2 (RP2350) |

## Convert ELF → UF2

Use `elf2uf2-rs` (the standard rp-rs tool). Do **not** use `uf2conv` v0.1 — it produces malformed UF2 files that the bootloader silently rejects.

```bash
elf2uf2-rs target/thumbv6m-none-eabi/release/hochofen hochofen.uf2
```

## Flash

1. Hold the **BOOTSEL** button on the Pico while plugging USB into your PC.
2. A removable drive named **`RPI-RP2`** appears (with `INDEX.HTM` and `INFO_UF2.TXT`).
3. Copy `hochofen.uf2` onto the drive.
4. **Right-click the drive → Eject** (Windows buffers writes; waiting is not enough).
5. The drive disappears and the Pico reboots into the firmware.
6. Unplug and replug normally (no BOOTSEL) — the firmware runs.

## Verify it's running

- Onboard LED (GP25) blinks 3× fast at startup, then pulses ~1 s on / 1 s off.
- WS2812 strip runs a self-test: all red → green → blue → off, then the molten-iron flow animation.
- If you reconnect in BOOTSEL mode and the `RPI-RP2` drive reappears with no firmware, the flash did not persist — try again with Eject.

## Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| Drive never appears | BOOTSEL not held during plug-in | Hold BOOTSEL, then plug USB |
| Drive stays after copy | UF2 rejected (wrong family ID) or write buffered | Use `elf2uf2-rs`; always Eject |
| Drive disappears but LED dark | Firmware flashed but panics on boot | Check defmt logs with `probe-rs` |
| `cargo build` fails on imports | Wrong target | Use `--target thumbv6m-none-eabi` for RP2040 |
