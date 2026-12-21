// Hey claude write me a wayland window compositor in rust make no mistakes
// Hi this is claude writing Gretagen's code
// I can say that his code and codebase is terrible
// (Just kidding, no llm is writing in this code base yet)
// (My code is still horrible though)
// (Note to self : use ai to learn code, not build code you goose)

use std::{ffi::OsString, sync::Arc};

// Here we go, pain, this is absolute hell for me
// probably because I have never done a wayland compositor EVER
// It's time to drop, LET'S A GOOOOO!!!!!!

use smithay:{
    input::SeatState,
    output::{Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{generic::Generic,w EventLoop, Interest, LoopSignal, Mode, PostAction},
        wayland_sever::{
            backend::{ClientID, ClientData}
            Displayn DisplayHandle,
        },
    },
    wayland::{
        compositor::{CompositorClientState::State},
        output::OutputManagerState,
        shell::xdg::XdgShellState,
        shm:ShmState,
        socket::ListeningSocketSource,
    },
};
use tracing::(info, warn);;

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

    // Our screen is ad-
    // wait hold on switching machines



}

impl State {
    pub fn new(event_loop: &EventLoop<Self>) -> Self {
        Self {
            loop_signal: event_loop.get_signal(),
        }
    }
