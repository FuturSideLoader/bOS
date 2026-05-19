const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;
const VGA_COLOR: u8 = 0x0f;

static mut CURSOR_X: usize = 0;
static mut CURSOR_Y: usize = 0;

pub fn clear_screen() {
    for y in 0..VGA_HEIGHT {
        for x in 0..VGA_WIDTH {
            write_cell(x, y, b' ', VGA_COLOR);
        }
    }

    unsafe {
        CURSOR_X = 0;
        CURSOR_Y = 0;
    }
}

pub fn print(text: &str) {
    for byte in text.bytes() {
        print_char(byte);
    }
}

pub fn print_char(character: u8) {
    match character {
        b'\n' => new_line(),
        8 => backspace(),
        byte => write_byte(byte),
    }
}

pub fn print_hex(value: u64) {
    print("0x");

    for i in (0..16).rev() {
        let nibble = ((value >> (i * 4)) & 0xF) as u8;

        let character = match nibble {
            0..=9 => b'0' + nibble,
            _ => b'A' + (nibble - 10),
        };

        write_byte(character);
    }
}

pub fn backspace() {
    unsafe {
        if CURSOR_X == 0 {
            return;
        }

        CURSOR_X -= 1;
        write_cell(CURSOR_X, CURSOR_Y, b' ', VGA_COLOR);
    }
}

fn write_byte(byte: u8) {
    unsafe {
        if CURSOR_X >= VGA_WIDTH {
            new_line();
        }

        write_cell(CURSOR_X, CURSOR_Y, byte, VGA_COLOR);
        CURSOR_X += 1;
    }
}

fn new_line() {
    unsafe {
        CURSOR_X = 0;

        if CURSOR_Y + 1 >= VGA_HEIGHT {
            scroll_up();
        } else {
            CURSOR_Y += 1;
        }
    }
}

fn scroll_up() {
    for y in 1..VGA_HEIGHT {
        for x in 0..VGA_WIDTH {
            let from = (y * VGA_WIDTH + x) * 2;
            let to = ((y - 1) * VGA_WIDTH + x) * 2;

            unsafe {
                *VGA_BUFFER.offset(to as isize) = *VGA_BUFFER.offset(from as isize);
                *VGA_BUFFER.offset((to + 1) as isize) = *VGA_BUFFER.offset((from + 1) as isize);
            }
        }
    }

    for x in 0..VGA_WIDTH {
        write_cell(x, VGA_HEIGHT - 1, b' ', VGA_COLOR);
    }

    unsafe {
        CURSOR_Y = VGA_HEIGHT - 1;
    }
}

fn write_cell(x: usize, y: usize, byte: u8, color: u8) {
    let offset = (y * VGA_WIDTH + x) * 2;

    unsafe {
        *VGA_BUFFER.offset(offset as isize) = byte;
        *VGA_BUFFER.offset((offset + 1) as isize) = color;
    }
}