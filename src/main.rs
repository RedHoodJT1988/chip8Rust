// src/main.rs
mod cpu;

use cpu::Cpu;
use minifb::{Key, Scale, Window, WindowOptions};
use std::env;
use std::fs::File;
use std::io::Read;
use std::time::Duration;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;

// Colors in ARGB format (0xAARRGGBB)
const COLOR_ON: u32 = 0xFF_00_FF_00; // Retro Green
const COLOR_OFF: u32 = 0xFF_00_00_00; // Black

fn main() {
    // 1. Handle Command Line Arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run -- <path_to_rom.ch8>");
        return;
    }
    let rom_path = &args[1];

    // 2. Initialize the CPU
    let mut cpu = Cpu::new();

    // 3. Load the ROM
    if let Ok(mut f) = File::open(rom_path) {
        let mut buffer = Vec::new();
        f.read_to_end(&mut buffer).unwrap();
        cpu.load_rom(&buffer);
    } else {
        println!("Failed to load ROM: {}", rom_path);
        return;
    }

    // 4. Initialize the Minifb Window
    // We use Scale::X16 so our tiny 64x32 buffer is actually visible on modern monitors
    let mut window = Window::new(
        "Rust CHIP-8 Emulator",
        WIDTH,
        HEIGHT,
        WindowOptions {
            scale: Scale::X16,
            ..WindowOptions::default()
        },
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    // Limit the window update rate to ~60 FPS (16600 microseconds)
    window.limit_update_rate(Some(Duration::from_micros(16600)));

    // Create a local buffer to translate the CPU's boolean array into u32 colors
    let mut screen_buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

    // 5. Main Execution Loop
    while window.is_open() && !window.is_key_down(Key::Escape) {
        
        // --- Phase 1: Input Handling ---
        let keys = window.get_keys();
        // Reset all keys to false first
        cpu.keys.fill(false);
        // Map the currently pressed keys to the CHIP-8 keypad
        for key in keys {
            match key {
                Key::Key1 => cpu.keys[0x1] = true,
                Key::Key2 => cpu.keys[0x2] = true,
                Key::Key3 => cpu.keys[0x3] = true,
                Key::Key4 => cpu.keys[0xC] = true,
                Key::Q => cpu.keys[0x4] = true,
                Key::W => cpu.keys[0x5] = true,
                Key::E => cpu.keys[0x6] = true,
                Key::R => cpu.keys[0xD] = true,
                Key::A => cpu.keys[0x7] = true,
                Key::S => cpu.keys[0x8] = true,
                Key::D => cpu.keys[0x9] = true,
                Key::F => cpu.keys[0xE] = true,
                Key::Z => cpu.keys[0xA] = true,
                Key::X => cpu.keys[0x0] = true,
                Key::C => cpu.keys[0xB] = true,
                Key::V => cpu.keys[0xF] = true,
                _ => (),
            }
        }

        // --- Phase 2: CPU Execution ---
        // Run ~9 cycles per frame to achieve a ~540Hz clock speed (9 cycles * 60 FPS)
        for _ in 0..9 {
            cpu.tick();
        }

        // --- Phase 3: Hardware Timers ---
        // These must decrement at exactly 60Hz, which is synchronized with our window update rate
        if cpu.delay_timer > 0 {
            cpu.delay_timer -= 1;
        }
        if cpu.sound_timer > 0 {
            cpu.sound_timer -= 1;
            // A real beep would be triggered here
        }

        // --- Phase 4: Render to Screen Buffer ---
        for (i, &pixel) in cpu.display.iter().enumerate() {
            screen_buffer[i] = if pixel { COLOR_ON } else { COLOR_OFF };
        }

        // Push the buffer to the window
        window
            .update_with_buffer(&screen_buffer, WIDTH, HEIGHT)
            .unwrap();
    }
}