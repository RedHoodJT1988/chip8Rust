#![allow(dead_code)]

use rand::Rng;

const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];

pub struct Cpu {
    memory: [u8; 4096],
    v: [u8; 16],
    i: u16,
    pc: u16,
    stack: [u16; 16],
    sp: usize,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub keys: [bool; 16],
    pub display: [bool; 64 * 32],
}

impl Cpu {
    pub fn new() -> Self {
        let mut cpu = Cpu {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            keys: [false; 16],
            display: [false; 64 * 32],
        };
        // Load fonts into memory starting at 0x050
        cpu.memory[0x50..0x50 + FONTSET.len()].copy_from_slice(&FONTSET);
        cpu
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        let start = 0x200;
        self.memory[start..start + data.len()].copy_from_slice(data);
    }

    pub fn tick(&mut self) {
        // Fetch
        let high = self.memory[self.pc as usize] as u16;
        let low = self.memory[(self.pc + 1) as usize] as u16;
        let op = (high << 8) | low;
        self.pc += 2;

        // Decode
        let n1 = (op & 0xF000) >> 12;
        let x  = ((op & 0x0F00) >> 8) as usize;
        let y  = ((op & 0x00F0) >> 4) as usize;
        let n  = (op & 0x000F) as u8;
        let nn = (op & 0x00FF) as u8;
        let nnn = op & 0x0FFF;

        // Execute
        match (n1, x, y, n) {
            (0, 0, 0xE, 0) => self.display.fill(false), // CLS
            (0, 0, 0xE, 0xE) => { // RET
                self.sp -= 1;
                self.pc = self.stack[self.sp];
            },
            (1, _, _, _) => self.pc = nnn, // JP addr
            (2, _, _, _) => { // CALL addr
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            },
            (3, _, _, _) => if self.v[x] == nn { self.pc += 2; }, // SE Vx, byte
            (4, _, _, _) => if self.v[x] != nn { self.pc += 2; }, // SNE Vx, byte
            (5, _, _, 0) => if self.v[x] == self.v[y] { self.pc += 2; }, // SE Vx, Vy
            (6, _, _, _) => self.v[x] = nn, // LD Vx, byte
            (7, _, _, _) => self.v[x] = self.v[x].wrapping_add(nn), // ADD Vx, byte
            (8, _, _, 0) => self.v[x] = self.v[y], // LD Vx, Vy
            (8, _, _, 1) => self.v[x] |= self.v[y], // OR Vx, Vy
            (8, _, _, 2) => self.v[x] &= self.v[y], // AND Vx, Vy
            (8, _, _, 3) => self.v[x] ^= self.v[y], // XOR Vx, Vy
            (8, _, _, 4) => { // ADD Vx, Vy
                let (res, over) = self.v[x].overflowing_add(self.v[y]);
                self.v[x] = res;
                self.v[0xF] = over as u8;
            },
            (8, _, _, 5) => { // SUB Vx, Vy
                let (res, under) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = res;
                self.v[0xF] = !under as u8;
            },
            (8, _, _, 6) => { // SHR Vx
                self.v[0xF] = self.v[x] & 1;
                self.v[x] >>= 1;
            },
            (8, _, _, 7) => { // SUBN Vx, Vy
                let (res, under) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = res;
                self.v[0xF] = !under as u8;
            },
            (8, _, _, 0xE) => { // SHL Vx
                self.v[0xF] = (self.v[x] >> 7) & 1;
                self.v[x] <<= 1;
            },
            (9, _, _, 0) => if self.v[x] != self.v[y] { self.pc += 2; }, // SNE Vx, Vy
            (0xA, _, _, _) => self.i = nnn, // LD I, addr
            (0xB, _, _, _) => self.pc = nnn + self.v[0] as u16, // JP V0, addr
            (0xC, _, _, _) => self.v[x] = rand::thread_rng().gen_range(0..=255) as u8 & nn, // RND Vx, byte
            (0xD, _, _, _) => { // DRW Vx, Vy, nibble
                let px = (self.v[x] as usize) % 64;
                let py = (self.v[y] as usize) % 32;
                self.v[0xF] = 0;

                for row in 0..n as usize {
                    if py + row >= 32 { break; }
                    let sprite_byte = self.memory[self.i as usize + row];
                    
                    for col in 0..8 {
                        if px + col >= 64 { break; }
                        let sprite_pixel = (sprite_byte >> (7 - col)) & 1;
                        let screen_idx = (py + row) * 64 + (px + col);

                        if sprite_pixel == 1 {
                            if self.display[screen_idx] { self.v[0xF] = 1; }
                            self.display[screen_idx] ^= true;
                        }
                    }
                }
            },
            (0xE, _, 0x9, 0xE) => if self.keys[self.v[x] as usize] { self.pc += 2; }, // SKP Vx
            (0xE, _, 0xA, 0x1) => if !self.keys[self.v[x] as usize] { self.pc += 2; }, // SKNP Vx
            (0xF, _, 0x0, 0x7) => self.v[x] = self.delay_timer, // LD Vx, DT
            (0xF, _, 0x0, 0xA) => { // LD Vx, K (Wait for key)
                if let Some(key) = self.keys.iter().position(|&k| k) {
                    self.v[x] = key as u8;
                } else {
                    self.pc -= 2; // Loop instruction to block execution
                }
            },
            (0xF, _, 0x1, 0x5) => self.delay_timer = self.v[x], // LD DT, Vx
            (0xF, _, 0x1, 0x8) => self.sound_timer = self.v[x], // LD ST, Vx
            (0xF, _, 0x1, 0xE) => self.i += self.v[x] as u16, // ADD I, Vx
            (0xF, _, 0x2, 0x9) => self.i = 0x50 + (self.v[x] as u16 * 5), // LD F, Vx
            (0xF, _, 0x3, 0x3) => { // LD B, Vx
                self.memory[self.i as usize] = self.v[x] / 100;
                self.memory[self.i as usize + 1] = (self.v[x] / 10) % 10;
                self.memory[self.i as usize + 2] = self.v[x] % 10;
            },
            (0xF, _, 0x5, 0x5) => { // LD [I], Vx
                for idx in 0..=x { self.memory[self.i as usize + idx] = self.v[idx]; }
            },
            (0xF, _, 0x6, 0x5) => { // LD Vx, [I]
                for idx in 0..=x { self.v[idx] = self.memory[self.i as usize + idx]; }
            },
            _ => println!("Unknown opcode: {:#06X}", op),
        }
    }
}