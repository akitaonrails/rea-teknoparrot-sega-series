//! Per-game settings, stored as `key = value` lines in
//! `<data>/settings/<slug>.cfg`.
//!
//! [`OPTIONS`] names every setting once (`rea_launcher::cfg` option specs):
//! its key, its flag (`--steering-lock` for `steering_lock`), the values it
//! takes, and the label and description the window and `--help` show. The
//! file parser, the command line, `--help`, the template and the window rows
//! all come from it. Unknown keys and comments are kept when the launcher
//! rewrites the file, so a player's notes survive.

use std::io;
use std::path::Path;

use rea_launcher::cfg::{self, KeyStyle, Kind, OptionSpec, Rejected, Resolution, Value};
use rea_launcher::display;
use rea_launcher::gamescope::{SIZE_MAX, SIZE_MIN, Size, UPSCALERS, Upscaler, fit};
use rea_launcher::wheel::SteeringLock;

use crate::catalog::Game;

/// Flags spell keys with hyphens: `--steering-lock` is `steering_lock`.
pub const STYLE: KeyStyle = KeyStyle::Underscore;

/// A look: a named set of picture values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    /// The cabinet's own picture: the game's size, smooth scaling.
    Original,
    /// Drawn sharper for the player's screen, FSR to fill it.
    Recommended,
    SteamDeck,
}

/// The keys a look sets: one changed by hand (a row, a flag) makes the
/// look custom.
pub const PICTURE: [&str; 5] = ["render", "output", "upscaler", "sharpness", "fullscreen"];

pub const LOOKS: &[(&str, &str)] = &[
    ("original", "Original"),
    ("recommended", "Recommended"),
    ("steam_deck", "Steam Deck"),
];

impl Look {
    pub const ALL: [Look; 3] = [Look::Original, Look::Recommended, Look::SteamDeck];

    pub fn key(self) -> &'static str {
        match self {
            Look::Original => "original",
            Look::Recommended => "recommended",
            Look::SteamDeck => "steam_deck",
        }
    }

    pub fn from_key(key: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.key() == key)
    }

    pub fn label(self) -> &'static str {
        LOOKS
            .iter()
            .find(|(k, _)| *k == self.key())
            .map_or("", |(_, l)| l)
    }

    /// The look for `screen`: Steam Deck on a Deck's screen.
    pub fn recommended(screen: Option<(u32, u32)>) -> Look {
        if display::is_steam_deck(screen) {
            Look::SteamDeck
        } else {
            Look::Recommended
        }
    }

    /// Applies this look's values to `s` on `screen` (`native` is the
    /// cabinet's size; the game's own limits are applied when planning).
    pub fn apply(self, s: &mut Settings, native: Size, screen: Option<(u32, u32)>) {
        let screen = screen
            .and_then(display::landscape)
            .map_or(Size::new(1920, 1080), |(w, h)| Size::new(w, h));
        match self {
            Look::Original => {
                s.render = None;
                s.output = screen;
                s.upscaler = Upscaler::Linear;
            }
            Look::Recommended => {
                s.render = Some(fit(native, screen));
                s.output = screen;
                s.upscaler = Upscaler::Fsr;
            }
            Look::SteamDeck => {
                let (w, h) = display::STEAM_DECK_SCREEN;
                let deck = Size::new(w, h);
                s.render = Some(fit(native, deck));
                s.output = deck;
                s.upscaler = Upscaler::Linear;
            }
        }
        s.look = Some(self);
    }
}

const NATIVE: &cfg::Aliases = &[("native", Resolution::Original)];

pub const LOCKS: &[(&str, &str)] = &[
    ("180", "180°"),
    ("270", "270° (arcade cabinet)"),
    ("360", "360°"),
    ("540", "540°"),
    ("900", "900°"),
    ("full", "The wheel's full rotation"),
];

