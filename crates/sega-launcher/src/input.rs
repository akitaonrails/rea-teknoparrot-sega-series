//! What this launcher hands the SDK's input thread
//! (`rea_launcher_native::feeder`): the cabinets' stick lines for
//! windowsarcadeloader ([`Cabinet`] as a [`Wire`]), the player's wheel
//! options ([`tuning`]), and the wheel the emulators read themselves
//! ([`emu_wheel`]).

use rea_launcher::hub::HubPaths;
use rea_launcher::hub::bindings::Bindings;
use rea_launcher::hub::wheel_map::EmuWheel;
use rea_launcher::wheel::{Source, WheelProfile, known};
use rea_launcher_native::feeder::{self, Frame, InputService, Tuning, Wire};
use sega_core::input::{Button, Cabinet, StickLayout, default_pad_map};
use sega_core::settings::Settings;

/// The player's pad layout: the cabinets', with the changes saved in the
/// data folder's `controls.cfg`. A file that can't be read leaves the
/// cabinets' layout, and `warn` hears why.
pub fn bindings(paths: &HubPaths, warn: impl FnOnce(&str)) -> Bindings<Button> {
    let file = paths.controls_file();
    Bindings::load(&file, default_pad_map()).unwrap_or_else(|e| {
        warn(&format!(
            "{}: {e}; the default pad layout is used",
            file.display()
        ));
        Bindings::new(default_pad_map())
    })
}

/// The input thread with the player's pad layout `bindings`; a wheel's
/// paddles shift. Prefers a saved `wheel.ini` in the data folder when present.
pub fn service(paths: &HubPaths, bindings: &Bindings<Button>) -> InputService {
    InputService::start_with_wheel_file(
        bindings.map().clone(),
        Some((Button::GearUp, Button::GearDown)),
        Some(paths.wheel_file()),
    )
}

/// A windowsarcadeloader game's input: one `p1` line per change.
pub struct Stick(pub Cabinet);

impl Stick {
    pub fn boxed(layout: StickLayout) -> Box<dyn Wire> {
        Box::new(Stick(Cabinet::new(layout)))
    }
}

impl Wire for Stick {
    fn encode(&mut self, frame: &Frame) -> String {
        format!("{}\n", self.0.pipe_line(&frame.controls))
    }

    /// windowsarcadeloader ends the game and gives back what it set up.
    fn quit(&self) -> Option<&'static str> {
        Some("quit")
    }
}

/// The player's wheel and pad options for one run. An unset force
/// feedback strength is the game's own, or half of it on a direct-drive
/// base (the SDK's default: rea-teknoparrot-sega-series#6); a strength the
/// player set plays on every wheel.
pub fn tuning(s: &Settings) -> Tuning {
    Tuning {
        deadzone: s.deadzone_fraction(),
        lock: s.steering_lock,
        ffb_gain: s.force_feedback_gain(),
        direct_drive_gain: match s.force_feedback {
            Some(_) => None,
            None => Tuning::default().direct_drive_gain,
        },
    }
}

/// The wheel SDL sees, for the emulators that open it themselves
/// (lindbergh-loader, Flycast, xemu): its calibration from `wheel.ini`
/// (the data folder's, else the shared one; else the SDK's guess), its
/// paddles from the saved gear buttons (else the known model's), and
/// whether it is a direct-drive base. A short look before the game
/// starts; `None` while the input thread holds SDL, or without a wheel.
pub fn emu_wheel(paths: &HubPaths) -> Option<(EmuWheel, bool)> {
    let w = feeder::find_wheel_with_profile(Some(&paths.wheel_file()))?;
    let saved = [paths.wheel_file(), HubPaths::shared_wheel_file()]
        .into_iter()
        .find_map(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| WheelProfile::<Button>::from_cfg(&t))
        .filter(|p| (p.wheel.vid, p.wheel.pid) == (w.vid, w.pid));
    let paddles = saved.and_then(|p| {
        let btn = |target: Button| {
            p.buttons.iter().find_map(|(b, bind)| {
                (*b == target && bind.source == Source::Wheel).then_some(bind.button)
            })
        };
        btn(Button::GearUp).zip(btn(Button::GearDown))
    });
    Some((w.emu(paddles), known::direct_drive(w.vid, w.pid)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::wheel::{Control, Controls, SteeringLock};

    #[test]
    fn the_settings_reach_the_input_thread() {
        let s = Settings {
            steering_lock: SteeringLock::Degrees(540),
            force_feedback: Some(50),
            deadzone: 10,
            ..Settings::default()
        };
        let t = tuning(&s);
        assert_eq!(t.lock, SteeringLock::Degrees(540));
        assert_eq!(t.ffb_gain, 0.5);
        assert_eq!(
            t.gain_for(0x0eb7, 0x0020),
            0.5,
            "the player's 50 on a CSL DD"
        );
        // unset: the game's own on a geared wheel, half on a direct-drive one
        let t = tuning(&Settings::default());
        assert_eq!(t.gain_for(0x046d, 0xc24f), 1.0);
        assert_eq!(t.gain_for(0x0eb7, 0x0020), 0.5);
    }

    #[test]
    fn the_stick_writes_one_line_per_frame_and_quits_politely() {
        let mut wire = Stick(Cabinet::new(StickLayout::Sequential));
        let frame = Frame {
            controls: Controls {
                buttons: Button::Start.bit(),
                ..Controls::default()
            },
            ..Frame::default()
        };
        assert_eq!(wire.encode(&frame), "p1 1000 0 0 0 0 0 0\n");
        assert_eq!(wire.quit(), Some("quit"));
    }
}
