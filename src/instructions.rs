// This module contains the logic for all the instructions of the Chip-8 specification
use rand;

use minifb::Window;

use crate::Chip8;

impl Chip8 {
    // Process the next instruction
    pub fn exec_next(&mut self, window: &Window) {
        // fetch + decode instruction opcode
        let opcode = ((self.memory[self.pc as usize] as u16) << 8) |
                        (self.memory[(self.pc + 1) as usize] as u16);
        // move pc to the next instruction
        self.pc += 2;

        // --- instruction execution ----
        // define frequently used variables
        let vx = ((opcode >> 8) & 0x000F) as usize;
        let vy = ((opcode >> 4) & 0x000F) as usize;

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
                let kk = opcode as u8; // second byte
                if self.registers[vx] == kk {
                    self.pc += 2;
                }
            }
            // 4xkk - SNE Vx, byte
            // Skip next instruction if Vx != kk. The interpreter compares register Vx to kk, and if they are not equal,
            // increments the program counter by 2.
            0x4000..=0x4FFF => {
                let kk = opcode as u8; // second byte
                if self.registers[vx] != kk {
                    self.pc += 2;
                }
            }
            // 5xy0 - SE Vx, Vy
            // Skip next instruction if Vx = Vy. The interpreter compares register Vx to register Vy, and if they are equal,
            // increments the program counter by 2.
            _ if (opcode & 0xF00F) == 0x5000 => {
                if self.registers[vx] == self.registers[vy] {
                    self.pc += 2;
                }
            }
            // 6xkk - LD Vx, byte
            // Set Vx = kk. The interpreter puts the value kk into register Vx
            0x6000..=0x6FFF => {
                let kk = opcode as u8; // second byte
                self.registers[vx] = kk;
            }
            // 7xkk - ADD Vx, byte
            // Set Vx = Vx + kk. Adds the value kk to the value of register Vx, then stores the result in Vx.
            0x7000..=0x7FFF => {
                let kk = opcode as u8; // second byte
                self.registers[vx] += kk;
            }

