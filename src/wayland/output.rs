// Output handler. Every method has a default, so nothing to override yet.
// Modes/scaling/refresh pacing land here later.

use smithay::{delegate_output, wayland::output::OutputHandler};

use crate::state::State;

impl OutputHandler for State {}

delegate_output!(State);
