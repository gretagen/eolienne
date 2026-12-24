
// xdg_shell handler. Everything here is a stub for now: mapping windows,
// sending configures and popup handling come later.

use smithay::{
    delegate_xdg_shell,
    desktop::Window,
    reexports::wayland_server::protocol::wl_seat::WlSeat,
    utils::{Serial, Size},
    wayland::shell::xdg::{
        PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
    },
};

use crate::state::State;

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        let size = self
        .output
        .current_mode()
        .map(|mode| Size::from((mode.size.w, mode.size.h)))
        .unwrap_or(Size::from((800, 600)));
        
        surface.with_pending_state(|state| 
            { state.size = Some(size); 
        });
        
        surface.send_configure();
        
        let window = Window::new_wayland_window(surface);
        self.space.map_element(window, (0,0), true);

    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {


    }

    fn grab(&mut self, _surface: PopupSurface, _seat: WlSeat, _serial: Serial) {
        
    }

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
        
    }
}

delegate_xdg_shell!(State);