/// Every per-game option: settings key, flag and window control.
pub const OPTIONS: &[OptionSpec] = &[
    OptionSpec::new(
        "look",
        Kind::Choice(LOOKS),
        "Look",
        "Sets the picture options at once: the cabinet's picture, sharper for your \
         screen, or for the Steam Deck. Options set after it win.",
    ),
    OptionSpec::new(
        "render",
        Kind::Size {
            min: SIZE_MIN,
            max: SIZE_MAX,
            aliases: NATIVE,
        },
        "Game resolution",
        "The size the game draws at, or native for the cabinet's own. Sharper but heavier \
         when larger.",
    )
    .with_example("1920x1080"),
    OptionSpec::new(
        "output",
        Kind::Size {
            min: SIZE_MIN,
            max: SIZE_MAX,
            aliases: cfg::SIZES_ONLY,
        },
        "Screen size",
        "The size the picture is shown at on your screen (Linux).",
    )
    .with_example("3840x2160")
    .helper_owned(),
    OptionSpec::new(
        "upscaler",
        Kind::Choice(UPSCALERS),
        "Upscaler",
        "How the picture is enlarged to the screen size (Linux).",
    )
    .helper_owned(),
    OptionSpec::new(
        "sharpness",
        Kind::Range { min: 0, max: 20 },
        "Sharpness",
        "How sharp FSR and NVIDIA Image Scaling make the picture; 0 is sharpest (Linux).",
    )
    .helper_owned(),
    OptionSpec::new(
        "fullscreen",
        Kind::Toggle,
        "Full screen",
        "Fills the screen; off shows the game in a window (Linux).",
    )
    .helper_owned(),
    OptionSpec::new(
        "steering_lock",
        Kind::Choice(LOCKS),
        "Steering lock",
        "How far your wheel turns from full left to full right in the game; the \
         cabinets turned 270°.",
    ),
    OptionSpec::new(
        "force_feedback",
        Kind::Range { min: 0, max: 200 },
        "Force feedback",
        "The strength of the wheel's force feedback, in percent of the game's; 0 turns it off. \
         Unset: the game's own, or half of it on a direct-drive wheel.",
    ),
    OptionSpec::new(
        "invert_ffb",
        Kind::Toggle,
        "Invert force feedback",
        "Flip the direction of steering force feedback when a wheel driver pushes the wrong way \
         (for example Thrustmaster T300RS on Windows).",
    ),
    OptionSpec::new(
        "deadzone",
        Kind::Range { min: 0, max: 30 },
        "Stick dead zone",
        "How far, in percent, a pad's stick moves before the car steers.",
    ),
    OptionSpec::new(
        "lan_cabinets",
        Kind::Range { min: 1, max: 8 },
        "LAN cabinets",
        "Total linked cabinets for Daytona Championship USA on a 192.168.1.x LAN; 1 is single \
         player.",
    ),
    OptionSpec::new(
        "cabinet_id",
        Kind::Range { min: 1, max: 8 },
        "Cabinet ID",
        "This PC's cabinet number in a linked Daytona Championship USA race: 1 is Master, 2 to 8 \
         are Slaves.",
    ),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The look last chosen; its values are in the fields below.
    pub look: Option<Look>,
    /// The size the game itself draws at; `None`: the cabinet's own.
    pub render: Option<Size>,
    /// What gamescope shows on the screen.
    pub output: Size,
    pub upscaler: Upscaler,
    /// 0–20, gamescope's FSR/NIS sharpness (0 = sharpest).
    pub sharpness: u8,
    pub fullscreen: bool,
    pub steering_lock: SteeringLock,
    /// Force feedback strength, percent of the game's (0–200); `None`
    /// (unset): the game's own, or [`rea_launcher::ffb::DIRECT_DRIVE_STRENGTH`]
    /// on a direct-drive base ([`Settings::ffb_percent`]).
    pub force_feedback: Option<u8>,
    /// Flip the sign of steering constant force (for wheels whose driver
    /// reverses FFB polarity, such as Thrustmaster T300RS on Windows).
    pub invert_ffb: bool,
    /// Pad stick dead zone, percent of the stick's travel (0–30).
    pub deadzone: u8,
    /// Total linked cabinets for Daytona Championship USA LAN play (1 = off,
    /// 2–8 = linked).
    pub lan_cabinets: u8,
    /// This cabinet's ID in a linked Daytona Championship USA race
    /// (1 = Master, 2–8 = Slave).
    pub cabinet_id: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            look: None,
            render: None,
            output: Size::new(3840, 2160),
            upscaler: Upscaler::Fsr,
            sharpness: 5,
            fullscreen: true,
            steering_lock: SteeringLock::DEFAULT,
            force_feedback: None,
            invert_ffb: false,
            deadzone: 5,
            lan_cabinets: 1,
            cabinet_id: 1,
        }
    }
}

