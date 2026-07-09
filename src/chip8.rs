// This module containts the chip's internal structure and initialization functions
use std::fs;
use std::io;

use crate::FONTSET;

// Struct for the chip's internals
pub struct Chip8 {
    pub registers: [u8; 16],
    pub index_reg: u16,

    pub stack: [u16; 32],
    pub stack_ptr: u8,

    delay_t: u8,
    sound_t: u8,

    pub framebuffer: [bool; 2048], // 64 * 32 = 2048

    // program counter, points to the next instruction in memory
    pub pc: u16,

    pub memory: [u8; 4096]
}

impl Chip8 {
    // Everything starts at zero, except:
    // Default sprites (0x000 - 0x050 in memory)
    pub fn new() -> Chip8 {
        let mut chip8 = Chip8 {
            registers: [0; 16],
            index_reg: 0,
            stack: [0; 32],
            stack_ptr: 0,
            delay_t: 0,
            sound_t: 0,
            framebuffer: [false; 2048],
            pc: 0,
            memory: [0; 4096]
        };
        const START_ADDR: usize = 0x000;
        const END_ADDR: usize = START_ADDR + FONTSET.len();

        // 3. Copy the fontset array into the memory slice
        chip8.memory[START_ADDR..END_ADDR].copy_from_slice(&FONTSET);

        chip8
    }
    // Loads the rom as raw data into the addressale memory by filename
    pub fn load_rom(&mut self, rom: &str) -> io::Result<()> {
        let bytes = fs::read(rom)?;

        if bytes.len() <= 4096 - 0x200 {
            for (i, byte) in bytes.iter().enumerate() {
                self.memory[0x200 + i] = *byte; // Load starting at 0x200
            }
            self.pc = 0x200;
        }

        Ok(())
    }
}
