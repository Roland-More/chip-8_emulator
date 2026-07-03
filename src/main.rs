use std::fs;
use std::io;
use minifb::{Key, Window, WindowOptions};

// window size
const WIDTH: usize = 64;
const HEIGHT: usize = 32;

// Struct for the chip's internals
struct Chip8 {
    registers: [u8; 16],
    index_reg: u16,

    stack: [u16; 32],
    stack_ptr: u8,

    delay_t: u8,
    sound_t: u8,

    framebuffer: [bool; 2048], // 64 * 32 = 2048

    pc: u16,

    memory: [u8; 4096]
}

impl Chip8 {
    // Everything zeroed
    fn new() -> Chip8 {
        Chip8 {
            registers: [0; 16],
            index_reg: 0,
            stack: [0; 32],
            stack_ptr: 0,
            delay_t: 0,
            sound_t: 0,
            framebuffer: [false; 2048],
            pc: 0,
            memory: [0; 4096]
        }
    }
    // Loads the rom as raw data into the addressale memory by filename
    fn load_rom(&mut self, rom: &str) -> io::Result<()> {
        let bytes = fs::read(rom)?;

        if bytes.len() <= 3896 {
            for (i, byte) in bytes.iter().enumerate() {
                self.memory[0x200 + i] = *byte; // Load starting at 0x200
            }
        }

        Ok(())
    }
}

fn main() -> Result<(), u32> {
    // ---- Window ----
    // Holds window's pixel data
    // Format is 0x00RRGGBB.
    let mut buffer: Vec<u32> = vec![0; WIDTH * HEIGHT];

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

    // ---- Chip ----
    // Load the chip into initial state
    let mut chip = Chip8::new();
    // Load the ROM
    if let Err(_) = chip.load_rom("breakout.ch8") {
        return Err(1);
    }

    // Mainloop
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // fuses buffer and chip.framebuffer and iterates over them returning tuples
        for (pixel, &is_white) in buffer.iter_mut().zip(chip.framebuffer.iter()) {
            *pixel = if is_white { 0xFFFFFF } else { 0x000000 };
        }

        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }

    Ok(())
}