impl Settings {
    /// Sets one key from a checked value (the option table's parser, the
    /// command line and the window all come through here).
    pub fn apply(&mut self, key: &str, value: Value) -> Result<(), Rejected> {
        match (key, value) {
            ("look", Value::Choice(v)) => {
                self.look = Look::from_key(v);
            }
            ("render", Value::Size(Resolution::Size(w, h))) => self.render = Some(Size::new(w, h)),
            ("render", Value::Size(_)) => self.render = None,
            ("output", Value::Size(Resolution::Size(w, h))) => self.output = Size::new(w, h),
            ("upscaler", Value::Choice(v)) => {
                self.upscaler = Upscaler::parse(v).ok_or(Rejected::Unknown)?;
            }
            ("sharpness", Value::Number(n)) => self.sharpness = n as u8,
            ("fullscreen", Value::Toggle(b)) => self.fullscreen = b,
            ("steering_lock", Value::Choice(v)) => {
                self.steering_lock = match v {
                    "full" => SteeringLock::Full,
                    d => SteeringLock::Degrees(d.parse().map_err(|_| Rejected::Unknown)?),
                };
            }
            ("force_feedback", Value::Number(n)) => self.force_feedback = Some(n as u8),
            ("invert_ffb", Value::Toggle(b)) => self.invert_ffb = b,
            ("deadzone", Value::Number(n)) => self.deadzone = n as u8,
            ("lan_cabinets", Value::Number(n)) => self.lan_cabinets = n as u8,
            ("cabinet_id", Value::Number(n)) => self.cabinet_id = n as u8,
            _ => return Err(Rejected::Unknown),
        }
        Ok(())
    }

    /// Read a settings file; bad values fall back to the default and are reported.
    pub fn parse(text: &str) -> (Self, Vec<String>) {
        let mut s = Settings::default();
        let problems = cfg::spec::parse_file(text, "settings", OPTIONS, |k, v| s.apply(k, v));
        (s, problems)
    }

    /// The file value of `key`.
    pub fn value(&self, key: &str) -> Option<String> {
        Some(match key {
            "look" => self.look?.key().into(),
            "render" => self.render.map_or("native".into(), |z| z.to_string()),
            "output" => self.output.to_string(),
            "upscaler" => self.upscaler.key().into(),
            "sharpness" => self.sharpness.to_string(),
            "fullscreen" => cfg::on_off(self.fullscreen).into(),
            "steering_lock" => match self.steering_lock {
                SteeringLock::Full => "full".into(),
                SteeringLock::Degrees(d) => d.to_string(),
            },
            "force_feedback" => self.force_feedback?.to_string(),
            "invert_ffb" => cfg::on_off(self.invert_ffb).into(),
            "deadzone" => self.deadzone.to_string(),
            "lan_cabinets" => self.lan_cabinets.to_string(),
            "cabinet_id" => self.cabinet_id.to_string(),
            _ => return None,
        })
    }

    /// Rewrite `existing` with these settings, keeping comments and
    /// unknown keys in place ([`Settings::save_over`] what `existing` says).
    pub fn save(&self, existing: &str) -> String {
        self.save_over(existing, &Settings::parse(existing).0, &[])
    }

