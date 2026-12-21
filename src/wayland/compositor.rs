
// Sexiest part of my compositor hopefully
// THE COMPOSITE YUUHHHHHHH
// hold on
// one goon and I'm starting to write this
// Okay I'm back
// Felt good
// Also got distracted from doomscrolling, social media really will kill us all
// Also went to turn on the AC
// Anyway, time to write awful eyebleeding code again

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_compositor, delegate_shm,
    reexports::wayland_server::{
        protocol::{wl_buffer::WlBuffer, wl_surface::WlSurface},
        Client,
    },
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
        shm::{ShmHandler, ShmState},
    },
};

use crate::state::{ClientState, State};

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    // Some state belongs to a single client btw, not the whole ass compositor
    // So? we attached a client side when it connected.
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client.get_data::<ClientState>().unwrap().compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        // Let's smithay track buffer a surface is currently showing
        on_commit_buffer_handler::<Self>(surface);
    }
}

// Oopsies! looks like a client threw away a buffer...
// Hehe~ That's fine sillies
// Mommy never kept that buffer...
impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

delegate_compositor!(State);
delegate_shm!(State);

// done for now