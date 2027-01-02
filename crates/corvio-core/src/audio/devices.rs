//! Finding microphones and headphones by name. An empty name is whatever
//! Windows uses.

use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait};
use cpal::Device;
use std::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    pub outputs: Vec<String>,
    pub inputs: Vec<String>,
}

/// Held while a device is opened. On Linux the search below has every device
/// open for a moment, and then nobody else can open one.
pub(super) fn alone() -> Option<MutexGuard<'static, ()>> {
    static ONE: Mutex<()> = Mutex::new(());
    cfg!(target_os = "linux").then(|| ONE.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Everything connected. Can take a moment, so not for the UI thread.
pub fn names() -> Names {
    let _alone = alone();
    let host = cpal::default_host();
    let tidy = |found: Vec<Device>| {
        let mut n: Vec<String> = found.iter().filter_map(|d| d.name().ok()).collect();
        n.sort();
        n.dedup();
        n
    };
    Names {
        outputs: tidy(host.output_devices().map_or(Vec::new(), Iterator::collect)),
        inputs: tidy(host.input_devices().map_or(Vec::new(), Iterator::collect)),
    }
}

fn named(devices: impl Iterator<Item = Device>, name: &str) -> Option<Device> {
    let mut devices = devices;
    devices.find(|d| !name.is_empty() && d.name().is_ok_and(|n| n == name))
}

/// The output called `name`, or the default one if it is not connected.
pub fn output(name: &str) -> Result<Device> {
    let host = cpal::default_host();
    let own = || named(host.output_devices().ok()?, name);
    own()
        .or_else(|| host.default_output_device())
        .ok_or_else(|| anyhow!("no audio output device"))
}

/// The microphone called `name`, or the default one if it is not connected.
pub fn input(name: &str) -> Result<Device> {
    let host = cpal::default_host();
    let own = || named(host.input_devices().ok()?, name);
    own()
        .or_else(|| host.default_input_device())
        .ok_or_else(|| anyhow!("no microphone found"))
}
