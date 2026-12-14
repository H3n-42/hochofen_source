# Wiring Diagram — Blast Furnace LED Simulation

## Overview

```
12V PSU → Step-Down (5V) → WS2812 LED Strip (power)
                              ↑ common GND with Pico
Pico 2 GP0 → [470Ω] → WS2812 DIN (data)
Pico 2 GP25 → onboard LED (furnace indicator, built-in)
Pico 2 powered via USB or 5V → VSYS pin
```

## Mermaid Diagram

```mermaid
flowchart LR
    subgraph PSU["Power Supply"]
        V12["12V PSU"]
        Buck["Step-Down Converter<br/>12V → 5V"]
        V12 --> Buck
    end

    subgraph Strip["WS2812 LED Strip (16 LEDs)"]
        VCC["VCC"]
        GND_S["GND"]
        DIN["DIN"]
        CAP["100µF cap<br/>across VCC/GND"]
    end

    subgraph Pico["Raspberry Pi Pico 2"]
        VSYS["VSYS<br/>(USB or 5V)"]
        GND_P["GND"]
        GP0["GP0"]
        GP25["GP25 (onboard LED)"]
        R["470Ω resistor"]
    end

    Buck -->|"5V"| VCC
    Buck -->|"GND"| GND_S
    GND_S ---|"common GND"| GND_P
    GP0 --> R --> DIN
    VSYS -.->|"USB or 5V from step-down"| Buck
    GP25 --> LED["Furnace indicator<br/>(built-in, no wire)"]

    style Buck fill:#f9f,stroke:#333
    style Strip fill:#ffe,stroke:#333
    style Pico fill:#efe,stroke:#333
    style CAP fill:#fff,stroke:#999,stroke-dasharray: 5 5
```

## Connection Table

| From | To | Wire |
|------|-----|------|
| 12V PSU | Step-down converter input | Power |
| Step-down 5V out | WS2812 strip VCC | Power |
| Step-down GND | WS2812 strip GND **and** Pico GND | Common ground (mandatory) |
| Pico GP0 | 470Ω resistor → WS2812 DIN | Data signal |
| Pico VSYS | USB (or 5V from step-down) | Pico power — never 3V3 |
| Pico GP25 | Nothing external | Onboard LED, already on PCB |

## Components

| Component | Value / Part | Purpose |
|-----------|-------------|---------|
| Series resistor | 470Ω | Protects GP0 from inrush current on data line |
| Decoupling capacitor | 100µF electrolytic | Smooths current spikes across strip VCC/GND |
| Level shifter (optional) | 74AHCT125 | 3.3V → 5V logic if strip flickers |

## Power Budget

- 16 WS2812 LEDs at full white: ~960 mA at 5V (~4.8W)
- Step-down converter should supply **≥ 1.5A at 5V**
- Pico 2 draws ~50–100 mA — power via USB or VSYS pin

## Notes

- **Common ground** between Pico and LED strip is mandatory — without it the data signal has no voltage reference.
- Power the Pico via **USB** or feed 5V into the **VSYS** pin. Do not connect 5V to the 3V3 pin.
- If the strip shows flickering or wrong colors, the 3.3V logic from GP0 may be marginal for a 5V-powered strip. Add a 74AHCT125 level shifter between GP0 and DIN.
