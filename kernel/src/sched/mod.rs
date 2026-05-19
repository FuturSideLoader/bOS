pub mod task;

use alloc::vec::Vec;

use crate::vga;
use task::{Task, TaskState};

const MAX_TASKS: usize = 32;

static mut TASKS: Option<Vec<Task>> = None;
static mut CURRENT_TASK_INDEX: usize = 0;
static mut NEXT_TASK_ID: u64 = 1;

pub fn init() {
    unsafe {
        TASKS = Some(Vec::new());
        CURRENT_TASK_INDEX = 0;
        NEXT_TASK_ID = 1;
    }

    create_kernel_task("idle", idle_task);

    vga::print("Scheduler initialized.\n");
}

pub fn create_kernel_task(name: &'static str, entry: fn()) -> Option<u64> {
    unsafe {
        let tasks = TASKS.as_mut()?;

        if tasks.len() >= MAX_TASKS {
            return None;
        }

        let id = NEXT_TASK_ID;
        NEXT_TASK_ID += 1;

        tasks.push(Task::new(id, name, entry));

        Some(id)
    }
}

pub fn run_next() {
    unsafe {
        let tasks = match TASKS.as_mut() {
            Some(tasks) => tasks,
            None => return,
        };

        if tasks.is_empty() {
            return;
        }

        CURRENT_TASK_INDEX = (CURRENT_TASK_INDEX + 1) % tasks.len();

        let task = &mut tasks[CURRENT_TASK_INDEX];

        if task.state == TaskState::Ready {
            task.run_count += 1;
            (task.entry)();
        }
    }
}

pub fn print_tasks() {
    unsafe {
        let tasks = match TASKS.as_ref() {
            Some(tasks) => tasks,
            None => {
                vga::print("Scheduler not initialized.\n");
                return;
            }
        };

        vga::print("Tasks:\n");

        for task in tasks.iter() {
            vga::print("  id=");
            vga::print_hex(task.id);
            vga::print(" name=");
            vga::print(task.name);
            vga::print(" runs=");
            vga::print_hex(task.run_count);
            vga::print("\n");
        }
    }
}

pub fn task_count() -> usize {
    unsafe {
        match TASKS.as_ref() {
            Some(tasks) => tasks.len(),
            None => 0,
        }
    }
}

fn idle_task() {}
