// This module containts the chip's internal structure and initialization functions
use std::fs;
use std::io;

use minifb::{Window, Key};
use rodio::Player;

use crate::FONTSET;

// Struct for the chip's internals
pub struct Chip8 {
    pub v: [u8; 16],
    pub index_reg: u16,
    pub stack: [u16; 32],
    pub stack_ptr: u8,

    pub delay_t: u8,
    pub sound_t: u8,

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
            v: [0; 16],
            index_reg: 0,
            stack: [0; 32],
            stack_ptr: 0,
            delay_t: 0,
            sound_t: 0,
            framebuffer: [false; 2048],
            pc: 0,
            memory: [0; 4096],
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
    // ticks the timers (does not manage timing)
    pub fn tick_timers(&mut self, player: &Player) {
        if self.delay_t > 0 {
            self.delay_t -= 1;
        }
        if self.sound_t > 0 {
            if player.is_paused() {
                player.play();
            }
            self.sound_t -= 1;
        } else if !player.is_paused() {
            player.pause();
        }
    }
    // Translates from 0-F to minifb's types and checks if a key is pressed
    pub fn check_key(key: u8, window: &Window) -> bool {
        match key {
            0x00 => { return window.is_key_down(Key::NumPad0) }
            0x01 => { return window.is_key_down(Key::NumPad1) }
            0x02 => { return window.is_key_down(Key::NumPad2) }
            0x03 => { return window.is_key_down(Key::NumPad3) }
            0x04 => { return window.is_key_down(Key::NumPad4) }
            0x05 => { return window.is_key_down(Key::NumPad5) }
            0x06 => { return window.is_key_down(Key::NumPad6) }
            0x07 => { return window.is_key_down(Key::NumPad7) }
            0x08 => { return window.is_key_down(Key::NumPad8) }
            0x09 => { return window.is_key_down(Key::NumPad9) }
            0x0A => { return window.is_key_down(Key::      A) }
            0x0B => { return window.is_key_down(Key::      B) }
            0x0C => { return window.is_key_down(Key::      C) }
            0x0D => { return window.is_key_down(Key::      D) }
            0x0E => { return window.is_key_down(Key::      E) }
            0x0F => { return window.is_key_down(Key::      F) }

            _ => false
        }
    }
    // Translates from 0-F to minifb's types, checks if any key has been pressed,
    // if yes then returns the value from 0x00 to 0x0F
    pub fn check_all_keys(window: &Window) -> Option<u8> {
        if window.is_key_down(Key::NumPad0) { return Some(0x00) }
        if window.is_key_down(Key::NumPad1) { return Some(0x01) }
        if window.is_key_down(Key::NumPad2) { return Some(0x02) }
        if window.is_key_down(Key::NumPad3) { return Some(0x03) }
        if window.is_key_down(Key::NumPad4) { return Some(0x04) }
        if window.is_key_down(Key::NumPad5) { return Some(0x05) }
        if window.is_key_down(Key::NumPad6) { return Some(0x06) }
        if window.is_key_down(Key::NumPad7) { return Some(0x07) }
        if window.is_key_down(Key::NumPad8) { return Some(0x08) }
        if window.is_key_down(Key::NumPad9) { return Some(0x09) }
        if window.is_key_down(Key::      A) { return Some(0x0A) }
        if window.is_key_down(Key::      B) { return Some(0x0B) }
        if window.is_key_down(Key::      C) { return Some(0x0C) }
        if window.is_key_down(Key::      D) { return Some(0x0D) }
        if window.is_key_down(Key::      E) { return Some(0x0E) }
        if window.is_key_down(Key::      F) { return Some(0x0F) }

        None
    }
}
