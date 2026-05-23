# Rust CHIP-8 Emulator

A CHIP-8 emulator written in Rust, supporting the classic 8-bit virtual machine instruction set. This emulator can run original CHIP-8 ROMs with accurate CPU timing and display rendering.

## Features

- **Full CHIP-8 Instruction Set**: Implements all 35 opcodes of the CHIP-8 virtual machine
- **Accurate Timing**: ~540 Hz CPU clock with 60 Hz timer synchronization
- **Graphics Rendering**: 64×32 pixel display with retro green-on-black color scheme
- **Keyboard Input**: Full 16-key hexadecimal keypad support
- **Audio**: Sound timer implementation (hardware placeholder)
- **ROM Loading**: Command-line ROM file loading support

## Project Structure

```
chip8/
├── src/
│   ├── main.rs          # Main emulation loop, window management, input handling
│   └── cpu.rs           # CHIP-8 CPU implementation with all opcodes
├── roms/                # Directory for CHIP-8 ROM files
├── Cargo.toml           # Rust project manifest
└── README.md            # This file
```

## Building

### Prerequisites

- Rust 1.70+ (with Cargo)
- Windows (minifb requires platform-specific dependencies)

### Compile

```bash
cargo build --release
```

## Usage

Run the emulator with a CHIP-8 ROM file:

```bash
cargo run -- <path_to_rom.ch8>
```

### Example

```bash
cargo run -- ./roms/PONG.ch8
```

### Keyboard Mapping

The CHIP-8 uses a 16-key hexadecimal keypad. Keys are mapped as follows:

```
CHIP-8 Keypad    →    PC Keyboard
┌─────────────┐       ┌─────────────┐
│ 1  2  3  C  │       │ 1  2  3  4  │
│ 4  5  6  D  │   →   │ Q  W  E  R  │
│ 7  8  9  E  │       │ A  S  D  F  │
│ A  0  B  F  │       │ Z  X  C  V  │
└─────────────┘       └─────────────┘
```

**Note**: The CHIP-8 keypad is arranged in hexadecimal (0-F), not sequentially.

### Controls

- **Escape**: Exit the emulator

## Architecture

### CPU (`src/cpu.rs`)

The `Cpu` struct manages:
- **Memory**: 4096 bytes (standard CHIP-8 memory map)
- **Registers**: 16 general-purpose 8-bit registers (V0-VF)
- **Index Register (I)**: 16-bit register for memory addressing
- **Program Counter (PC)**: Starts at 0x200 (where CHIP-8 programs load)
- **Stack**: 16 levels for function calls
- **Display**: 64×32 pixel framebuffer
- **Timers**: Delay and sound timers (decrement at 60 Hz)
- **Keypad**: 16-key state tracking

### Opcodes

All 35 CHIP-8 opcodes are implemented, including:
- **Arithmetic**: ADD, SUB, AND, OR, XOR, SHL, SHR
- **Memory**: LD (load/store), I register manipulation
- **Control Flow**: JP (jump), CALL, RET, skip instructions
- **Graphics**: DRW (sprite drawing with collision detection)
- **Input**: SKP (skip if key pressed), SKNP (skip if key not pressed)
- **Timers**: Delay and sound timer operations
- **Random**: RND (random number generation)

### Execution Model

```
Main Loop (60 FPS):
  1. Input → Update keypad state
  2. Execute → 9 CPU cycles per frame (~540 Hz)
  3. Timers → Decrement delay/sound timers (60 Hz)
  4. Render → Convert display buffer to screen
  5. Display → Show via minifb window
```

## Dependencies

- **[rand](https://crates.io/crates/rand)** (0.8.5): Random number generation for RND opcode
- **[minifb](https://crates.io/crates/minifb)** (0.27.0): Cross-platform window creation and pixel rendering

## Display

The emulator renders the 64×32 pixel display at 16× scale (1024×512 pixels) for visibility on modern monitors. The color scheme is:
- **Pixel ON**: Retro green (`0xFF00FF00`)
- **Pixel OFF**: Black (`0xFF000000`)

## Performance Notes

- CPU clock: ~540 Hz (9 cycles per 60 FPS frame)
- Timer tick: 60 Hz (synchronized with window refresh)
- Display update: 60 Hz
- Minimal latency in the main execution loop

## Status

This emulator successfully runs classic CHIP-8 games and programs, including:
- Pong
- Breakout
- Space Invaders
- Memory games
- Test ROMs

## Future Improvements

- Super-CHIP (SCHIP) extensions support
- Audio output (beeping sound)
- Debugger mode (step through instructions, breakpoints)
- ROM selection UI
- Configurable keyboard mapping

## Resources

- [CHIP-8 Technical Reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [CHIP-8 Wikipedia](https://en.wikipedia.org/wiki/CHIP-8)
- [Awesome CHIP-8](https://github.com/chip-8/awesome-CHIP-8)

## License

This project is provided as-is for educational purposes.
