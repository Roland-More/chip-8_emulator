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

    // program counter, points to the next instruction in memory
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

        if bytes.len() <= 4096 - 0x200 {
            for (i, byte) in bytes.iter().enumerate() {
                self.memory[0x200 + i] = *byte; // Load starting at 0x200
            }
            self.pc = 0x200;
        }

        Ok(())
    }

    // Process the next instruction
    fn execute(&mut self) {
        // Store the instruction opcode
        let opcode = ((self.memory[self.pc as usize] as u16) << 8) |
                        (self.memory[(self.pc + 1) as usize] as u16);

        // move pc to the next instruction
        self.pc += 2;

        // execute instruction
        match opcode {
            // 00E0 - CLS
            // Clear the display.
            0x00E0 => {
                self.framebuffer = [false; 2048];
            }
            // 00EE - RET
            // Return from a subroutine.The interpreter sets the program counter to the address at the top of the stack,
            // then subtracts 1 from the stack pointer.
            0x00EE => {
                // The stack pointer should never be 0 when this instruction get executed, the program is broken
                if self.stack_ptr == 0 {
                    eprintln!("Error: Stack Underflow! RET called while stack pointer is 0.");
                    // Handle the graceful crash/halt here
                    return;
                }

                self.pc = self.stack[self.stack_ptr as usize];
                self.stack_ptr -= 1;
            }
            // 1nnn - JP addr
            // Jump to location nnn. The interpreter sets the program counter to nnn.
            0x1000..=0x1FFF => {
                self.pc = opcode & 0x0FFF;
            }
            // 2nnn - CALL addr
            // Call subroutine at nnn. The interpreter increments the stack pointer, then puts the current PC on the top
            // of the stack. The PC is then set to nnn.
            0x2000..=0x2FFF => {
                self.stack_ptr += 1;
                self.stack[self.stack_ptr as usize] = self.pc;
                self.pc = opcode & 0x0FFF;
            }
            // 3xkk - SE Vx, byte
            // Skip next instruction if Vx = kk. The interpreter compares register Vx to kk, and if they are equal,
            // increments the program counter by 2.
            0x3000..=0x3FFF => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let kk = opcode as u8; // second byte
                if self.registers[vx] == kk {
                    self.pc += 2;
                }
            }

            _ => ()
        }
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
        // Process the next instruction
        chip.execute();

        // Translate the internal buffer to the window buffer
        // fuses buffer and chip.framebuffer and iterates over them returning tuples
        for (pixel, &is_white) in buffer.iter_mut().zip(chip.framebuffer.iter()) {
            *pixel = if is_white { 0xFFFFFF } else { 0x000000 };
        }

        // render
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }

    Ok(())
}
