//! The bar over the page's own text while the Edit tool has it picked or open for typing: its font,
//! size, bold, italic and colour. What's typed is kept first, and typing goes on after, with the same
//! words selected; words selected in a paragraph change alone, but for the size, which is the whole
//! paragraph's (`engine::restyle`: its lines are set anew to fit its column). Each press is one edit.

use super::elements;
use super::markup;
use super::text_edit;
use crate::app::App;
use crate::own_menu::{At, Item, Rows};
use reader_i18n::t;
use reader_ops::edit::text::{self as engine, Grow, Restyle, StyledSpan, TextStyle};
use reader_ops::edit::{FontSpec, Op, annots};
use rune::{El, Icon};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit};
use rune_theme_opencode::icons as ic;
use std::cell::RefCell;
use std::rc::Rc;

static BOLD: Icon = Icon { name: "text-bold", view: 16.0, body: r#"<path d="M5 3H8.5A2.4 2.4 0 0 1 8.5 7.8H5ZM5 7.8H9.1A2.6 2.6 0 0 1 9.1 13H5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"# };
static ITALIC: Icon = Icon { name: "text-italic", view: 16.0, body: r#"<path d="M7 3H11.5M4.5 13H9M9.25 3L6.75 13" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round"/>"# };
static SMALLER: Icon = Icon { name: "text-smaller", view: 16.0, body: r#"<path d="M3.5 8H12.5" stroke="currentColor" stroke-linecap="round"/>"# };

const ITEM: f32 = 28.0;
const PAD: f32 = 4.0;
const GAP: f32 = 2.0;
const HEIGHT: f32 = ITEM + 2.0 * PAD;
const FONT_W: f32 = 132.0;
const SIZE_W: f32 = 40.0;
/// The font, three for the size, bold, italic and colour, with two rules between.
const WIDTH: f32 = 2.0 * PAD + FONT_W + 2.0 * ITEM + SIZE_W + 3.0 * ITEM + 2.0 * 9.0 + 8.0 * GAP;
/// How far it stands from the text, from what's said under text being typed in, and from the foot
/// of the pages, where the status pills are.
const OFF: f32 = 12.0;
const NOTE: f32 = 40.0;
const FOOT: f32 = 44.0;

const SIZES: [f64; 17] = [6.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 36.0, 48.0, 60.0, 72.0];

/// A document's page.
type PageOf = (u64, usize);

/// A page's text by its style, for the document shown, and the style last told.
#[derive(Default)]
pub struct State {
    spans: RefCell<Option<(PageOf, Rc<Vec<StyledSpan>>)>>,
    last: RefCell<Option<TextStyle>>,
}

/// The page and place of the text the bar is for.
fn place(s: &App) -> Option<(usize, [f64; 4])> {
    if !elements::active(s) {
        return None;
    }
    text_edit::open_area(s).or_else(|| elements::picked_at_rest(s).map(|(page, t)| (page, t.rect)))
}

/// The style of the text the bar is for: of what's selected, the character before the caret, or
/// its first line.
fn style(s: &App) -> Option<TextStyle> {
    let (page, rect) = place(s)?;
    let ed = &s.tab()?.edit.editor.as_ref()?.doc;
    let key = (elements::doc_id(s)?, page);
    let st = &s.edit.tf;
    let known = st.spans.borrow().as_ref().filter(|c| c.0 == key).map(|c| c.1.clone());
    let spans = known.unwrap_or_else(|| {
        let v = Rc::new(engine::page_styles(ed, page).unwrap_or_default());
        *st.spans.borrow_mut() = Some((key, v.clone()));
        *st.last.borrow_mut() = None;
        v
    });
    let within = |r: &[f64; 4]| (r[0] + r[2]) / 2.0 >= rect[0] - 1.0 && (r[0] + r[2]) / 2.0 <= rect[2] + 1.0 && (r[1] + r[3]) / 2.0 >= rect[1] - 1.0 && (r[1] + r[3]) / 2.0 <= rect[3] + 1.0;
    let at = text_edit::styled_point(s).and_then(|p| engine::hit_style(&spans, p));
    // (Words just typed past the line's old end aren't on the page yet: as the last told.)
    let now = at.map(|h| h.style.clone()).or_else(|| st.last.borrow().clone().filter(|_| text_edit::open_area(s).is_some())).or_else(|| {
        spans.iter().filter(|p| within(&p.rect)).min_by(|a, b| a.rect[1].total_cmp(&b.rect[1]).then(a.rect[0].total_cmp(&b.rect[0]))).map(|p| p.style.clone())
    });
    *st.last.borrow_mut() = now.clone();
    now
}

/// `change` made to the text picked or being typed in.
fn change(s: &mut App, change: Restyle) {
    let Some((page, rect)) = place(s) else { return };
    let typing = text_edit::typing_state(s);
    if !text_edit::commit(s) {
        return;
    }
    let Some(t) = text_edit::pick_as(s, page, rect, typing.as_ref().map(|t| t.line)) else { return };
    let range = typing.as_ref().and_then(|t| t.range()).filter(|_| change.size.is_none());
    let op = |grow| Op::StyleText { page, target: t.target.clone(), range, style: change.clone(), grow };
    let mut done = super::apply(s, op(Grow::Push));
    let why = s.edit.error.take();
    // No room for it below: over what's there, marked till it's saved, as typing offers to.
    let over = done.is_none();
    if over {
        done = super::apply(s, op(Grow::Overlap));
    }
    let now = match done {
        Some(reader_ops::edit::OpResult::Placed { rect, .. }) => {
            if over {
                text_edit::overlaps(s, page, rect);
            }
            rect
        }
        Some(_) => rect,
        None => {
            s.edit.error = why;
            elements::fail(s, page, rect, |why| why);
            rect
        }
    };
    match typing {
        Some(t) => text_edit::resume(s, page, now, t),
        None => elements::back_to(s, page, now),
    }
}

fn step(s: &mut App, up: bool) {
    let Some(now) = style(s).map(|t| t.size) else { return };
    let to = if up { SIZES.iter().copied().find(|v| *v > now + 0.05).unwrap_or(now + 12.0) } else { SIZES.iter().rev().copied().find(|v| *v < now - 0.05).unwrap_or((now - 1.0).max(1.0)) };
    change(s, Restyle { size: Some(to), ..Default::default() });
}

fn toggle(s: &mut App, bold: bool) {
    let Some(now) = style(s) else { return };
    change(s, if bold { Restyle { bold: Some(!now.bold), ..Default::default() } } else { Restyle { italic: Some(!now.italic), ..Default::default() } });
}

fn fonts_menu(s: &mut App) {
    let (Some((page, _)), Some(now)) = (place(s), style(s)) else { return };
    let family = annots::plain_family(now.font);
    let (rows, fonts) = markup::font_rows(s, Some(page), &family, Rows::new());
    crate::own_menu::open(s, t::markup_text_font(), rows.done(), At::Under("text-font".into()), move |s, picked, _| {
        if let Some(f) = picked.strip_prefix("font-").and_then(|i| i.parse::<usize>().ok()).and_then(|i| fonts.get(i)) {
            let font = f.clone().unwrap_or(FontSpec::Standard(reader_ops::edit::StandardFont::Helvetica));
            change(s, Restyle { font: Some(font), ..Default::default() });
        }
    });
}

fn sizes_menu(s: &mut App) {
    let Some(now) = style(s) else { return };
    let rows = SIZES.iter().fold(Rows::new(), |r, v| r.item(Item::new(format!("size-{v}"), markup::format_size(*v)).checked((*v - now.size).abs() < 0.05)));
    crate::own_menu::open(s, t::markup_text_size(), rows.done(), At::Under("text-size".into()), |s, picked, _| {
        if let Some(v) = picked.strip_prefix("size-").and_then(|v| v.parse::<f64>().ok()) {
            change(s, Restyle { size: Some(v), ..Default::default() });
        }
    });
}

fn colours_menu(s: &mut App) {
    let now = style(s).and_then(|t| t.color);
    let same = |i: usize| now.is_some_and(|c| markup::ink_rgb(i).iter().zip(c).all(|(a, b)| (a - b).abs() < 0.03));
    // Black first: it's what text goes back to.
    let rows = (0..markup::COLORS.len()).rev().fold(Rows::new(), |r, i| r.item(Item::new(format!("colour-{i}"), markup::COLORS[i].0.text()).swatch(markup::color(i, false)).checked(same(i))));
    crate::own_menu::open(s, t::colour(), rows.done(), At::Under("text-colour".into()), |s, picked, _| {
        if let Some(i) = picked.strip_prefix("colour-").and_then(|i| i.parse::<usize>().ok()) {
            change(s, Restyle { color: Some(markup::ink_rgb(i)), ..Default::default() });
        }
    });
}

/// The bar over page `i`'s picked or open text, among the pages so it scrolls with them, of one size
/// whatever the zoom: above the text, else under it, else at the view's top or foot.
pub fn pill(s: &App, v: &crate::tab::View, i: usize, k: &Kit) -> Option<El> {
    let (_, rect) = place(s).filter(|p| p.0 == i)?;
    if elements::grabbing(s) {
        return None;
    }
    let now = style(s)?;
    let z = v.layout.zoom;
    let page = v.layout.page_rect(i);
    let [vw, vh] = s.viewport;
    let inset = crate::chrome::INSET;
    let (dx, dy) = (page.x0 - v.scroll[0], page.y0 - v.scroll[1]);
    let [x0, y0, x1, y1] = rect.map(|n| n as f32 * z);
    let r = [x0 + dx, y0 + dy, x1 + dx, y1 + dy];
    if r[3] < 0.0 || r[1] > vh || r[2] < 0.0 || r[0] > vw {
        return None;
    }
    let (top, foot) = (if s.search_open { crate::chrome::below_find(s) } else { inset }, vh - FOOT);
    let under = if text_edit::open_area(s).is_some() { NOTE } else { OFF };
    let y = if r[1] - OFF - HEIGHT >= top {
        r[1] - OFF - HEIGHT
    } else if r[3] + under + HEIGHT <= foot {
        r[3] + under
    } else {
        top
    };
    let x = r[0].min(vw - inset - WIDTH).max(inset);
    let ck = crate::chrome::capsule_kit(k.dark);
    let icon = |key: &'static str, glyph: &'static Icon, words: &'static str, f: fn(&mut App)| (IconButton::new(glyph).variant(IconButtonVariant::GhostMuted).control_size(ControlSize::Large).help(words).on_press(f), key);
    let done = |(b, key): (IconButton, &'static str)| b.build(ck).key(key).preserve_focus_on_press(true);
    let family = annots::text_box_font_label(annots::plain_family(now.font.clone()).as_ref());
    let menu = |key: &'static str, label: String, words: &'static str, w: f32, f: fn(&mut App)| {
        Button::new(label).variant(ButtonVariant::Ghost).control_size(ControlSize::Large).help(words).expanded(crate::own_menu::open_under(s, key)).on_press(f).build(ck).key(key).w(w).preserve_focus_on_press(true)
    };
    let colour = now.color.map_or(k.c.text_base, markup::srgb_color);
    let bar = rune::row()
        .key("text-format")
        .role("toolbar")
        .label(t::text_format())
        .absolute(x + v.scroll[0], y + v.scroll[1] - v.origin_y)
        .size(WIDTH, HEIGHT)
        .origin(0.0, 0.5)
        .live_scale(&v.unscale)
        .padding(PAD)
        .gap(GAP)
        .center_y()
        .radius(HEIGHT / 2.0)
        .fill(k.c.bg_base)
        .border(1.0, k.c.border_base)
        .cursor(rune::Cursor::Default)
        .hit()
        // Between its buttons a press is still the bar's, not the page's under it.
        .preserve_focus_on_press(true)
        .on_press(|_: &mut App| {})
        .child(menu("text-font", family, t::markup_text_font(), FONT_W, fonts_menu))
        .child(markup::strip_rule(k))
        .child(done(icon("text-smaller", &SMALLER, t::text_smaller(), |s| step(s, false))))
        .child(menu("text-size", markup::format_size(now.size), t::markup_text_size(), SIZE_W, sizes_menu))
        .child(done(icon("text-larger", &ic::PLUS, t::text_larger(), |s| step(s, true))))
        .child(markup::strip_rule(k))
        .child(done({ let (b, key) = icon("text-bold", &BOLD, t::text_bold(), |s| toggle(s, true)); (b.pressed(now.bold), key) }))
        .child(done({ let (b, key) = icon("text-italic", &ITALIC, t::text_italic(), |s| toggle(s, false)); (b.pressed(now.italic), key) }))
        .child(
            IconButton::from_el(markup::swatch(colour, 14.0, k))
                .variant(IconButtonVariant::GhostMuted)
                .control_size(ControlSize::Large)
                .help(t::colour())
                .expanded(crate::own_menu::open_under(s, "text-colour"))
                .on_press(colours_menu)
                .build(ck)
                .key("text-colour")
                .preserve_focus_on_press(true),
        );
    Some(k.elevate(bar, &k.elevation.floating))
}
