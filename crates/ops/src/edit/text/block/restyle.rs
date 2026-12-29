//! Text's type changed ([`restyle`]): its font, size, colour, bold and italic, a line's where it is,
//! a paragraph's set anew in its column so it still fits it.

use super::super::super::{annots, fonts, stamp::add_resource};
use super::*;

/// What [`restyle`] changes of text; what's none stays as it is.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Restyle {
    /// The family. Text that's bold or italic in its old one stays so in it.
    #[serde(default)]
    pub font: Option<fonts::FontSpec>,
    /// Points on the page.
    #[serde(default)]
    pub size: Option<f64>,
    /// RGB, `0.0..=1.0`.
    #[serde(default)]
    pub color: Option<[f64; 3]>,
    #[serde(default)]
    pub bold: Option<bool>,
    #[serde(default)]
    pub italic: Option<bool>,
}

/// A block's type before a [`Restyle`]: its runs, how much larger they're set, and where its first
/// line's baseline goes.
#[derive(Clone)]
pub(super) struct Was {
    pub(super) shows: Vec<Show>,
    pub(super) ratio: f64,
    pub(super) first: f64,
    /// Its text as it's set now, and the style of each byte of it.
    pub(super) text: String,
    pub(super) by: Vec<usize>,
}

/// A font by its name in the page's resources.
type NamedFont = (Vec<u8>, Ref);

/// A [`Restyle`] of a block worked out, its fonts on the page.
pub(super) struct Dress {
    ratio: f64,
    color: Option<[f64; 3]>,
    /// Each style changed, and the font it's set in now (its name on the page), where that changes.
    styles: Vec<(usize, Option<NamedFont>)>,
    /// The part of the block's text changed (bytes); all of it when none.
    range: Option<Range<usize>>,
    /// The block's text as it's set now, and each byte's place in what it was.
    text: String,
    from: Vec<usize>,
}

/// `text` with its joined letters (ﬁ) each its own: in another font they'd be one it may not have,
/// set in a third.
pub fn apart(text: &str) -> String {
    text.chars().fold(String::new(), |mut s, c| {
        match letters(c) {
            Some(l) => s.push_str(l),
            None => s.push(c),
        }
        s
    })
}

fn letters(c: char) -> Option<&'static str> {
    Some(match c {
        'ﬀ' => "ff",
        'ﬁ' => "fi",
        'ﬂ' => "fl",
        'ﬃ' => "ffi",
        'ﬄ' => "ffl",
        _ => return None,
    })
}

/// The font run `s` is set in with `change` made; none where it keeps its own.
fn face_for(d: &EditDoc, w: &Walk, faces: &HashMap<Vec<u8>, Face>, cache: &mut annots::EmbeddedFontCache, s: &Show, change: &Restyle) -> Option<fonts::FontSpec> {
    let face = faces.get(&s.font)?;
    let meta = face.font_file.as_ref().and_then(|f| cache.meta_for_obj(d, f));
    let now = face.sampled_style(meta.as_deref());
    let (bold, italic) = (change.bold.unwrap_or(now.bold), change.italic.unwrap_or(now.italic));
    if let Some(f) = &change.font {
        return Some(annots::styled_variant(f, bold, italic));
    }
    if (bold, italic) == (now.bold, now.italic) {
        return None;
    }
    let dict = w.fonts.get(&s.font).and_then(|e| d.resolve(e).as_dict().cloned());
    Some(annots::resolve_styled_font(d, dict.as_ref(), &face.name, chain::Style { bold, italic, ..now }, meta.as_deref()))
}

/// `face` added to the document for setting `chars`: none where it has none of them (what it lacks
/// is the font chain's to set, as in any edit).
fn write_face(d: &mut EditDoc, face: &fonts::FontSpec, chars: &str) -> Result<Option<Ref>> {
    if let fonts::FontSpec::Standard(f) = face {
        return Ok(Some(fonts::write_standard_font(d, *f)));
    }
    let mut setter = Setter::new(chars, &no_code, &no_width, None);
    setter.opentype = true;
    fonts::seed(&mut setter, face)?;
    let mut chars: Vec<char> = chars.chars().collect();
    chars.sort_unstable();
    chars.dedup();
    // One at a time: each character its own glyph, no ligature. (Scripts whose letters change
    // shape beside each other need shaping together, which the chain does.)
    for c in chars.into_iter().filter(|&c| !c.is_control() && !matches!(c as u32, 0x0590..=0x1cff | 0xa800..=0xabff | 0xfb1d..=0xfdff | 0xfe70..=0xfefe)) {
        if setter.can(c) && setter.face_of(c) == Some(0) {
            setter.line(c.encode_utf8(&mut [0; 4])).map_err(|c| fonts::unreadable(face, c))?;
        }
    }
    Ok(setter.fonts(d).into_iter().next().map(|f| f.1))
}

