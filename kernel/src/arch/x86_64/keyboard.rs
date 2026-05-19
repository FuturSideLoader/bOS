use crate::arch::x86_64::port::inb;
use crate::{shell, vga};

const KEYBOARD_DATA_PORT: u16 = 0x60;

static mut LEFT_SHIFT_PRESSED: bool = false;
static mut RIGHT_SHIFT_PRESSED: bool = false;

pub fn init() {
    vga::print("PS/2 keyboard initialized.\n");
}

pub fn handle_interrupt() {
    let scancode = unsafe { inb(KEYBOARD_DATA_PORT) };

    update_shift_state(scancode);

    if is_key_release(scancode) {
        return;
    }

    if let Some(character) = scancode_to_ascii(scancode) {
        shell::handle_character(character);
    }
}

fn update_shift_state(scancode: u8) {
    unsafe {
        match scancode {
            0x2A => LEFT_SHIFT_PRESSED = true,
            0x36 => RIGHT_SHIFT_PRESSED = true,
            0xAA => LEFT_SHIFT_PRESSED = false,
            0xB6 => RIGHT_SHIFT_PRESSED = false,
            _ => {}
        }
    }
}

fn is_shift_pressed() -> bool {
    unsafe { LEFT_SHIFT_PRESSED || RIGHT_SHIFT_PRESSED }
}

fn is_key_release(scancode: u8) -> bool {
    scancode & 0x80 != 0
}

fn scancode_to_ascii(scancode: u8) -> Option<u8> {
    let shift = is_shift_pressed();

    match scancode {
        0x02 => Some(if shift { b'!' } else { b'1' }),
        0x03 => Some(if shift { b'@' } else { b'2' }),
        0x04 => Some(if shift { b'#' } else { b'3' }),
        0x05 => Some(if shift { b'$' } else { b'4' }),
        0x06 => Some(if shift { b'%' } else { b'5' }),
        0x07 => Some(if shift { b'^' } else { b'6' }),
        0x08 => Some(if shift { b'&' } else { b'7' }),
        0x09 => Some(if shift { b'*' } else { b'8' }),
        0x0A => Some(if shift { b'(' } else { b'9' }),
        0x0B => Some(if shift { b')' } else { b'0' }),

        0x10 => Some(letter(b'q', shift)),
        0x11 => Some(letter(b'w', shift)),
        0x12 => Some(letter(b'e', shift)),
        0x13 => Some(letter(b'r', shift)),
        0x14 => Some(letter(b't', shift)),
        0x15 => Some(letter(b'y', shift)),
        0x16 => Some(letter(b'u', shift)),
        0x17 => Some(letter(b'i', shift)),
        0x18 => Some(letter(b'o', shift)),
        0x19 => Some(letter(b'p', shift)),

        0x1E => Some(letter(b'a', shift)),
        0x1F => Some(letter(b's', shift)),
        0x20 => Some(letter(b'd', shift)),
        0x21 => Some(letter(b'f', shift)),
        0x22 => Some(letter(b'g', shift)),
        0x23 => Some(letter(b'h', shift)),
        0x24 => Some(letter(b'j', shift)),
        0x25 => Some(letter(b'k', shift)),
        0x26 => Some(letter(b'l', shift)),

        0x2C => Some(letter(b'z', shift)),
        0x2D => Some(letter(b'x', shift)),
        0x2E => Some(letter(b'c', shift)),
        0x2F => Some(letter(b'v', shift)),
        0x30 => Some(letter(b'b', shift)),
        0x31 => Some(letter(b'n', shift)),
        0x32 => Some(letter(b'm', shift)),

        0x0C => Some(if shift { b'_' } else { b'-' }),
        0x0D => Some(if shift { b'+' } else { b'=' }),
        0x1A => Some(if shift { b'{' } else { b'[' }),
        0x1B => Some(if shift { b'}' } else { b']' }),
        0x27 => Some(if shift { b':' } else { b';' }),
        0x28 => Some(if shift { b'"' } else { b'\'' }),
        0x29 => Some(if shift { b'~' } else { b'`' }),
        0x2B => Some(if shift { b'|' } else { b'\\' }),
        0x33 => Some(if shift { b'<' } else { b',' }),
        0x34 => Some(if shift { b'>' } else { b'.' }),
        0x35 => Some(if shift { b'?' } else { b'/' }),

        0x39 => Some(b' '),
        0x1C => Some(b'\n'),
        0x0E => Some(8),

        _ => None,
    }
}

fn letter(lowercase: u8, shift: bool) -> u8 {
    if shift {
        lowercase - 32
    } else {
        lowercase
    }
}