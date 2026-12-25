// Hey claude write me a wayland window compositor in rust make no mistakes
// Hi this is claude writing Gretagen's code
// I can say that his code and codebase is terrible
// (Just kidding, no llm is writing in this code base yet)
// (My code is still horrible though)
// (Note to self : use ai to learn code, not build code you goose)

use std::{ffi::OsString, sync::Arc, time::Instant};

// Here we go, pain, this is absolute hell for me
// probably because I have never done a wayland compositor EVER
// It's time to drop, LET'S A GOOOOO!!!!!!

use smithay::{
    backend::renderer::damage::OutputDamageTracker,
    desktop::{Space, Window},
    input::SeatState,
    output::{Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{generic::Generic, EventLoop, Interest, LoopSignal, Mode, PostAction},
        wayland_server::{
            backend::{ClientData, ClientId, DisconnectReason},
            BindError, Display, DisplayHandle,
        },
    },
    utils::{Clock, Monotonic},
    wayland::{
        compositor::{CompositorClientState, CompositorState},
        dmabuf::DmabufState,
        output::OutputManagerState,
        shell::xdg::XdgShellState,
        shm::ShmState,
        socket::ListeningSocketSource,
    },
};
use tracing::{info, warn};

// hey claude write a lot of comments here so people feel smart 
// of course gretagen! writing a lot of unecessary comments now :

// anything shared between sources lives as the project grows.
pub struct State {
    // Stops the event loop when the windows are closed.
    pub loop_signal: LoopSignal,

    // Send events and accept new ones here
    pub display_handle: DisplayHandle,

    // a client a name must put in reach us WAYLAND_DISPLAY
    // who's writing these comments, some kind of caveman?
    // oh right it's claude
    // Note to claude : you suck at writing comments
    // anyway stop writing comments, we need more slop code
    // Yes gretagen! writing more AI-slop now
    pub socket_name: OsString,
    // seriously, all those comments just for one line?
    // god damn it claude you suck
    // let me handle this myself
    // Note to anthropic : fix your fucking AI immediately
    
    // Anyway : one field per item via menu.
    // creating one of those things advertises the global it's matching to clients
    pub compositor_state: CompositorState,
    pub shm_state: ShmState,
    pub xdg_shell: XdgShellState,
    pub seat_state: SeatState<State>,
    // The dmabuf global lives here so clients can ask which GPU to use
    pub dmabuf_state: DmabufState,

    // Our screen is ad-
    // wait hold on switching machines
    // back on my gaming pc
    // Anyway as I was saying *clears throat*
    // Our screen is advertised as wl_output
    // ew fuck advertisements
    // eolienne is corporate adslop
    pub output: Output,
    // refresh rate thing
    pub refresh_millihz: i32,
    pub refresh_samples: u32,
    pub last_present: Option<Instant>,
    // Now I'm going to attempt to render windows in the space.
    pub space: Space<Window>,
    pub damage_tracker: OutputDamageTracker, // He's one shot
    pub clock: Clock<Monotonic>, // CLOCKS MY NICE PERSON??
}

// Hey guys since Eolienne is corporate adslop, I got tim sweeney to write the code
// Hi I'm tim sweeny and I can't write shit
// So all the code you'll see from now on in this section is AI slop

#[derive(Default)] // ai slop btw

// Oh shit my claude tokens ran out I have to go
// I'm back where did tim sweeny go?
// Oh he only wrote one line
// Guess I gotta do the rest
// let me cook (my code is ass)
// "Your code is ass? more like your comments are ass"
// "SHUT THE FUCK UP BEAMY"
pub struct ClientState {
    pub compositor_state: CompositorClientState,
}

impl ClientData for ClientState {
      fn initialized(&self, client_id: ClientId) { // fn stands for fortnite btw
        info!("Client's here: {client_id:?}");
      }
      fn disconnected(&self, client_id: ClientId, reason: DisconnectReason) {
        info!("Client left you: {client_id:?} ({reason:?})");
      }
}

impl State {
    pub fn new(event_loop: &EventLoop<Self>) -> Result<Self, Box<dyn std::error::Error>> {
        // Sorry I'm too lazy to explain what this does
        // ask AI if you want to know or something
        // Who needs comments these days
        let display: Display<Self> = Display::new()?;
        let display_handle = display.handle();

        // Knock knock 
        // who's there?
        // THE FRONT DOOR
        // Honey came in and she caught me red-handed
        // Creepin' with the girl next door
        // Picture this, we were both butt naked
        // Bangin' on the bathroom floor
        // How could I forget that I had given her an extra key?
        // All this time she was standin' there
        // She never took her eyes off me
        let socket = ListeningSocketSource::with_name("wayland-0").or_else(|err| match err {
            BindError::AlreadyInUse => ListeningSocketSource::new_auto(),
            other => Err(other),
        })?;
        let socket_name = socket.socket_name().to_os_string();

        let loop_handle = event_loop.handle();

        // Soo everytime a client sends us sum we read it with our love handles
        // I mean "handlers"
        // so the display is owned by this source, it MUST NEVER BE DROPPED IN HERE
        // NEVER NEVER ABSOLUTE NEVER
        loop_handle.insert_source(socket, |client_stream, _, state| {
            let accepted = state
                .display_handle
                .insert_client(client_stream,Arc::new(ClientState::default()));
        if let Err(err) = accepted {
            warn!("Sorry, Eolienne Can't accept that client : {err}")
        }
    })?;

    // the display lives inside this source so it never gets dropped,
    // and this is where incoming client requests actually get dispatched
    loop_handle.insert_source(
        Generic::new(display, Interest::READ, Mode::Level),
        |_, display, data| {
            // Safety: we DO NOT, UNDER ANY CIRCUSTANCES drop the display
            unsafe {
                display.get_mut().dispatch_clients(data).unwrap();
            }
            Ok(PostAction::Continue)
        },
    )?;

    // The menu creates each state once and the matching global then appears
    let compositor_state = CompositorState::new::<Self>(&display_handle);
    let shm_state = ShmState::new::<Self>(&display_handle, vec![]);
    let xdg_shell = XdgShellState::new::<Self>(&display_handle);

    // Once again, another advertisement
    // for uhh... xdzs.. no. *clears throat*
    // zxdg_output_mmanager_V1 *cough cough* such a long name
    // This value carries the global's ID.
    // The ID has no destrctutor.
    // IT WILL stay advertised.
    let _ = OutputManagerState::new_with_xdg_output::<Self>(&display_handle);

    let mut seat_state = SeatState::new();
    // Seat exists, what now?
    // NO FUCKING KEYBOARD OR POINTERS (that's for later <3)
    // clients that still ask for a seat still get one, though
    let _seat = seat_state.new_wl_seat(&display_handle, "eolienne");

    let output = Output::new(
        "eolienne".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Eolienne".into(),
            model: "Winit".into(),
        },
    );
    
    // Same story : No destructor
    // And global keeps it's own clone of the output; so guess what?
    // dropping both is fine
    let _output_global = output.create_global::<Self>(&display_handle);

    let damage_tracker = OutputDamageTracker::from_output(&output);

    Ok(Self {
        loop_signal: event_loop.get_signal(),
        display_handle, 
        socket_name,
        compositor_state,
        shm_state,
        xdg_shell,
        seat_state,
        dmabuf_state: DmabufState::new(),
        output,
        refresh_millihz: 0,
        refresh_samples: 0,
        last_present: None,
        space: Space::default(),
        damage_tracker,
        clock: Clock::new(),
    })
  }   
}
    
