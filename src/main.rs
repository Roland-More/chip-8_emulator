use minifb::{Key, Window, WindowOptions};

mod chip8;
use chip8::Chip8;

mod fontset;
use fontset::FONTSET;

mod instructions;

// window size
const WIDTH: usize = 64;
const HEIGHT: usize = 32;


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
    const INSTRUCTIONS_PER_FRAME: usize = 10; // aiming for 600 instructions per second
    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Process instructions
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            chip.exec_next(&window);
        }

        // Translate the emulated buffer to the window buffer
        // The loop fuses buffer and chip.framebuffer and iterates over them returning tuples
        for (pixel, &is_white) in buffer.iter_mut().zip(chip.framebuffer.iter()) {
            *pixel = if is_white { 0xFFFFFF } else { 0x000000 };
        }
        // render at 60Hz
        window.update_with_buffer(&buffer, WIDTH, HEIGHT).unwrap();
    }

    Ok(())
}
