use std::result;

// This module contains the logic for all the instructions of the Chip-8 specification
use crate::Chip8;

impl Chip8 {
    // Process the next instruction
    pub fn exec_next(&mut self) {
        // fetch + decode instruction opcode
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
            // 4xkk - SNE Vx, byte
            // Skip next instruction if Vx != kk. The interpreter compares register Vx to kk, and if they are not equal,
            // increments the program counter by 2.
            0x4000..=0x4FFF => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let kk = opcode as u8; // second byte
                if self.registers[vx] != kk {
                    self.pc += 2;
                }
            }
            // 5xy0 - SE Vx, Vy
            // Skip next instruction if Vx = Vy. The interpreter compares register Vx to register Vy, and if they are equal,
            // increments the program counter by 2.
            _ if (opcode & 0xF00F) == 0x5000 => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let vy = ((opcode >> 4) & 0x000F) as usize;
                if self.registers[vx] == self.registers[vy] {
                    self.pc += 2;
                }
            }
            // 6xkk - LD Vx, byte
            // Set Vx = kk. The interpreter puts the value kk into register Vx
            0x6000..=0x6FFF => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let kk = opcode as u8; // second byte
                self.registers[vx] = kk;
            }
            // 7xkk - ADD Vx, byte
            // Set Vx = Vx + kk. Adds the value kk to the value of register Vx, then stores the result in Vx.
            0x7000..=0x7FFF => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let kk = opcode as u8; // second byte
                self.registers[vx] += kk;
            }

            // The series of instructions starting with 8 (first 4 bits)
            // 8xy0 - 8xy7, 8xyE
            0x8000..=0x8FFF => {
                let vx = ((opcode >> 8) & 0x000F) as usize;
                let vy = ((opcode >> 4) & 0x000F) as usize;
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
                    // than 8 bits (i.e., ¿ 255,) VF is set to 1, otherwise 0. Only the lowest 8 bits of the result are kept, and stored
                    // in Vx.
                    0x4 => {
                        let result = (self.registers[vx] as u16) + (self.registers[vy] as u16);
                        if result > 0xFF {
                            self.registers[0xF] = 1;
                        } else {
                            self.registers[0xF] = 0;
                        }
                        self.registers[vx] = result as u8;
                    }

                    _ => ()
                }
            }

            _ => ()
        }
    }
}
