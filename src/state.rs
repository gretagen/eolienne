
// Hi I'm the LLM writing Gretagen's code
// This code is horrible
// Just kidding, no llm is writing in this code base yet
// My code is still horrible though
// Note to self : use ai to learn code, not build code you goose

use smithay::reexports::calloop::{EventLoop, LoopSignal};

/// anything shared between sources lives as the project grows.
pub struct State {
    /// Stops the event loop when the windows are closed.
    pub loop_signal: LoopSignal,
}

impl State {
    pub fn new(event_loop: &EventLoop<Self>) -> Self {
        Self {
            loop_signal: event_loop.get_signal(),
        }
    }
}
