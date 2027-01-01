//! What foon asks of an iPhone or iPad itself.

use objc2::MainThreadMarker;
use objc2_ui_kit::UIDevice;

/// The name in the phone's Settings, which iOS gives only as "iPhone" or "iPad".
pub fn device_name() -> Option<String> {
    let main = MainThreadMarker::new()?;
    let name = UIDevice::currentDevice(main).name().to_string();
    (!name.trim().is_empty()).then_some(name)
}

pub fn is_computer() -> bool {
    false
}

/// The phone's call screen keeps the call going.
pub fn keep_call(_name: Option<&str>) {}

/// The camera turns its own pictures.
pub fn set_turned(_quarters: u8) {}
