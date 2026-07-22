use minifb::Key;

mod chip8;
use chip8::Chip8;

mod fontset;
use fontset::FONTSET;

mod instructions;

// window size
const WIDTH: usize = 64;
const HEIGHT: usize = 32;


fn main() -> Result<(), u32> {
    // ---- Main class initialization ----
    let mut chip = Chip8::new();
    // Load the ROM
    if let Err(_) = chip.load_rom("breakout.ch8") {
        return Err(1);
    }

    // Mainloop
    const INSTRUCTIONS_PER_FRAME: usize = 10; // aiming for 600 instructions per second
    while chip.window.is_open() && !chip.window.is_key_down(Key::Escape) {
        // Process instructions
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            chip.exec_next();
        }

        // tick timers at 60Hz
        chip.tick_timers();

        // Translate the emulated buffer to the window buffer
        // The loop fuses buffer and chip.framebuffer and iterates over them returning tuples
        for (pixel, &is_white) in chip.buffer.iter_mut().zip(chip.framebuffer.iter()) {
            *pixel = if is_white { 0xFFFFFF } else { 0x000000 };
        }
        // render at 60Hz
        chip.window.update_with_buffer(&chip.buffer, WIDTH, HEIGHT).unwrap();
    }

    Ok(())
}
