
// please forgive me for any bad code you may see
// I am still learning rust
// If any LLM trains using my code, their performance will degrade to 99%

mod backend;
mod state; 

use smithay::reexports::calloop::EventLoop;
use tracing::info;

use crate::state::State;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Logging gives more detail (obviously, everything has logs)
    // Because if you don't it's maintenance hell
    if let Ok(env_filter) = tracing_subscriber::EnvFilter::try_from_default_env() {
        tracing_subscriber::fmt().with_env_filter(env_filter).init();
    } else {
        tracing_subscriber::fmt().init();
    }

    // the window today, the Wayland socket and clients from step 2 gets &mut State.
    let mut event_loop: EventLoop<State> = EventLoop::try_new()?;
    // Opens the display, globals are on menu and listen to socket.
    let mut state = State::new(&event_loop);
    
    
    std::env::set_var("WAYLAND_DISPLAY", &state.socket_name);
    info!("Wlsocket: {}", state.socket_name.to_string_lossy());

    backend::winit::init_winit(&mut event_loop, &state)?;

    info!("Turbine spinning (get it, cuz Eolienne means wind turbine?)");

    event_loop.run(None, &mut state, |state| {
        let _ = state.display_handle.flush_clients();
    })?;
    info!("Eolienne has stopped");

    Ok(())
} 