fn check_size(size: Option<f64>) -> Result<()> {
    if size.is_some_and(|v| !(v.is_finite() && (0.5..=2000.0).contains(&v))) {
        return Err(invalid("the font size must be between 0.5 and 2000 points"));
    }
    Ok(())
}

/// `change` of block `b` (the characters `range` of its text) worked out, and its fonts put on the
/// page.
pub(super) fn dress(d: &mut EditDoc, page: usize, b: &Block, range: Option<[usize; 2]>, change: &Restyle) -> Result<Dress> {
    check_size(change.size)?;
    if change.color.is_some_and(|c| c.iter().any(|v| !v.is_finite())) {
        return Err(invalid("text colour components must be finite"));
    }
    let (pid, ratio, range, plan, set, from) = {
        let cache = FontCache::new();
        let mut faces = HashMap::new();
        let w = walk(d, page, &cache, &mut faces)?;
        let p = Prep::new(d, page, &w, b)?;
        let text = &p.old_text;
        let byte = |n: usize| text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
        // (Size is the whole paragraph's: its lines are evenly spaced.)
        let range = range.map(|[a, b]| byte(a)..byte(b)).filter(|r| change.size.is_none() && *r != (0..text.len()));
        if range.as_ref().is_some_and(|r| r.is_empty()) {
            return Err(invalid("There's no text there to change."));
        }
        if change.color.is_some() && p.shows.iter().any(|s| s.fill_ops.operations().is_none()) {
            return Err(invalid("This text's fill colour space can't be changed safely."));
        }
        let within = range.clone().unwrap_or(0..text.len());
        let mut embedded = annots::EmbeddedFontCache::default();
        let mut plan = Vec::new();
        for (k, style) in p.styles.iter().enumerate() {
            let chars: String = text.char_indices().filter(|(i, _)| within.contains(i) && p.by_old[*i] == k).map(|(_, c)| c).collect();
            if chars.is_empty() && (range.is_some() || k > 0) {
                continue;
            }
            // (And what a line may end or part its words with.)
            let chars = apart(&chars.replace(SOFT, "")) + " -";
            plan.push((k, face_for(d, &w, &faces, &mut embedded, &p.shows[style.show], change), chars));
        }
        let (mut set, mut from) = (String::new(), Vec::new());
        for (i, c) in text.char_indices() {
            let new = within.contains(&i) && plan.iter().any(|(k, face, _)| *k == p.by_old[i] && face.is_some());
            match letters(c).filter(|_| new) {
                Some(l) => set.push_str(l),
                None => set.push(c),
            }
            from.resize(set.len(), i);
        }
        (w.pid, change.size.map_or(1.0, |v| v / p.slot().page_size), range, plan, set, from)
    };
    if !(ratio.is_finite() && ratio > 0.0) {
        return Err(invalid("that text has no size to set the new font at"));
    }
    let mut pd = d.get_dict(pid).ok_or_else(|| invalid("page object missing"))?;
    let mut styles = Vec::new();
    for (k, face, chars) in plan {
        let font = match face {
            Some(f) => write_face(d, &f, &chars)?.map(|r| (add_resource(d, pid, &mut pd, b"Font", "RdrF", r).into_bytes(), r)),
            None => None,
        };
        styles.push((k, font));
    }
    d.set(pid, Obj::Dict(pd));
    Ok(Dress { ratio, color: change.color, styles, range, text: set, from })
}

impl Prep {
    /// The block with its type changed as `dress` says: every line set anew.
    pub(super) fn wear(&mut self, d: &EditDoc, dress: &Dress) {
        let r = dress.ratio;
        let resized = (r - 1.0).abs() > 1e-6;
        // Grown from its top, where its capitals are, not from its first baseline.
        let first = self.old[0].baseline + 0.72 * self.slot().page_size * (r - 1.0);
        self.was = Some(Box::new(Was { shows: self.shows.clone(), ratio: r, first, text: dress.text.clone(), by: Vec::new() }));
        self.anew = true;
        if resized {
            for s in &mut self.shows {
                s.size *= r;
                s.page_size *= r;
            }
            self.leading *= r;
            self.gaps.iter_mut().flatten().for_each(|g| *g *= r);
            self.pool.clear();
            self.at_old.clear();
        }
        let mut now: HashMap<usize, usize> = HashMap::new();
        for (k, font) in &dress.styles {
            let mut style = self.styles[*k].clone();
            let mut show = self.shows[style.show].clone();
            if let Some((name, r)) = font {
                (show.font, show.start_font, show.end_font) = (name.clone(), name.clone(), name.clone());
                show.extra_fonts.clear();
                (style.font, style.entry, style.dict) = (name.clone(), Obj::Ref(*r), d.get_dict(*r));
            }
            if let Some(c) = dress.color {
                let c = c.map(|v| v.clamp(0.0, 1.0));
                let op = Operation::new("rg", c.map(super::super::super::real).to_vec());
                show.color = c.map(|v| v as f32);
                show.fill_op = Some(op.clone());
                show.fill_ops = ColorOps::Device(op);
            }
            style.show = self.shows.len();
            self.shows.push(show);
            if dress.range.is_some() {
                now.insert(*k, self.styles.len());
                self.styles.push(style);
            } else {
                self.styles[*k] = style;
            }
        }
        // Its words as they were drawn are used again only where their type is as it was.
        match &dress.range {
            Some(r) => {
                for i in r.clone() {
                    self.by_old[i] = now.get(&self.by_old[i]).copied().unwrap_or(self.by_old[i]);
                }
                self.at_old.retain(|&at, w| at + w.0.iter().map(|p| p.1.ch.len()).sum::<usize>() <= r.start || at >= r.end);
            }
            None => {
                self.pool.clear();
                self.at_old.clear();
            }
        }
        if let Some(was) = &mut self.was {
            was.by = dress.from.iter().map(|&i| self.by_old[i]).collect();
        }
    }
}

