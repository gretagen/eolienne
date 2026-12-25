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

const SETTLE_SAMPLES: u32 = 40;

impl State {
    // Single writer for advertised mode (so startup and resize don't drift apart.)
    pub fn set_output_mode(&self, size: Size<i32, Physical>) {
        let mode = Mode { size, refresh: self.refresh_millihz };
        // Delete first, or the old mode stays advertised forever
        if let Some(old) = self.output.current_mode() {
            if old != mode {
                self.output.delete_mode(old);
            }
        }
        // Preferred must be set before the state change, otherwise the mode
        // event goes out without the Preferred flag and nothing corrects it
        self.output.set_preferred(mode);
        self.output.change_current_state(
            Some(mode),
            Some(Transform::Flipped180),
            Some(Scale::Integer(1)),
            None,
        );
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

        // Store the average before deciding anything, it used to be thrown away
        self.refresh_millihz = next;
        self.refresh_samples = self.refresh_samples.saturating_add(1);

        // Fresh numbers wobble, don't advertise those
        if self.refresh_samples < SETTLE_SAMPLES { return; }

        // On a real move? Re-advertise
        // The older threshold fired whenever the instantaneous sample sat 8000 mHz off the average, which is every other frame.
        let advertised = self.output.current_mode().map(|m| m.refresh).unwrap_or(0);
        let moved = if advertised == 0 {
            self.refresh_millihz > 0
        } else {
            (self.refresh_millihz - advertised).abs() * 10 > advertised
        };
        if moved {
            if let Some(mode) = self.output.current_mode() {
                self.set_output_mode(mode.size);
            }
        }
    }
}
