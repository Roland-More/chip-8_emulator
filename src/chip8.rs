// This module containts the chip's internal structure and initialization functions
use std::fs;
use std::io;

use minifb::{Window, WindowOptions, Key};
use rodio::MixerDeviceSink;
use rodio::{DeviceSinkBuilder, Player};
use rodio::source::{SineWave, Source};

// the default fonts in the addressable memory
use crate::FONTSET;
// window size
use crate::WIDTH;
use crate::HEIGHT;

// The main class
// Struct for the chip's internals + window and sound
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

    pub memory: [u8; 4096],

    // window
    pub window: Window,
    // Holds window's pixel data. Format is 0x00RRGGBB.
    pub buffer: Vec<u32>,

    // sink needs to be kept alive for audio
    _sink: MixerDeviceSink,
    // sound controller
    pub player: Player
}

impl Chip8 {
    // Everything starts at zero, except:
    // Default sprites (0x000 - 0x050 in memory)
    // window and sound are initialized here
    pub fn new() -> Chip8 {
        // ---- Window ----
        let buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];
        // Prep window options
        let window_options = WindowOptions {
            resize: false,
            scale: minifb::Scale::X8,
            ..WindowOptions::default()
        };
        // Create the window
        let mut window = Window::new(
            "Chip-8 emulator",
            WIDTH,
            HEIGHT,
            window_options,
        ).unwrap_or_else(|e| {
            panic!("{}", e);
        });
        // Limit the window FPS
        window.set_target_fps(60);

        // ---- Audio ----
        // audio stream init
        let sink = DeviceSinkBuilder::open_default_sink().expect("Failed to open audio device");
        // audio sink controller
        let player = Player::connect_new(&sink.mixer());
        // Generate a continuous beep
        // make it repeat infinitely so its manually controllable
        let beep = SineWave::new(440.0).amplify(0.20).repeat_infinite();
        player.append(beep);
        player.pause();

        // ---- Chip state init ----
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
            window: window,
            buffer: buffer,
            _sink: sink,
            player: player
        };
        // Copy the fontset array into the memory slice
        const START_ADDR: usize = 0x000;
        const END_ADDR: usize = START_ADDR + FONTSET.len();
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
    pub fn tick_timers(&mut self) {
        if self.delay_t > 0 {
            self.delay_t -= 1;
        }
        if self.sound_t > 0 {
            if self.player.is_paused() {
                self.player.play();
            }
            self.sound_t -= 1;
        } else if !self.player.is_paused() {
            self.player.pause();
        }
    }
    // Translates from 0-F to minifb's types and checks if a key is pressed
    pub fn check_key(&self, key: u8) -> bool {
        match key {
            0x00 => { return self.window.is_key_down(Key::NumPad0) }
            0x01 => { return self.window.is_key_down(Key::NumPad1) }
            0x02 => { return self.window.is_key_down(Key::NumPad2) }
            0x03 => { return self.window.is_key_down(Key::NumPad3) }
            0x04 => { return self.window.is_key_down(Key::NumPad4) }
            0x05 => { return self.window.is_key_down(Key::NumPad5) }
            0x06 => { return self.window.is_key_down(Key::NumPad6) }
            0x07 => { return self.window.is_key_down(Key::NumPad7) }
            0x08 => { return self.window.is_key_down(Key::NumPad8) }
            0x09 => { return self.window.is_key_down(Key::NumPad9) }
            0x0A => { return self.window.is_key_down(Key::      A) }
            0x0B => { return self.window.is_key_down(Key::      B) }
            0x0C => { return self.window.is_key_down(Key::      C) }
            0x0D => { return self.window.is_key_down(Key::      D) }
            0x0E => { return self.window.is_key_down(Key::      E) }
            0x0F => { return self.window.is_key_down(Key::      F) }

            _ => false
        }
    }
    // Translates from 0-F to minifb's types, checks if any key has been pressed,
    // if yes then returns the value from 0x00 to 0x0F
    pub fn check_all_keys(&self) -> Option<u8> {
        if self.window.is_key_down(Key::NumPad0) { return Some(0x00) }
        if self.window.is_key_down(Key::NumPad1) { return Some(0x01) }
        if self.window.is_key_down(Key::NumPad2) { return Some(0x02) }
        if self.window.is_key_down(Key::NumPad3) { return Some(0x03) }
        if self.window.is_key_down(Key::NumPad4) { return Some(0x04) }
        if self.window.is_key_down(Key::NumPad5) { return Some(0x05) }
        if self.window.is_key_down(Key::NumPad6) { return Some(0x06) }
        if self.window.is_key_down(Key::NumPad7) { return Some(0x07) }
        if self.window.is_key_down(Key::NumPad8) { return Some(0x08) }
        if self.window.is_key_down(Key::NumPad9) { return Some(0x09) }
        if self.window.is_key_down(Key::      A) { return Some(0x0A) }
        if self.window.is_key_down(Key::      B) { return Some(0x0B) }
        if self.window.is_key_down(Key::      C) { return Some(0x0C) }
        if self.window.is_key_down(Key::      D) { return Some(0x0D) }
        if self.window.is_key_down(Key::      E) { return Some(0x0E) }
        if self.window.is_key_down(Key::      F) { return Some(0x0F) }

        None
    }
}