/// Text `target` of page `page` with its type changed as `change` says, checked as any edit is: a
/// run where it is, on its baseline, the text after it on its line moved along; a paragraph in its
/// column, its lines broken anew and as far apart for their size as they were, `grow` as it takes
/// more room ([`Grow::Fit`] isn't for this). In a paragraph, `range` (characters of [`block_text`],
/// from and to) changes part of it, but its size, which is all of it's. Text edited a line at a time
/// changes line by line. Its box now, its lines' boxes and how it was set.
pub fn restyle(d: &mut EditDoc, page: usize, target: &TextTarget, range: Option<[usize; 2]>, change: &Restyle, grow: Grow) -> Result<([f64; 4], Vec<[f64; 4]>, Setting)> {
    if matches!(grow, Grow::Fit(_)) {
        return Err(invalid("Text given a size isn't set smaller to fit."));
    }
    let before = d.clone();
    let done = match target {
        TextTarget::Run(index) => restyle_rows(d, page, &[vec![*index]], change),
        TextTarget::Block(lines) => match gate(d, page, lines) {
            Ok(b) => restyle_block(d, &before, page, lines, &b, range, change, grow),
            Err(_) => restyle_lines(d, page, lines, change),
        },
    };
    let (lines, setting) = done.inspect_err(|_| *d = before)?;
    Ok((around(&lines), lines, setting))
}

fn around(boxes: &[[f64; 4]]) -> [f64; 4] {
    boxes.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |r, l| [r[0].min(l[0]), r[1].min(l[1]), r[2].max(l[2]), r[3].max(l[3])])
}

#[allow(clippy::too_many_arguments)]
fn restyle_block(d: &mut EditDoc, before: &EditDoc, page: usize, lines: &[[f64; 4]], b: &Block, range: Option<[usize; 2]>, change: &Restyle, grow: Grow) -> Result<(Vec<[f64; 4]>, Setting)> {
    let dress = dress(d, page, b, range, change)?;
    let done = edit_block_width(d, page, lines, &dress.text, Search::Full, grow, None, Some(&dress))?;
    check_block(before, d, page, &done)?;
    let mut setting = done.setting;
    if done.gap >= done.leading - 0.01 && close_up(&mut d.clone(), page, &done.now, done.gap, done.leading).is_ok() {
        setting.close_up = Some(CloseUp { lines: done.now, by: done.gap, leading: done.leading });
    }
    Ok((done.boxes, setting))
}

