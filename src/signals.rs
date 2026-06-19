use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Debug, Default)]
pub struct SignalState {
    termination_requested: Arc<AtomicBool>,
}

impl SignalState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request_termination(&self) {
        self.termination_requested.store(true, Ordering::SeqCst);
    }

    pub fn termination_requested(&self) -> bool {
        self.termination_requested.load(Ordering::SeqCst)
    }
}

pub fn install_signal_handler() -> Result<SignalState, ctrlc::Error> {
    let state = SignalState::new();
    let handler_state = state.clone();

    ctrlc::set_handler(move || {
        handler_state.request_termination();
    })?;

    Ok(state)
}
