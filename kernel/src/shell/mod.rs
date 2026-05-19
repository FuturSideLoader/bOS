pub mod commands;

use crate::vga;

const COMMAND_BUFFER_SIZE: usize = 256;
const HISTORY_SIZE: usize = 8;

static mut COMMAND_BUFFER: [u8; COMMAND_BUFFER_SIZE] = [0; COMMAND_BUFFER_SIZE];
static mut COMMAND_LENGTH: usize = 0;

static mut HISTORY: [[u8; COMMAND_BUFFER_SIZE]; HISTORY_SIZE] =
    [[0; COMMAND_BUFFER_SIZE]; HISTORY_SIZE];
static mut HISTORY_LENGTHS: [usize; HISTORY_SIZE] = [0; HISTORY_SIZE];
static mut HISTORY_COUNT: usize = 0;

pub fn init() {
    vga::print("\n");
    vga::print("bOS shell ready.\n");
    vga::print("Type 'help' to list commands.\n");
    print_prompt();
}

pub fn handle_character(character: u8) {
    match character {
        b'\n' => execute_current_command(),
        8 => backspace(),
        byte => push_character(byte),
    }
}

pub fn print_prompt() {
    vga::print("\nbOS> ");
}

fn push_character(character: u8) {
    unsafe {
        if COMMAND_LENGTH >= COMMAND_BUFFER_SIZE - 1 {
            return;
        }

        COMMAND_BUFFER[COMMAND_LENGTH] = character;
        COMMAND_LENGTH += 1;

        vga::print_char(character);
    }
}

fn backspace() {
    unsafe {
        if COMMAND_LENGTH == 0 {
            return;
        }

        COMMAND_LENGTH -= 1;
        COMMAND_BUFFER[COMMAND_LENGTH] = 0;

        vga::backspace();
    }
}

fn execute_current_command() {
    vga::print("\n");

    let command = unsafe {
        core::str::from_utf8_unchecked(&COMMAND_BUFFER[..COMMAND_LENGTH])
    };

    let command = trim(command);

    if !command.is_empty() {
        save_history(command);
    }

    commands::execute(command);

    clear_command_buffer();
    print_prompt();
}

fn clear_command_buffer() {
    unsafe {
        for i in 0..COMMAND_BUFFER_SIZE {
            COMMAND_BUFFER[i] = 0;
        }

        COMMAND_LENGTH = 0;
    }
}

fn save_history(command: &str) {
    unsafe {
        for i in (1..HISTORY_SIZE).rev() {
            HISTORY[i] = HISTORY[i - 1];
            HISTORY_LENGTHS[i] = HISTORY_LENGTHS[i - 1];
        }

        let bytes = command.as_bytes();
        let length = min(bytes.len(), COMMAND_BUFFER_SIZE - 1);

        for i in 0..COMMAND_BUFFER_SIZE {
            HISTORY[0][i] = 0;
        }

        for i in 0..length {
            HISTORY[0][i] = bytes[i];
        }

        HISTORY_LENGTHS[0] = length;

        if HISTORY_COUNT < HISTORY_SIZE {
            HISTORY_COUNT += 1;
        }
    }
}

pub fn print_history() {
    unsafe {
        if HISTORY_COUNT == 0 {
            vga::print("No command history.\n");
            return;
        }

        for i in 0..HISTORY_COUNT {
            vga::print_hex(i as u64);
            vga::print(": ");

            let command = core::str::from_utf8_unchecked(&HISTORY[i][..HISTORY_LENGTHS[i]]);
            vga::print(command);
            vga::print("\n");
        }
    }
}

fn trim(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut start = 0;
    let mut end = bytes.len();

    while start < end && bytes[start] == b' ' {
        start += 1;
    }

    while end > start && bytes[end - 1] == b' ' {
        end -= 1;
    }

    unsafe { core::str::from_utf8_unchecked(&bytes[start..end]) }
}

fn min(a: usize, b: usize) -> usize {
    if a < b {
        a
    } else {
        b
    }
}