    /// Rewrite `existing` (or a new file's template) with the keys whose
    /// value differs from `base`, what the launcher took the file to mean,
    /// and the keys in `given` (the player's own flags): a line it couldn't
    /// read (`fullscreen = off # mine`) stays as the player wrote it unless
    /// that setting is changed; a look no longer in use is cleared.
    pub fn save_over(&self, existing: &str, base: &Settings, given: &[&str]) -> String {
        let mut out = if existing.trim().is_empty() {
            cfg::spec::template(HEADING, OPTIONS)
        } else {
            existing.to_string()
        };
        for spec in OPTIONS {
            match (self.value(spec.key), base.value(spec.key)) {
                (now, then) if now == then && !given.contains(&spec.key) => {}
                (Some(v), _) => out = cfg::spec::set_key(&out, spec, &v),
                (None, _) => out = cfg::clear_key(&out, spec.key),
            }
        }
        out
    }

    /// The stick dead zone as a fraction of the travel.
    pub fn deadzone_fraction(&self) -> f32 {
        f32::from(self.deadzone) / 100.0
    }

    /// Force feedback strength in percent of the game's, for a wheel that
    /// is (`direct_drive`) a direct-drive base or not
    /// ([`rea_launcher::ffb::game_strength`]).
    pub fn ffb_percent(&self, direct_drive: bool) -> u8 {
        rea_launcher::ffb::game_strength(self.force_feedback, direct_drive)
    }

    /// Force feedback strength as a factor (1.0 = the game's) on a wheel
    /// that isn't direct drive; the player's own value when set.
    pub fn force_feedback_gain(&self) -> f32 {
        f32::from(self.ffb_percent(false)) / 100.0
    }
}

/// A game's settings file and the lines it couldn't read (`None`: no file
/// yet). An unreadable file is an error, never defaults a later save would
/// write over it.
pub fn read(file: &Path) -> io::Result<Option<(Settings, Vec<String>)>> {
    Ok(cfg::read_file(file)?.map(|text| Settings::parse(&text)))
}

/// Writes `s` into `file` ([`Settings::save`]) as a whole-file swap; a
/// file that can't be read is left alone and the error returned.
pub fn write(file: &Path, s: &Settings) -> io::Result<()> {
    let existing = cfg::read_file(file)?.unwrap_or_default();
    rea_launcher::fsx::write_atomic(file, s.save(&existing))
}

/// [`write`] of the keys that differ from `base`, what [`load`] gave (a
/// look decided for this run only stays out of the file), and of the keys
/// in `given`, the player's own flags.
pub fn write_over(file: &Path, s: &Settings, base: &Settings, given: &[&str]) -> io::Result<()> {
    let existing = cfg::read_file(file)?.unwrap_or_default();
    rea_launcher::fsx::write_atomic(file, s.save_over(&existing, base, given))
}

/// A game's settings for a start or its settings page, and the lines its
/// file couldn't read. While the player chose no picture (no file yet, or
/// no look and no picture key in it) the recommended look for `screen` is
/// decided: saved when the screen is known, so a Play or `--play` before
/// the settings page uses it too; for this run only when it isn't (the
/// command line on Linux), so the window decides it later from the real
/// screen.
pub fn load(
    file: &Path,
    game: &Game,
    screen: Option<(u32, u32)>,
) -> io::Result<(Settings, Vec<String>)> {
    let text = cfg::read_file(file)?.unwrap_or_default();
    let (mut s, mut problems) = Settings::parse(&text);
    let chosen = cfg::entries(&text).any(|e| e.key == "look" || PICTURE.contains(&e.key));
    if chosen {
        return Ok((s, problems));
    }
    Look::recommended(screen).apply(&mut s, game.native, screen);
    if game.render_fixed() {
        s.render = None;
    }
    if screen.is_some()
        && let Err(e) = write(file, &s)
    {
        problems.push(format!(
            "couldn't save the recommended look to {}: {e}",
            file.display()
        ));
    }
    Ok((s, problems))
}

/// Comment lines at the top of a new settings file.
pub const HEADING: &str = "Settings for one game of the Sega racing launcher.\n\
    Every key is also a command-line flag with --set <id> or --play <id>: steering_lock = 540 \
    is --steering-lock 540.";

