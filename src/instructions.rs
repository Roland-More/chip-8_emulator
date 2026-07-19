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
        let x = ((opcode >> 8) & 0x000F) as usize;
        let y = ((opcode >> 4) & 0x000F) as usize;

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
                // The stack pointer should never be 0 when this instruction gets executed, the program is broken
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
                if self.v[x] == kk {
                    self.pc += 2;
                }
            }
            // 4xkk - SNE Vx, byte
            // Skip next instruction if Vx != kk. The interpreter compares register Vx to kk, and if they are not equal,
            // increments the program counter by 2.
            0x4000..=0x4FFF => {
                let kk = opcode as u8; // second byte
                if self.v[x] != kk {
                    self.pc += 2;
                }
            }
            // 5xy0 - SE Vx, Vy
            // Skip next instruction if Vx = Vy. The interpreter compares register Vx to register Vy, and if they are equal,
            // increments the program counter by 2.
            _ if (opcode & 0xF00F) == 0x5000 => {
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }
            // 6xkk - LD Vx, byte
            // Set Vx = kk. The interpreter puts the value kk into register Vx
            0x6000..=0x6FFF => {
                let kk = opcode as u8; // second byte
                self.v[x] = kk;
            }
            // 7xkk - ADD Vx, byte
            // Set Vx = Vx + kk. Adds the value kk to the value of register Vx, then stores the result in Vx.
            0x7000..=0x7FFF => {
                let kk = opcode as u8; // second byte
                self.v[x] = self.v[x].wrapping_add(kk);
            }

            // The series of instructions starting with 8 (first 4 bits)
            // 8xy0 - 8xy7, 8xyE
            0x8000..=0x8FFF => {
                let n4 = opcode & 0x000F; // last 4 bits
                match n4 {
                    // 8xy0 - LD Vx, Vy
                    // Set Vx = Vy. Stores the value of register Vy in register Vx.
                    0x0 => {
                        self.v[x] = self.v[y];
                    }
                    // 8xy1 - OR Vx, Vy
                    // Set Vx = Vx OR Vy. Performs a bitwise OR on the values of Vx and Vy, then stores the result in Vx. A
                    // bitwise OR compares the corresponding bits from two values, and if either bit is 1, then the same bit in the
                    // result is also 1. Otherwise, it is 0.
                    0x1 => {
                        self.v[x] = self.v[x] | self.v[y];
                    }
                    // 8xy2 - AND Vx, Vy
                    // Set Vx = Vx AND Vy. Performs a bitwise AND on the values of Vx and Vy, then stores the result in Vx.
                    // A bitwise AND compares the corresponding bits from two values, and if both bits are 1, then the same bit
                    // in the result is also 1. Otherwise, it is 0.
                    0x2 => {
                        self.v[x] = self.v[x] & self.v[y];
                    }
                    // 8xy3 - XOR Vx, Vy
                    // Set Vx = Vx XOR Vy. Performs a bitwise exclusive OR on the values of Vx and Vy, then stores the result
                    // in Vx. An exclusive OR compares the corresponding bits from two values, and if the bits are not both the
                    // same, then the corresponding bit in the result is set to 1. Otherwise, it is 0.
                    0x3 => {
                        self.v[x] = self.v[x] ^ self.v[y];
                    }
                    // 8xy4 - ADD Vx, Vy
                    // Set Vx = Vx + Vy, set VF = carry. The values of Vx and Vy are added together. If the result is greater
                    // than 8 bits (i.e., > 255,) VF is set to 1, otherwise 0. Only the lowest 8 bits of the result are kept, and stored
                    // in Vx.
                    0x4 => {
                        let result = (self.v[x] as u16) + (self.v[y] as u16);
                        self.v[0xF] = (result > 0xFF) as u8;
                        self.v[x] = result as u8;
                    }
                    // 8xy5 - SUB Vx, Vy
                    // Set Vx = Vx - Vy, set VF = NOT borrow. If Vx >= Vy, then VF is set to 1, otherwise 0. Then Vy is
                    // subtracted from Vx, and the results stored in Vx.
                    0x5 => {
                        self.v[0xF] = (self.v[x] >= self.v[y]) as u8;
                        // .wrapping_sub() needed to tell rust not to panic because of underflow
                        self.v[x] = self.v[x].wrapping_sub(self.v[y]);
                    }
                    // 8xy6 - SHR Vx {, Vy}
                    // Set Vx = Vx SHR 1. If the least-significant bit of Vx is 1, then VF is set to 1, otherwise 0. Then Vx is
                    // divided by 2.
                    0x6 => {
                        self.v[0xF] = self.v[x] & 0x01;
                        self.v[x] >>= 1;
                    }
                    // 8xy7 - SUBN Vx, Vy
                    // Set Vx = Vy - Vx, set VF = NOT borrow. If Vy >= Vx, then VF is set to 1, otherwise 0. Then Vx is
                    // subtracted from Vy, and the results stored in Vx.
                    0x7 => {
                        self.v[0xF] = (self.v[y] >= self.v[x]) as u8;
                        // .wrapping_sub() needed to tell rust not to panic because of underflow
                        self.v[x] = self.v[y].wrapping_sub(self.v[x]);
                    }
                    // 8xyE - SHL Vx {, Vy}
                    // Set Vx = Vx SHL 1. If the most-significant bit of Vx is 1, then VF is set to 1, otherwise to 0. Then Vx is
                    // multiplied by 2.
                    0xE => {
                        self.v[0xF] = self.v[x] >> 7;
                        self.v[x] <<= 1;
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
                if self.v[x] != self.v[y] {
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
                self.pc = (opcode & 0x0FFF) + (self.v[0x0] as u16);
            }
            // Cxkk - RND Vx, byte
            // Set Vx = random byte AND kk. The interpreter generates a random number from 0 to 255, which is then
            // ANDed with the value kk. The results are stored in Vx. See instruction 8xy2 for more information on AND
            0xC000..=0xCFFF => {
                let kk = opcode as u8;
                self.v[x] = rand::random_range(0x0..=0xFF) & kk;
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
                self.v[0xF] = 0;
                // Iterate through the to-be-drawn bytes
                for i in 0..n {
                    // Get the current byte
                    let byte = self.memory[(self.index_reg + (i as u16)) as usize];
                    // Iterate through the bits
                    for b in 0..8 {
                        let bit = ((byte >> (7-b)) & 0x01) == 1;
                        // Drawing and checking only needed if bit is 1
                        if bit {
                            let (mut x, mut y) = ((self.v[x] + b) as usize, (self.v[y] + i) as usize);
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
                            if *pixel { self.v[0xF] = 1 }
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
                if Chip8::check_key(self.v[x], window) {
                    self.pc += 2;
                }
            }
            // ExA1 - SKNP Vx
            // Skip next instruction if key with the value of Vx is not pressed. Checks the keyboard, and if the key
            // corresponding to the value of Vx is currently in the up position, PC is increased by 2.
            _ if opcode & 0xF0FF == 0xE0A1 => {
                if !Chip8::check_key(self.v[x], window) {
                    self.pc += 2;
                }
            }

            // The series of instructions starting with F (first 4 bits)
            // Fx07, Fx0A, Fx15, Fx18, Fx1E, Fx29, Fx33, Fx55, Fx65
            0xF000..=0xFFFF => {
                // second byte
                let b2 = opcode as u8;
                match b2 {
                    // Fx07 - LD Vx, DT
                    // Set Vx = delay timer value. The value of DT is placed into Vx.
                    0x07 => {
                        self.v[x] = self.delay_t;
                    }
                    // Fx0A - LD Vx, K
                    // Wait for a key press, store the value of the key in Vx. All execution stops until a key is pressed, then the
                    // value of that key is stored in Vx.
                    0x0A => {
                        loop {
                            if let Some(v) = Chip8::check_all_keys(window) {
                                self.v[x] = v;
                            }
                        }
                    }
                    // Fx15 - LD DT, Vx
                    // Set delay timer = Vx. Delay Timer is set equal to the value of Vx
                    0x15 => {
                        self.delay_t = self.v[x];
                    }
                    // Fx18 - LD ST, Vx
                    // Set sound timer = Vx. Sound Timer is set equal to the value of Vx.
                    0x18 => {
                        self.sound_t = self.v[x];
                    }
                    // Fx1E - ADD I, Vx
                    // Set I = I + Vx. The values of I and Vx are added, and the results are stored in I.
                    0x1E => {
                        self.index_reg = self.index_reg.wrapping_add(self.v[x] as u16);
                    }
                    // Fx29 - LD F, Vx
                    // Set I = location of sprite for digit Vx. The value of I is set to the location for the hexadecimal sprite
                    // corresponding to the value of Vx. See section 2.4, Display, for more information on the Chip-8 hexadecimal
                    // font. To obtain this value, multiply VX by 5 (all font data stored in first 80 bytes of memory).
                    0x29 => {
                        self.index_reg = (self.v[x] * 5) as u16;
                    }
                    // Fx33 - LD B, Vx
                    // Store BCD representation of Vx in memory locations I, I+1, and I+2. The interpreter takes the decimal
                    // value of Vx, and places the hundreds digit in memory at location in I, the tens digit at location I+1, and
                    // the ones digit at location I+2.
                    0x33 => {
                        // store Vx because its gonna be edited
                        let mut vx_num = self.v[x];
                        for i in 2..=0 {
                            self.memory[self.index_reg as usize + i] = vx_num % 10;
                            vx_num /= 10;
                        }
                    }
                    // Fx55 - LD [I], Vx
                    // Stores V0 to VX in memory starting at address I. I is then set to I + x + 1.
                    0x55 => {
                        for i in 0..=x {
                            self.memory[self.index_reg as usize] = self.v[i];
                            self.index_reg += 1;
                        }
                    }
                    // Fx65 - LD Vx, [I]
                    // Fills V0 to VX with values from memory starting at address I. I is then set to I + x + 1.
                    0x65 => {
                        for i in 0..=x {
                            self.v[i] = self.memory[self.index_reg as usize];
                            self.index_reg += 1;
                        }
                    }

                    _ => {
                        eprintln!("Error: Invalid instruction: {:#X} at {:#X}", opcode, self.pc - 2)
                    }
                }
            }

            _ => {
                eprintln!("Error: Invalid instruction: {:#X} at {:#X}", opcode, self.pc - 2)
            }
        }
    }
}