/// Lines of page `page`, each the runs of it that change, and what follows those on it moved along:
/// each piece as far from the one before it as it was for its size, but text a wide gap parts from
/// them (a column's, a tab's) only as far as it must. Each line's box of those changed, and how they
/// were set.
fn restyle_rows(d: &mut EditDoc, page: usize, lines: &[Vec<usize>], change: &Restyle) -> Result<(Vec<[f64; 4]>, Setting)> {
    let missing = || invalid("there's no such text on the page");
    let before = d.clone();
    let found = runs(d, page)?;
    let changed: std::collections::BTreeSet<usize> = lines.iter().flatten().copied().collect();
    // What each is set in, all worked out on the page as it is.
    let plan: Vec<(usize, String, Option<fonts::FontSpec>)> = {
        let cache = FontCache::new();
        let mut faces = HashMap::new();
        let w = walk_runs(&before, page, &cache, &mut faces)?;
        let mut embedded = annots::EmbeddedFontCache::default();
        let mut plan = Vec::new();
        for &i in &changed {
            let s = w.shows.get(i).ok_or_else(missing)?;
            let face = face_for(&before, &w, &faces, &mut embedded, s, change);
            let text: String = s.pieces.iter().map(|p| p.ch.as_str()).collect();
            plan.push((i, if face.is_some() { apart(&text) } else { text }, face));
        }
        plan
    };
    let mut setting = Setting::default();
    let mut touched = Vec::new();
    for (i, text, face) in &plan {
        let (s, reads) = edit_in_with(d, page, *i, text, face.as_ref(), change.size, change.color)?;
        touched.push((*i, reads));
        for f in s.fallbacks {
            for c in f.chars {
                add_fallback(&mut setting.fallbacks, f.font.clone(), f.kind, c);
            }
        }
    }
    let now: HashMap<usize, [f64; 4]> = runs(d, page)?.iter().map(|r| (r.index, r.rect)).collect();
    let mut by: std::collections::BTreeMap<usize, f64> = std::collections::BTreeMap::new();
    let mut boxes = Vec::new();
    for of in lines {
        let first = of.iter().filter_map(|&i| found.iter().find(|r| r.index == i)).min_by(|a, b| a.rect[0].total_cmp(&b.rect[0])).ok_or_else(missing)?;
        let ratio = change.size.map_or(1.0, |v| v / first.size);
        let (mut on, mut was, mut end): (Vec<[f64; 4]>, Option<[f64; 4]>, f64) = (Vec::new(), None, 0.0);
        for r in row_from(&found, first) {
            let of_it = of.contains(&r.index);
            let to = match was.map(|w| r.rect[0] - w[2]) {
                None => r.rect[0],
                Some(g) if g > 1.5 * first.size => r.rect[0].max(end + 0.3 * first.size * ratio),
                Some(g) => end + if of_it { g * ratio } else { g },
            };
            let mut rect = *now.get(&r.index).ok_or_else(missing)?;
            if (to - rect[0]).abs() > 0.05 && was.is_some() {
                let dx = to - rect[0];
                by.entry(r.index).or_insert(dx);
                rect = shifted(rect, [dx, 0.0]);
            }
            if of_it {
                on.push(rect);
            }
            (was, end) = (Some(r.rect), rect[2]);
        }
        boxes.push(around(&on));
    }
    if !by.is_empty() {
        let (content, pid, edits) = {
            let cache = FontCache::new();
            let mut faces = HashMap::new();
            let w = walk_runs(d, page, &cache, &mut faces)?;
            let mut edits = Vec::new();
            for (&i, &dx) in &by {
                edits.extend(move_edits(&w, &[w.shows.get(i).ok_or_else(missing)?], [dx, 0.0])?);
            }
            edits.sort_by_key(|(r, _)| (r.start, r.end));
            ((w.content, w.spans, w.parts), w.pid, edits)
        };
        write_set(d, content, pid, vec![], edits)?;
        touched.extend(by.keys().filter(|i| !changed.contains(i)).map(|&i| (i, true)));
    }
    check_runs(&before, d, page, &touched)?;
    Ok((boxes, setting))
}

/// Run `first` and what follows it on its line, left to right.
fn row_from<'a>(found: &'a [Run], first: &'a Run) -> Vec<&'a Run> {
    // (Text turned on its side has no line to move along here: it's changed where it is.)
    let level = first.rect[3] - first.rect[1] < 2.0 * first.size;
    let middle = |r: &[f64; 4]| (r[1] + r[3]) / 2.0;
    let mut row: Vec<&Run> = found.iter().filter(|r| level && r.visible && r.blocked.is_none() && r.rect[0] >= first.rect[0] - 0.01 && (middle(&r.rect) - middle(&first.rect)).abs() < 0.3 * first.size).collect();
    if !row.iter().any(|r| r.index == first.index) {
        row = vec![first];
    }
    row.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
    row
}

/// Text that isn't set as a paragraph (a heading, an address): each line by itself.
fn restyle_lines(d: &mut EditDoc, page: usize, lines: &[[f64; 4]], change: &Restyle) -> Result<(Vec<[f64; 4]>, Setting)> {
    let found = runs(d, page)?;
    let mut taken = HashSet::new();
    let of: Vec<Vec<usize>> = lines
        .iter()
        .map(|l| {
            let inside = |r: &Run| {
                let m = [(r.rect[0] + r.rect[2]) / 2.0, (r.rect[1] + r.rect[3]) / 2.0];
                r.visible && m[0] >= l[0] - 1.0 && m[0] <= l[2] + 1.0 && m[1] >= l[1] && m[1] <= l[3]
            };
            found.iter().filter(|r| inside(r) && taken.insert(r.index)).map(|r| r.index).collect::<Vec<_>>()
        })
        .filter(|l| !l.is_empty())
        .collect();
    if of.is_empty() {
        return Err(invalid("there's no such block of text on the page"));
    }
    restyle_rows(d, page, &of, change)
}
