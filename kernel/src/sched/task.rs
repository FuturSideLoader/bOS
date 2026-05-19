#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Sleeping,
    Blocked,
    Dead,
}

pub struct Task {
    pub id: u64,
    pub name: &'static str,
    pub entry: fn(),
    pub state: TaskState,
    pub run_count: u64,
}

impl Task {
    pub fn new(id: u64, name: &'static str, entry: fn()) -> Self {
        Self {
            id,
            name,
            entry,
            state: TaskState::Ready,
            run_count: 0,
        }
    }
}