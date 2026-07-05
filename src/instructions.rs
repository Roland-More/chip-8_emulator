// This file contains the logic for
// all the instructions of the Chip-8
// specification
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

            _ => ()
        }
    }
}
