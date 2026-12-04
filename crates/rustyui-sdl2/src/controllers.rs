//! Keep connected SDL game controllers open while the host uses directional navigation.
use sdl2::{controller::GameController, event::Event, GameControllerSubsystem};
use std::collections::HashMap;

pub(super) struct Controllers {
    subsystem: GameControllerSubsystem,
    open: HashMap<u32, GameController>,
}

impl Controllers {
    /// Open currently mapped devices, permitting a keyboard-only installation.
    pub fn new(sdl: &sdl2::Sdl) -> Option<Self> {
        let subsystem = sdl.game_controller().ok()?;
        let count = subsystem.num_joysticks().unwrap_or(0);
        let mut controllers = Self {
            subsystem,
            open: HashMap::new(),
        };
        for index in 0..count {
            controllers.add(index);
        }
        Some(controllers)
    }
    /// Retain the controller by instance id until SDL reports disconnection.
    fn add(&mut self, index: u32) {
        if self.subsystem.is_game_controller(index) {
            if let Ok(device) = self.subsystem.open(index) {
                self.open.insert(device.instance_id(), device);
            }
        }
    }
    /// Update handles when a controller arrives or leaves the host.
    pub fn handle(&mut self, event: &Event) {
        match *event {
            Event::ControllerDeviceAdded { which, .. } => self.add(which),
            Event::ControllerDeviceRemoved { which, .. } => {
                self.open.remove(&which);
            }
            _ => (),
        }
    }
}
