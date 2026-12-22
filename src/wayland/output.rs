// wl_output: how we describe our screen to clients.
// for disaplay

use std::time::{Duration, Instant};

use smithay::{
    delegate_output,
    output::{Mode, Scale},
    utils::{Physical, Size, Transform},
    wayland::output::OutputHandler,
};

use crate::state::State;

impl OutputHandler for State {}

delegate_output!(State);

impl State {
    // Single writer for advertised mode (so startup and resize don't drift apart.)
    pub fn set_output_mode(&self, size: Size<i32, Physical>) {
        let mode = Mode { size, refresh: self.refresh_millihz };
        self.output.change_current_state(
            Some(mode),
            Some(Transform::Normal),
            Some(Scale::Integer(1)),
            None,
        );
        self.output.set_preferred(mode);
    }

    // Vblank's is winit redraw's CLOCK, so the actual refresh rate is one with measure
    // Note to self : geeze this is hard.
    pub fn note_present(&mut self) {
        let now = Instant::now();
        let Some(previous) = self.last_present.replace(now) else { return };
        let elapsed = now - previous;
        if elapsed < Duration::from_millis(2) || elapsed > Duration::from_millis(500) { return };
        let sample = (1_000_000_000 / elapsed.as_micros()) as i32;
        let next = if self.refresh_millihz == 0 { 
            sample
        } else {
            (self.refresh_millihz * 7 + sample) / 8
        };
        // A mode event on each friend is just spam
        // only re-advertise on a real change
        if (next - self.refresh_millihz).abs() >= 1000 {
            self.refresh_millihz = next;
            if let Some(mode) = self.output.current_mode() {
                self.set_output_mode(mode.size);
            }
        }
    }
}