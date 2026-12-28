//! The start screen: the window with no document, and a split's new pane under its chooser.
//! DAUST's logo, a card to open a PDF (or drop one on), the tools as tiles, each asking for its PDF
//! (task.rs) or opening files itself, under the recent files' first pages (recents.rs). Asked for a
//! tool before there's a PDF, the card names that job and its buttons are the picker and Cancel.
//! Laid out as myDAUST's home is: white cards on a cool grey, navy headings, orange for the one
//! action that matters most.

use crate::app::App;
use crate::brand;
use crate::task::Task;
use reader_i18n::t;
use rune::{Color, Cursor, El, Icon, PointerPress, ScrollSpec, SurfaceFit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::shell::SidebarRow;
use rune_kit::{ScrollBar, ControlSize, IconButton, IconButtonVariant, Kit};
use rune_theme_opencode::icons as ic;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The sample both phone apps offer (scripts/mobile-sample.sh): 1.6 KB, so the browser carries it too.
const SAMPLE: &[u8] = include_bytes!("../../sample/Sample.pdf");
/// Its file name, wherever it's kept.
const SAMPLE_NAME: &str = "Sample.pdf";
/// The app icon's logo alone, without its tile (`logo`).
const ICON_MONO: &str = include_str!("../assets/icon/icon-mono.svg");

/// The column's widest, and the logo's.
const COLUMN: f32 = 880.0;
const LOGO_W: f32 = 148.0;
/// Between the sections, and between the tiles.
const SECTION_GAP: f32 = 32.0;
const TILE_GAP: f32 = 12.0;
/// A tile's narrowest, and its height.
const TILE_MIN: f32 = 124.0;
const TILE_H: f32 = 112.0;
/// DAUST's orange, and what's on it (7.0:1).
fn orange() -> (Color, Color) {
    (Color::srgb_u8(0xED, 0x84, 0x25), Color::srgb_u8(0x14, 0x1A, 0x21))
}
/// A recent file's card (the thumbnails' own proportions, `recents::THUMB`).
const SHELF: [f32; 2] = [116.0, 150.0];
const SHELF_GAP: f32 = 24.0;
/// A recent card's hover/focus dismiss button, and its inset from the paper's top-trailing corner.
const REMOVE_SIZE: f32 = 20.0;
const REMOVE_INSET: f32 = 6.0;
/// The buttons' words.
const TITLE_UI: TextStyle = TextStyle::new(13.0, 600.0).lh(18.0);
/// Room kept at the pane's sides.
const SIDE: f32 = 24.0;

#[derive(Default)]
pub struct Start {
    /// The tool waiting for a PDF (task.rs).
    pub task: Option<&'static Task>,
}

/// The start screen, `top` over it (a split's chooser: the open tabs and This Document).
pub fn view(s: &App, k: &Kit, top: Option<El>) -> El {
    let [w, h] = rune::memo::layout_size("empty").unwrap_or(s.viewport);
    let split = top.is_some();
    let room = (w - 2.0 * SIDE).clamp(0.0, COLUMN);
    let content = col()
        .w(room)
        .py(SIDE)
        .children(top)
        .children(split.then(|| el().h(28.0)))
        .children((!split && room >= 320.0).then(|| row().child(logo(k.dark, LOGO_W)).pb(24.0)))
        .child(open_card(s, k, room))
        // What was open last first, in view however small the window.
        .children(recent(s, k, room))
        .children(crate::task::waiting(s).is_none().then(|| tools(k, room)));
    col()
        .key("empty")
        // The interface's direction (it sits in the pages' viewport, which keeps left to right).
        .dir(crate::i18n::direction())
        .w_full()
        .h_full()
        .fill(k.c.layer_01)
        .scroll(ScrollSpec::default())
        .child(col().w_full().min_h(h).items_center().child(el().grow(1.0)).child(content).child(el().grow(2.0)))
        .scroll_bar(k)
}

/// A section's name, a hairline running on from it.
fn section(k: &Kit, name: &str) -> El {
    row().w_full().center_y().gap(12.0).pt(SECTION_GAP).pb(14.0).child(text(name.to_string()).font(TextStyle { weight: 650.0, ..k.ty.ui }).color(k.c.text_accent)).child(el().grow(1.0).h(1.0).fill(k.c.border_muted))
}

// ---- The logo ----

/// The logo's height for its width: icon-mono.svg's lettering spans 1619 × 295 of its own units.
const LOGO_ASPECT: f32 = 295.0 / 1619.0;

/// icon-mono.svg's lettering on a view of its own extent, in the current colour.
fn logo_icon() -> &'static Icon {
    static ICON: OnceLock<Icon> = OnceLock::new();
    ICON.get_or_init(|| {
        let d = ICON_MONO.split_once(" d=\"").and_then(|(_, rest)| rest.split_once('"')).map_or("", |(d, _)| d);
        Icon::svg("logo", Box::leak(format!(r#"<svg viewBox="0 0 1619 295"><path d="{d}" fill="currentColor"/></svg>"#).into_boxed_str()))
    })
}

/// The logo, `w` wide: DAUST's navy in light, white in dark, whatever the theme colour.
fn logo(dark: bool, w: f32) -> El {
    let h = (w * LOGO_ASPECT).ceil();
    let ink = if dark { Color::WHITE } else { Color::srgb_u8(0x15, 0x3B, 0x6A) };
    // Drawn on a square box (an icon's), the art centred in it: lifted by half the difference.
    el().key("logo").size(w, h).role("img").label(brand::MAKER).child(icon(logo_icon(), w).color(ink).absolute(0.0, -(w - h) / 2.0).a11y_hidden())
}

// ---- The card ----

/// Open a PDF, in the theme colour: a press anywhere on it opens the picker, as its button does.
fn open_card(s: &App, k: &Kit, w: f32) -> El {
    let task = crate::task::waiting(s);
    // Merging and images have a picker of their own: ⌘O would open a PDF instead.
    let hint = match task {
        Some(t) if t.on_document => Some(t::start_or_press(crate::keymap::label("open"))),
        Some(_) => None,
        None => Some(t::start_drop_hint_media(crate::keymap::label("open"))),
    };
    // Saira's bold file names its family so, as its makers cut it.
    let fill = crate::theme_color::primary(crate::theme_color::chosen(), k.dark).map_or(Color::srgb_u8(0x24, 0x24, 0x24), |p| p.0);
    let wide = w >= 600.0;
    let words = col()
        .min_w(0.0)
        .gap(6.0)
        .child(text(task.map_or(t::open_a_pdf(), |t| (t.headline)())).key("start-headline").font(TextStyle { size: 30.0, weight: 700.0, tracking: -0.2, family: rune::Family::Named("Saira Thin"), ..k.ty.ui }.lh(36.0)).color(Color::WHITE).wrap())
        .children(hint.map(|h| text(h).font(k.ty.ui).color(Color::WHITE.alpha(0.78)).wrap()));
    let mut buttons = vec![];
    match task {
        Some(task) => {
            let label = if task.on_document { t::open() } else { crate::commands::by_id(task.command).map_or(t::open(), |c| c.title()) };
            buttons.push(pill("task-cancel", t::cancel(), None, false, |s, _| crate::task::cancel(s)));
            buttons.push(pill("task-choose", label, Some(&ic::FOLDER), true, move |s, tx| crate::task::choose(s, task, tx)));
        }
        None => {
            if s.recent.is_empty() {
                buttons.push(pill("sample", t::start_try_sample(), None, false, |s, _| open_sample(s)));
            }
            buttons.push(pill("open", t::open(), Some(&ic::FOLDER), true, |_, tx| crate::commands::open_dialog(tx)));
        }
    }
    let buttons = row().gap(10.0).center_y().children(buttons);
    let body = if wide { row().w_full().center_y().gap(24.0).child(words.grow(1.0)).child(buttons) } else { col().w_full().gap(20.0).child(words).child(buttons) };
    el().key(if s.recent.is_empty() { "drop" } else { "open-card" })
        .w_full()
        .px(if wide { 32.0 } else { 20.0 })
        .py(if wide { 36.0 } else { 24.0 })
        .radius(16.0)
        .fill(fill)
        .border(2.0, if s.drop_hover { orange().0 } else { Color::TRANSPARENT })
        .cursor(Cursor::Pointer)
        .focusable(false)
        .on_press(move |s: &mut App, tx: &mut Tx| match task {
            Some(task) => crate::task::choose(s, task, tx),
            None => crate::commands::open_dialog(tx),
        })
        .child(body)
}

/// The card's buttons: a capsule, orange for the main one, outlined in white for the other.
fn pill(key: &'static str, label: &'static str, glyph: Option<&'static Icon>, main: bool, press: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let ink = if main { orange().1 } else { Color::WHITE };
    let e = row().key(key).h(40.0).px(18.0).gap(8.0).center().radius(20.0).role("button").label(label).cursor(Cursor::Pointer).focusable(true).press_on_return().focus_ring(2.0, 2.0, Color::WHITE);
    let e = if main { e.fill(orange().0).hover_fill(Color::srgb_u8(0xF5, 0x9A, 0x45)) } else { e.border(1.0, Color::WHITE.alpha(0.45)).hover_fill(Color::WHITE.alpha(0.1)) };
    e.children(glyph.map(|g| icon(g, 16.0).color(ink))).child(text(label).font(TITLE_UI).color(ink)).on_press(press)
}

// ---- The tools ----

/// The tools people come for, a tile each: those that work on a document ask for it first.
fn tools(k: &Kit, w: f32) -> El {
    let task = |slug: &str| crate::task::ALL.iter().find(|t| t.slug == slug);
    let of = |slug: &str| {
        let task = task(slug)?;
        let c = crate::commands::by_id(task.command)?;
        let glyph = c.tool.map_or(&ic::FILE_DOCUMENT, |(_, i)| i);
        let label = match slug {
            "pdf-to-word" => t::export_as_word(),
            "pdf-to-excel" => t::export_as_excel(),
            _ => c.title(),
        };
        Some(tile(k, task.slug, label, glyph, move |s, tx| {
            crate::task::arm(s, task);
            crate::task::choose(s, task, tx);
        }))
    };
    let mut all: Vec<El> = ["edit", "sign"].into_iter().filter_map(of).collect();
    all.push(tile(k, "merge-pdfs", t::merge_pdfs(), &crate::toolbox::MERGE, crate::edit::split_merge::open_merge));
    all.extend(["split", "compress", "redact", "pdf-to-word", "pdf-to-excel", "encrypt"].into_iter().filter_map(of));
    if cfg!(feature = "scanner") {
        all.push(tile(k, "scan", t::start_scan(), &crate::tools::SCANNER, crate::scan::new_document));
    }
    all.push(tile(k, "from-images", t::start_from_images(), &crate::toolbox::FROM_IMAGES, crate::edit::split_merge::create_from_images));
    all.push(tile(k, "new-blank", t::start_new_blank(), &crate::tools::BLANK_PAGE, |s, _| new_blank(s)));
    // Full rows where they can be: twelve tiles in 6, 4, 3 or 2 columns.
    let fits = (((w + TILE_GAP) / (TILE_MIN + TILE_GAP)).floor() as usize).max(1);
    let cols = [6, 4, 3, 2].into_iter().find(|n| *n <= fits).unwrap_or(1);
    let each = ((w - TILE_GAP * (cols - 1) as f32) / cols as f32).max(0.0);
    let mut rows = vec![];
    let mut all = all.into_iter().map(|t| t.w(each)).peekable();
    while all.peek().is_some() {
        rows.push(row().gap(TILE_GAP).children(all.by_ref().take(cols).collect::<Vec<_>>()));
    }
    col().key("actions").w_full().child(section(k, t::menu_tools())).child(col().gap(TILE_GAP).children(rows))
}

fn tile(k: &Kit, key: &'static str, label: &'static str, glyph: &'static Icon, press: impl Fn(&mut App, &mut Tx) + 'static) -> El {
    let c = &k.c;
    let badge = el().size(42.0, 42.0).radius(21.0).center().fill(c.layer_02).child(icon(glyph, 20.0).color(c.icon_accent));
    col()
        .key(key)
        .h(TILE_H)
        .center()
        .gap(10.0)
        .px(8.0)
        .radius(14.0)
        .fill(c.bg_base)
        .border(1.0, c.border_base)
        .hover_fill(c.layer_02)
        .role("button")
        .label(label)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 2.0, c.border_focus)
        .on_press(press)
        .child(badge)
        .child(text(label).font(k.ty.small_medium).color(c.text_base).wrap().align(rune::Align::Center))
}

// ---- Recent files ----

/// The recent files: their first pages, as many as fit on a line, or as rows where not even two do.
fn recent(s: &App, k: &Kit, w: f32) -> Option<El> {
    // Files to merge or images are picked, not opened: the recent files have no part in it.
    if s.recent.is_empty() || crate::task::waiting(s).is_some_and(|t| !t.on_document) {
        return None;
    }
    let fits = ((w + SHELF_GAP) / (SHELF[0] + SHELF_GAP)).floor() as usize;
    if fits < 2 {
        return Some(rows(s, k, w));
    }
    let n = fits.min(s.recent.len());
    let cards = s.recent.iter().take(n).enumerate().map(|(i, p)| card(s, k, i, p, SHELF, k.dark));
    let more = s.recent.len() - n;
    Some(
        col()
            .w_full()
            .child(section(k, t::recent()))
            // Arrows move between the cards as laid out; Tab still visits each.
            .child(row().key("recent").role("list").label(t::recent()).gap(SHELF_GAP).directional_focus().children(cards))
            .children((more > 0).then(|| text(t::start_more_recent(more as u64)).font(k.ty.small).color(k.c.text_faint).pt(14.0))),
    )
}

/// A recent file's right-click menu.
fn recent_menu(s: &mut App, path: PathBuf, p: PointerPress) {
    use crate::own_menu::{Item, Rows};
    let rows = Rows::new().item(Item::new("remove", t::mobile_remove_recent()).icon(&ic::TRASH).danger()).done();
    crate::own_menu::open(s, t::recent(), rows, p, move |s, id, _| {
        if id == "remove" {
            crate::recents::remove(s, &path);
        }
    });
}

/// Subtitle line under a recent file's card: omits the folder separator when `folder` is empty
/// (for example a file picked directly in the browser).
fn recent_detail(folder: &str, pages: Option<u32>) -> String {
    match pages {
        Some(n) if folder.is_empty() => t::start_recent_pages_short(n),
        Some(n) => t::start_recent_detail(folder, n),
        None => folder.to_string(),
    }
}

/// A recent file: its first page (plain paper until its thumbnail comes), its name cut in the
/// middle, its folder and pages. A press or Return opens it; a right-click or the corner dismiss
/// button (shown on hover or keyboard focus) removes it from the list.
fn card(s: &App, k: &Kit, i: usize, path: &Path, size: [f32; 2], dark: bool) -> El {
    let c = &k.c;
    // The name without its .pdf, as the page itself says what it is.
    let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    let pages = s.recents.meta.get(path).and_then(|m| m.pages);
    let detail = recent_detail(&folder, pages);
    let heard = match pages {
        Some(n) if folder.is_empty() => t::start_recent_pages(n as u64),
        Some(n) => format!("{folder}, {}", t::start_recent_pages(n as u64)),
        None => folder,
    };
    // White in both appearances, as the pages are; in light a hairline over the page's edge (a
    // border of its own would be under the thumbnail), where white meets the white frame.
    let edge = (!dark).then(|| el().absolute(0.0, 0.0).size(size[0], size[1]).radius(4.0).border(1.0, Color::BLACK.alpha(0.12)));
    let paper = el()
        .key("paper")
        .size(size[0], size[1])
        .radius(4.0)
        .fill(Color::WHITE)
        .clip_rounded(4.0)
        .children(s.recents.thumb(path).map(|px| el().size(size[0], size[1]).pixels_fit(px, SurfaceFit::Fill)))
        .children(edge);
    let (open, menu, remove, remove_menu) = (path.to_path_buf(), path.to_path_buf(), path.to_path_buf(), path.to_path_buf());
    let body = col()
        .key(format!("recent-{i}"))
        .w(size[0])
        .role("button")
        .label(name.clone())
        .description(heard)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .tab_always(true)
        .press_on_return()
        .focus_ring(2.0, 4.0, c.border_focus)
        .radius(6.0)
        .on_press(move |s: &mut App| s.open_path(open.clone()))
        .on_secondary_press(move |s: &mut App, p: PointerPress, _: &mut Tx| recent_menu(s, menu.clone(), p))
        .child(k.elevate(paper, &k.elevation.raised))
        .child(text(name).font(k.ty.small_medium).color(c.text_base).truncate_middle().max_w(size[0]).pt(10.0).a11y_hidden())
        .child(text(detail).font(k.ty.small).color(c.text_faint).truncate_middle().max_w(size[0]).pt(2.0).a11y_hidden());
    // A sibling of the card button (not nested inside it), hidden at rest so the start screen stays
    // calm, revealed on hover or keyboard focus by the wrapper's hover group, and outside `paper`'s
    // clip so its focus ring stays whole. Inset inside the card so arrow-key focus keeps stepping
    // between cards while Tab reaches the button. Rune keeps `group_opacity` targets hit-testable
    // inside their group, so show it at rest when the primary pointer cannot hover (touchscreens).
    // Rune mirrors `absolute` offsets inside `empty`'s RTL direction, so this stays top-trailing.
    let remove_label = t::mobile_remove_recent();
    let rest_opacity = if s.hover_none.get() { 1.0 } else { 0.0 };
    let dismiss = el()
        .key(format!("recent-{i}-remove"))
        .absolute(size[0] - REMOVE_SIZE - REMOVE_INSET, REMOVE_INSET)
        .size(REMOVE_SIZE, REMOVE_SIZE)
        .radius(REMOVE_SIZE / 2.0)
        .center()
        .fill(c.bg_base)
        .hover(c.hover)
        .press(c.pressed)
        .border(1.0, c.border_base)
        .hover_border(c.border_strong)
        .role("button")
        .label(remove_label)
        .help(remove_label)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .tab_always(true)
        .press_on_return()
        .focus_ring(2.0, 2.0, c.border_focus)
        .group_opacity(rest_opacity, 1.0)
        .on_press(move |s: &mut App| crate::recents::remove(s, &remove))
        .on_secondary_press(move |s: &mut App, p: PointerPress, _: &mut Tx| recent_menu(s, remove_menu.clone(), p))
        .child(icon(&ic::CLOSE_SMALL, 14.0).color(c.icon_muted).a11y_hidden());
    col().key(format!("recent-{i}-item")).w(size[0]).hover_group().child(body).child(dismiss)
}

/// Where no card fits (a narrow pane): the recent files as rows.
fn rows(s: &App, k: &Kit, w: f32) -> El {
    let c = &k.c;
    let list_w = w;
    let rows = s.recent.iter().enumerate().map(|(i, path)| {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let dir = path.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
        let (open, menu, remove) = (path.clone(), path.clone(), path.clone());
        let remove_label = t::mobile_remove_recent();
        let dismiss = IconButton::new(&ic::CLOSE_SMALL)
            .control_size(ControlSize::Small)
            .variant(IconButtonVariant::GhostMuted)
            .label(remove_label)
            .help(remove_label)
            .on_press(move |s: &mut App| crate::recents::remove(s, &remove))
            .build(k)
            .key(format!("recent-{i}-remove"))
            .group_opacity(if s.hover_none.get() { 1.0 } else { 0.0 }, 1.0);
        // SidebarRow's `detail` never shrinks or truncates, so a long folder name in a narrow pane
        // would push the dismiss button off-screen; cap and middle-truncate it in `trailing` while
        // keeping `description` for screen readers.
        let folder = (!dir.is_empty()).then(|| text(dir.clone()).font(k.ty.small).color(c.text_faint).truncate_middle().max_w((list_w * 0.35).max(0.0)).a11y_hidden());
        let trailing = row().gap(6.0).center_y().min_w(0.0).children(folder).child(dismiss);
        SidebarRow::new(name)
            .icon(&ic::FILE_DOCUMENT)
            .trailing(trailing)
            .on_select(move |s: &mut App, _tx: &mut Tx| s.open_path(open.clone()))
            .build(k)
            .description(dir)
            .key(format!("recent-{i}"))
            .on_secondary_press(move |s: &mut App, p: PointerPress, _: &mut Tx| recent_menu(s, menu.clone(), p))
    });
    col().w_full().child(section(k, t::recent())).child(col().key("recent").role("list").label(t::recent()).w_full().children(rows))
}

/// New blank: one blank page, A4 or Letter as the person's region uses, in an untitled tab, as a
/// document made from images is (`edit::image_pages::new_document`).
pub fn new_blank(s: &mut App) {
    let made = reader_ops::edit::new_blank(1, paper()).and_then(|d| d.to_bytes(&reader_ops::edit::SaveOptions::default())).map_err(|e| e.to_string()).and_then(|b| untitled_file(s, b));
    let path = match made {
        Ok(p) => p,
        Err(e) => {
            tracing::warn!("can't make a blank document: {e}");
            s.edit.error = Some(t::cant_open(t::untitled()));
            return;
        }
    };
    let n = s.tabs.iter().filter(|t| t.edit.untitled).count();
    s.open_path(path);
    if let Some(tab) = s.tab_mut() {
        tab.edit.untitled = true;
        tab.title = if n == 0 { t::untitled().into() } else { t::untitled_n(n + 1) };
    }
}

/// An untitled document's file: under the cache until it's saved, or held by the page in the browser.
fn untitled_file(s: &App, bytes: Vec<u8>) -> Result<PathBuf, String> {
    #[cfg(feature = "fs")]
    {
        let dir = s.dirs.as_ref().map(|d| d.cache().to_path_buf()).unwrap_or_else(std::env::temp_dir).join("untitled");
        // The cache's untitled documents are this user's only.
        reader_core::private::dir(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("{}-blank-{}.pdf", std::process::id(), s.next_id));
        reader_core::private::write(&path, &bytes).map_err(|e| e.to_string())?;
        Ok(path)
    }
    #[cfg(not(feature = "fs"))]
    {
        let _ = s;
        Ok(crate::files::hold(&format!("{}.pdf", t::untitled()), bytes))
    }
}

/// US Letter where it's the paper sold (most of the Americas, the Philippines), A4 elsewhere, by
/// the region of the person's first language.
fn paper() -> [f64; 2] {
    let langs = reader_i18n::system_languages();
    let region = langs.first().and_then(|tag| tag.split(['-', '_']).skip(1).find(|p| p.len() == 2)).map(|r| r.to_ascii_uppercase());
    match region.as_deref() {
        Some("US" | "CA" | "MX" | "PH" | "CL" | "CO" | "VE" | "GT" | "CR" | "PA" | "PR" | "DO" | "SV" | "NI") => [612.0, 792.0],
        _ => [595.0, 842.0],
    }
}

/// Try the sample: the phones' two-page sample, copied once into the app's data where it stays
/// as left (as the phones keep theirs), and opened; in the browser, held by the page.
pub fn open_sample(s: &mut App) {
    #[cfg(feature = "fs")]
    let path = {
        let dir = s.dirs.as_ref().map(|d| d.data().to_path_buf()).unwrap_or_else(std::env::temp_dir).join("sample");
        let path = dir.join(SAMPLE_NAME);
        if !path.exists() && let Err(e) = reader_core::private::dir(&dir).and_then(|_| reader_core::private::write(&path, SAMPLE)) {
            tracing::warn!("can't copy the sample to {}: {e}", path.display());
            s.edit.error = Some(t::cant_open(SAMPLE_NAME));
            return;
        }
        path
    };
    #[cfg(not(feature = "fs"))]
    let path = crate::files::hold(SAMPLE_NAME, SAMPLE.to_vec());
    s.open_path(path);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_detail_omits_leading_dot_when_folder_empty() {
        assert_eq!(recent_detail("", Some(2)), "2 pp");
        assert_eq!(recent_detail("Folder", Some(2)), "Folder · 2 pp");
        assert_eq!(recent_detail("", None), "");
        assert_eq!(recent_detail("Folder", None), "Folder");
    }
}