            // The series of instructions starting with 8 (first 4 bits)
            // 8xy0 - 8xy7, 8xyE
            0x8000..=0x8FFF => {
                let n4 = opcode & 0x000F; // last 4 bits
                match n4 {
                    // 8xy0 - LD Vx, Vy
                    // Set Vx = Vy. Stores the value of register Vy in register Vx.
                    0x0 => {
                        self.registers[vx] = self.registers[vy];
                    }
                    // 8xy1 - OR Vx, Vy
                    // Set Vx = Vx OR Vy. Performs a bitwise OR on the values of Vx and Vy, then stores the result in Vx. A
                    // bitwise OR compares the corresponding bits from two values, and if either bit is 1, then the same bit in the
                    // result is also 1. Otherwise, it is 0.
                    0x1 => {
                        self.registers[vx] = self.registers[vx] | self.registers[vy];
                    }
                    // 8xy2 - AND Vx, Vy
                    // Set Vx = Vx AND Vy. Performs a bitwise AND on the values of Vx and Vy, then stores the result in Vx.
                    // A bitwise AND compares the corresponding bits from two values, and if both bits are 1, then the same bit
                    // in the result is also 1. Otherwise, it is 0.
                    0x2 => {
                        self.registers[vx] = self.registers[vx] & self.registers[vy];
                    }
                    // 8xy3 - XOR Vx, Vy
                    // Set Vx = Vx XOR Vy. Performs a bitwise exclusive OR on the values of Vx and Vy, then stores the result
                    // in Vx. An exclusive OR compares the corresponding bits from two values, and if the bits are not both the
                    // same, then the corresponding bit in the result is set to 1. Otherwise, it is 0.
                    0x3 => {
                        self.registers[vx] = self.registers[vx] ^ self.registers[vy];
                    }
                    // 8xy4 - ADD Vx, Vy
                    // Set Vx = Vx + Vy, set VF = carry. The values of Vx and Vy are added together. If the result is greater
                    // than 8 bits (i.e., > 255,) VF is set to 1, otherwise 0. Only the lowest 8 bits of the result are kept, and stored
                    // in Vx.
                    0x4 => {
                        let result = (self.registers[vx] as u16) + (self.registers[vy] as u16);
                        self.registers[0xF] = (result > 0xFF) as u8;
                        self.registers[vx] = result as u8;
                    }
                    // 8xy5 - SUB Vx, Vy
                    // Set Vx = Vx - Vy, set VF = NOT borrow. If Vx >= Vy, then VF is set to 1, otherwise 0. Then Vy is
                    // subtracted from Vx, and the results stored in Vx.
                    0x5 => {
                        self.registers[0xF] = (self.registers[vx] >= self.registers[vy]) as u8;
                        // .wrapping_sub() needed to tell rust not to panic because of underflow
                        self.registers[vx] = self.registers[vx].wrapping_sub(self.registers[vy]);
                    }
                    // 8xy6 - SHR Vx {, Vy}
                    // Set Vx = Vx SHR 1. If the least-significant bit of Vx is 1, then VF is set to 1, otherwise 0. Then Vx is
                    // divided by 2.
                    0x6 => {
                        self.registers[0xF] = self.registers[vx] & 0x01;
                        self.registers[vx] >>= 1;
                    }
                    // 8xy7 - SUBN Vx, Vy
                    // Set Vx = Vy - Vx, set VF = NOT borrow. If Vy >= Vx, then VF is set to 1, otherwise 0. Then Vx is
                    // subtracted from Vy, and the results stored in Vx.
                    0x7 => {
                        self.registers[0xF] = (self.registers[vy] >= self.registers[vx]) as u8;
                        // .wrapping_sub() needed to tell rust not to panic because of underflow
                        self.registers[vx] = self.registers[vy].wrapping_sub(self.registers[vx]);
                    }
                    // 8xyE - SHL Vx {, Vy}
                    // Set Vx = Vx SHL 1. If the most-significant bit of Vx is 1, then VF is set to 1, otherwise to 0. Then Vx is
                    // multiplied by 2.
                    0xE => {
                        self.registers[0xF] = self.registers[vx] >> 7;
                        self.registers[vx] <<= 1;
                    }

                    _ => {
                        eprintln!("Error: Invalid instruction: {:#X} at {:#X}", opcode, self.pc - 2)
                    }
                }
            }
            // 9xy0 - SNE Vx, Vy
            // Skip next instruction if Vx != Vy. The values of Vx and Vy are compared, and if they are not equal, the
            // program counter is increased by 2.
            _ if (opcode & 0xF00F) == 0x9000 => {
                if self.registers[vx] != self.registers[vy] {
                    self.pc += 2;
                }
            }
            // Annn - LD I, addr
            // Set I = nnn. The value of register I is set to nnn.
            0xA000..=0xAFFF => {
                self.index_reg = opcode & 0x0FFF;
            }
            // Bnnn - JP V0, addr
            // Jump to location nnn + V0. The program counter is set to nnn plus the value of V0.
            0xB000..=0xBFFF => {
                self.pc = (opcode & 0x0FFF) + (self.registers[0x0] as u16);
            }
            // Cxkk - RND Vx, byte
            // Set Vx = random byte AND kk. The interpreter generates a random number from 0 to 255, which is then
            // ANDed with the value kk. The results are stored in Vx. See instruction 8xy2 for more information on AND
            0xC000..=0xCFFF => {
                let kk = opcode as u8;
                self.registers[vx] = rand::random_range(0x0..=0xFF) & kk;
            }
            // Dxyn - DRW Vx, Vy, nibble
            // Display n-byte sprite starting at memory location I at (Vx, Vy), set VF = collision. The interpreter reads n
            // bytes from memory, starting at the address stored in I. These bytes are then displayed as sprites on screen
            // at coordinates (Vx, Vy). Sprites are XOR’d onto the existing screen. If this causes any pixels to be erased,
            // VF is set to 1, otherwise it is set to 0. If the sprite is positioned so part of it is outside the coordinates of
            // the display, it wraps around to the opposite side of the screen.
            0xD000..=0xDFFF => {
                let n = (opcode as u8) & 0x0F;
                // Default if no pixels are erased
                self.registers[0xF] = 0;
                // Iterate through the to-be-drawn bytes
                for i in 0..n {
                    // Get the current byte
                    let byte = self.memory[(self.index_reg + (i as u16)) as usize];
                    // Iterate through the bits
                    for b in 0..8 {
                        let bit = ((byte >> (7-b)) & 0x01) == 1;
                        // Drawing and checking only needed if bit is 1
                        if bit {
                            let (mut x, mut y) = ((self.registers[vx] + b) as usize, (self.registers[vy] + i) as usize);
                            // Wrap around if out of bounds
                            if x >= 64 {
                                x -= 64;
                            }
                            if y >= 32 {
                                y -= 32;
                            }
                            // Get the on-screen pixel
                            let pixel = &mut self.framebuffer[x + y * 64];
                            // If it is already white, write 1 to VF
                            if *pixel { self.registers[0xF] = 1 }
                            // XOR the bits
                            *pixel ^= bit;
                        }
                    }
                }
            }
            // Ex9E - SKP Vx
            // Skip next instruction if key with the value of Vx is pressed. Checks the keyboard, and if the key corresponding
            // to the value of Vx is currently in the down position, PC is increased by 2.
            _ if opcode & 0xF0FF == 0xE09E => {
                if Chip8::check_key(self.registers[vx], window) {
                    self.pc += 2;
                }
            }
            // ExA1 - SKNP Vx
            // Skip next instruction if key with the value of Vx is not pressed. Checks the keyboard, and if the key
            // corresponding to the value of Vx is currently in the up position, PC is increased by 2.
            _ if opcode & 0xF0FF == 0xE0A1 => {
                if !Chip8::check_key(self.registers[vx], window) {
                    self.pc += 2;
                }
            }

            _ => {
                eprintln!("Error: Invalid instruction: {:#X} at {:#X}", opcode, self.pc - 2)
            }
        }
    }
}
