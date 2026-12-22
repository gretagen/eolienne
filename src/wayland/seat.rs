// Seat plumbing. No keyboard or pointer devices are added yet (that's for later <3),
// but State must implement SeatHandler anyway: the SeatState field in state.rs requires it.

use smithay::{
    delegate_seat,
    input::{SeatHandler, SeatState},
    reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use crate::state::State;

// smithay already implements KeyboardTarget, PointerTarget, TouchTarget and
// WaylandFocus for WlSurface, so it can serve as the focus type directly.
// It'd be useless to write more code when the literal thing provides it.
// Swap it for a proper FocusTarget enum when focus routing gets built.
impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }
}

delegate_seat!(State);
