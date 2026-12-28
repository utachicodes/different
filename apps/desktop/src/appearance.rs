//! The app's appearance (Settings ▸ Appearance): light, as DAUST's own apps are, unless the person
//! chooses dark or the system's. `appearance` in settings.toml: absent for light, "dark" or "system".

use crate::app::App;
use reader_i18n::t;
use rune::{El, Tx};
use rune_kit::{Kit, SegmentedControl};
use std::sync::atomic::{AtomicU8, Ordering};

const KEY: &str = "appearance";
/// In the setting's order: 0 light, 1 dark, 2 the system's.
const IDS: [&str; 3] = ["light", "dark", "system"];
const UNREAD: u8 = u8::MAX;
static CHOSEN: AtomicU8 = AtomicU8::new(UNREAD);

fn chosen() -> u8 {
    match CHOSEN.load(Ordering::Relaxed) {
        UNREAD => reread(),
        n => n,
    }
}

/// The file's choice (settings.toml changed, or was imported); one this version doesn't know is light.
pub fn reread() -> u8 {
    let n = crate::config::string(KEY).and_then(|id| IDS.iter().position(|i| *i == id)).unwrap_or(0) as u8;
    CHOSEN.store(n, Ordering::Relaxed);
    n
}

/// Whether the interface is dark, the system's appearance being `system`.
pub fn dark(system: bool) -> bool {
    match chosen() {
        0 => false,
        1 => true,
        _ => system,
    }
}

/// Settings ▸ Appearance's first row; it applies at once.
pub fn setting(k: &Kit) -> El {
    let labels = [t::mobile_appearance_light(), t::mobile_appearance_dark(), t::mobile_appearance_system()];
    let control = SegmentedControl::new(&labels, Some(usize::from(chosen())))
        .fit()
        .label(t::mobile_appearance())
        .on_pick(|_: &mut App, i, tx: &mut Tx| {
            CHOSEN.store(i as u8, Ordering::Relaxed);
            crate::config::set(KEY, (i != 0).then(|| IDS[i]));
            tx.instant();
        })
        .build(k)
        .key("appearance-mode");
    crate::settings::setting(k, "appearance-mode", t::mobile_appearance(), None, Some(control))
}