/// The template a new settings file starts from (also `--help`'s source).
pub fn template() -> String {
    cfg::spec::template(HEADING, OPTIONS)
}

/// The option lines of `--help`.
pub fn usage() -> String {
    cfg::spec::usage(OPTIONS, STYLE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_comments_and_unknown_keys() {
        let text = "# my notes\nupscaler = nis\nfuture_key = 7\noutput=2560x1440\n";
        let (s, problems) = Settings::parse(text);
        assert!(
            problems.is_empty() || problems.iter().all(|p| p.contains("future_key")),
            "{problems:?}"
        );
        assert_eq!(s.upscaler, Upscaler::Nis);
        assert_eq!(s.output, Size::new(2560, 1440));
        let saved = s.save(text);
        assert!(
            saved.starts_with("# my notes\nupscaler = nis\nfuture_key = 7\n"),
            "{saved}"
        );
        assert_eq!(saved, text, "nothing changed, nothing written");
        assert_eq!(Settings::parse(&saved).0, s);
    }

    #[test]
    fn bad_values_fall_back_and_are_reported() {
        let (s, p) = Settings::parse(
            "output = 99x99\nsharpness = 50\nfullscreen = maybe\nsteering_lock = 333\ndeadzone = 90",
        );
        assert_eq!(s, Settings::default());
        assert_eq!(p.len(), 5, "{p:?}");
    }

    #[test]
    fn wheel_options_round_trip() {
        let (s, p) = Settings::parse(
            "steering_lock = full\nforce_feedback = 150\ninvert_ffb = on\ndeadzone = 12\n\
             lan_cabinets = 4\ncabinet_id = 2\n",
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(s.steering_lock, SteeringLock::Full);
        assert_eq!(s.force_feedback_gain(), 1.5);
        assert_eq!(s.ffb_percent(true), 150, "the player's choice on any wheel");
        assert!(s.invert_ffb);
        assert!((s.deadzone_fraction() - 0.12).abs() < 1e-6);
        assert_eq!((s.lan_cabinets, s.cabinet_id), (4, 2));
        let again = Settings::parse(&s.save("")).0;
        assert_eq!(again, s);
    }

    /// rea-teknoparrot-sega-series#6: unset, the strength is the game's
    /// on a geared wheel and half of it on a direct-drive base, and the
    /// file keeps the key commented out.
    #[test]
    fn an_unset_strength_is_half_on_a_direct_drive_wheel() {
        let (s, _) = Settings::parse("#force_feedback =\n");
        assert_eq!(s.force_feedback, None);
        assert_eq!((s.ffb_percent(false), s.ffb_percent(true)), (100, 50));
        assert!(!s.save("").contains("\nforce_feedback ="), "stays unset");
    }

    #[test]
    fn looks_fit_the_cabinet_shape_to_the_screen() {
        let mut s = Settings::default();
        Look::Recommended.apply(&mut s, Size::new(800, 480), Some((3840, 2160)));
        assert_eq!(s.render, Some(Size::new(3600, 2160)), "5:3 inside 16:9");
        assert_eq!(s.upscaler, Upscaler::Fsr);
        assert_eq!(s.look, Some(Look::Recommended));
        Look::SteamDeck.apply(&mut s, Size::new(1280, 720), None);
        assert_eq!(s.output, Size::new(1280, 800));
        assert_eq!(s.render, Some(Size::new(1280, 720)));
        Look::Original.apply(&mut s, Size::new(1280, 720), Some((2560, 1440)));
        assert_eq!(s.render, None);
        assert_eq!(s.output, Size::new(2560, 1440));
        assert_eq!(s.upscaler, Upscaler::Linear);
    }

    #[test]
    fn a_line_the_launcher_cant_read_stays_until_that_setting_changes() {
        let text = "fullscreen = off # trailing\nsharpness = 99\nupscaler = nis\n";
        let (mut s, problems) = Settings::parse(text);
        assert_eq!(problems.len(), 2, "{problems:?}");
        let saved = s.save(text);
        assert!(
            saved.starts_with(text),
            "never replaced by the default: {saved}"
        );
        s.sharpness = 3;
        let saved = s.save(text);
        assert!(
            saved.contains("sharpness = 3\n") && saved.contains("fullscreen = off # trailing\n")
        );
    }

    #[test]
    fn a_look_given_up_is_cleared_from_the_file() {
        let mut s = Settings::default();
        Look::Original.apply(&mut s, Size::new(1280, 720), None);
        let text = s.save("");
        assert!(text.contains("look = original\n"), "{text}");
        s.look = None;
        s.upscaler = Upscaler::Nis;
        assert_eq!(Settings::parse(&s.save(&text)).0, s);
    }

    #[test]
    fn an_unreadable_file_is_never_written_over() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("sr3.cfg");
        std::fs::create_dir(&file).unwrap();
        assert!(read(&file).is_err());
        assert!(write(&file, &Settings::default()).is_err());
        assert!(file.is_dir());
        std::fs::remove_dir(&file).unwrap();
        // Latin-1 notes keep their letters
        std::fs::write(&file, b"# a\xe7\xe3o\nupscaler = nis\n").unwrap();
        let (mut s, _) = read(&file).unwrap().unwrap();
        s.deadzone = 9;
        write(&file, &s).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.starts_with("# a\u{e7}\u{e3}o\nupscaler = nis\n"),
            "{text}"
        );
    }

    #[test]
    fn the_first_load_decides_the_recommended_look_and_saves_it() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("settings/src.cfg");
        let src = crate::catalog::by_slug("src").unwrap();
        let (s, problems) = load(&file, src, Some((1280, 800))).unwrap();
        assert!(problems.is_empty());
        assert_eq!(s.look, Some(Look::SteamDeck));
        assert_eq!(s.output, Size::new(1280, 800));
        assert_eq!(read(&file).unwrap().unwrap().0, s, "saved");
        // a second load reads the file, whatever the screen
        assert_eq!(load(&file, src, Some((3840, 2160))).unwrap().0, s);
        let dcusa = crate::catalog::by_slug("dcusa").unwrap();
        let (s, _) = load(&t.path().join("dcusa.cfg"), dcusa, None).unwrap();
        assert_eq!((s.look, s.render), (Some(Look::Recommended), None));
    }

    #[test]
    fn without_a_screen_the_look_is_used_but_not_saved_and_decided_later() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("settings/src.cfg");
        let src = crate::catalog::by_slug("src").unwrap();
        // the command line on Linux: 1920x1080 for this run, nothing saved
        let (s, _) = load(&file, src, None).unwrap();
        assert_eq!(s.look, Some(Look::Recommended));
        assert_eq!(s.output, Size::new(1920, 1080));
        assert!(!file.exists());
        // --set saves only its own key, on top of that run's values
        let mut set = s.clone();
        set.steering_lock = SteeringLock::Degrees(540);
        set.deadzone = 5; // given, though it is the value already
        write_over(&file, &set, &s, &["steering_lock", "deadzone"]).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("\nsteering_lock = 540\n"), "{text}");
        assert!(
            text.contains("\ndeadzone = 5\n"),
            "a flag is always saved: {text}"
        );
        assert!(
            !text.contains("\nlook =") && !text.contains("\noutput ="),
            "{text}"
        );
        // the window, with the real screen, decides and saves the look then
        let (w, _) = load(&file, src, Some((1280, 800))).unwrap();
        assert_eq!(w.look, Some(Look::SteamDeck));
        assert_eq!(w.steering_lock, SteeringLock::Degrees(540));
        assert_eq!(read(&file).unwrap().unwrap().0, w);
    }

    #[test]
    fn the_template_lists_every_option_commented() {
        let t = template();
        for spec in OPTIONS {
            assert!(t.contains(&format!("#{} =", spec.key)), "{}", spec.key);
        }
        assert_eq!(Settings::parse(&t).0, Settings::default());
    }
}
