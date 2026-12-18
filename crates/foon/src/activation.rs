//! foon on the session bus as `org.freedesktop.Application`, by which avb-endpointd starts or wakes it for a ring.

use std::collections::HashMap;

use zbus::blocking::Connection;
use zbus::interface;
use zbus::zvariant::OwnedValue;

use crate::paths::PRODUCTION;

/// foon's application ID, and so its name on the bus.
pub const NAME: &str = crate::app::APP_ID;

/// The object the specification makes of the name.
const PATH: &str = if PRODUCTION {
    "/run/foon"
} else {
    "/run/foon/dev"
};

/// What avb-endpointd asks for as a call rings, with who rings as its parameter.
pub const CALL: &str = "avb-call";

/// The platform data's key for the Ring's flags, a byte, which a daemon without it leaves out.
const RING_FLAGS: &str = "avb-ring-flags";

pub enum Asked {
    /// Show foon, as a launcher starting it does.
    Activate,
    /// A ring, by the parameter and the Ring's flags.
    Call(String, u8),
}

/// foon's name on the bus, until dropped.
pub struct Service {
    _connection: Connection,
}

/// None without a session bus, or where the name is taken.
pub fn start(asked: impl Fn(Asked) + Send + Sync + 'static) -> Option<Service> {
    let application = Application {
        asked: Box::new(asked),
    };
    let connection = zbus::blocking::connection::Builder::session()
        .ok()?
        .serve_at(PATH, application)
        .ok()?
        .name(NAME)
        .ok()?
        .build()
        .ok()?;
    Some(Service {
        _connection: connection,
    })
}

struct Application {
    asked: Box<dyn Fn(Asked) + Send + Sync>,
}

#[interface(name = "org.freedesktop.Application")]
impl Application {
    fn activate(&self, _platform_data: HashMap<String, OwnedValue>) {
        (self.asked)(Asked::Activate);
    }

    fn open(&self, _uris: Vec<String>, _platform_data: HashMap<String, OwnedValue>) {
        (self.asked)(Asked::Activate);
    }

    fn activate_action(
        &self,
        action_name: String,
        parameter: Vec<OwnedValue>,
        platform_data: HashMap<String, OwnedValue>,
    ) {
        if action_name == CALL
            && let Some(text) = parameter
                .first()
                .and_then(|value| String::try_from(value.clone()).ok())
        {
            let flags = platform_data
                .get(RING_FLAGS)
                .and_then(|value| u8::try_from(value.clone()).ok())
                .unwrap_or(0);
            (self.asked)(Asked::Call(text, flags));
        }
    }
}
