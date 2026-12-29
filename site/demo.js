// The home page's live demo (the app's tools on a sample page) and its phone screens. Nothing here is
// sent or kept: it all happens in the page and goes with it.
(function () {
  var pages = [].slice.call(document.querySelectorAll('.demo__page'));
  if (!pages.length) return;
  // The document in front, its ink, its signature box and what can be undone in it.
  var page = pages[0], ink, box, done;
  var $ = function (id) { return document.getElementById(id); };
  var calm = matchMedia('(prefers-reduced-motion: reduce)');
  var hint = $('demo-hint'), undo = $('demo-undo');
  var tools = [].slice.call(document.querySelectorAll('.demo__tools [data-tool]'));
  pages.forEach(function (p) { p.done = []; });
  var tool = 'highlight';

  function did(back) { done.push(back); undo.disabled = false; }
  undo.addEventListener('click', function () {
    var back = done.pop();
    if (back) back();
    undo.disabled = !done.length;
  });

  // Each word its own element, so a drag marks whole words. A word keeps its look and its marks.
  function words(el) {
    var parts = [], like = null, walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) {
      var own = walk.currentNode.parentElement.closest('.w');
      if (own) like = own;
      walk.currentNode.data.split(/([ \n\t\u00a0]+)/).forEach(function (text) {
        if (text) parts.push({ text: text, like: own || like });
      });
    }
    el.textContent = '';
    parts.forEach(function (part) {
      if (/^[ \n\t\u00a0]+$/.test(part.text)) return el.append(' ');
      var w = part.like ? part.like.cloneNode(false) : document.createElement('span');
      w.classList.add('w');
      w.textContent = part.text;
      el.append(w);
    });
  }
  var texts = [].slice.call(document.querySelectorAll('.demo__page [data-text]'));
  texts.forEach(words);

  function pick(t) {
    tool = t;
    pages.forEach(function (p) { p.dataset.tool = t; });
    tools.forEach(function (b) {
      var on = b.dataset.tool === t;
      b.setAttribute('aria-pressed', String(on));
      if (on) hint.textContent = b.dataset.hint;
    });
    texts.forEach(function (el) {
      if (t === 'edit') el.contentEditable = 'true';
      else el.removeAttribute('contenteditable');
    });
    typing();
  }
  tools.forEach(function (b) { b.addEventListener('click', function () { pick(b.dataset.tool); }); });

  // Highlight and Redact. What's redacted leaves the page, as in the app: only its width stays.
  function mark(list, kind) {
    list = list.filter(function (w) { return !w.classList.contains('gone') && !(kind === 'hi' && w.classList.contains('hi')); });
    if (!list.length) return;
    // By place, not by element: an edit since then, taken back, leaves the same words in new elements.
    var at = [].slice.call(page.querySelectorAll('.w'));
    var was = list.map(function (w) { return { i: at.indexOf(w), text: w.textContent, cls: w.className }; });
    list.forEach(function (w) {
      w.classList.add(kind);
      if (kind === 'gone') w.textContent = '\u2007'.repeat(Math.max(2, w.textContent.length));
    });
    did(function () {
      var now = page.querySelectorAll('.w');
      was.forEach(function (o) { now[o.i].className = o.cls; now[o.i].textContent = o.text; });
    });
  }
  function wordAt(e) {
    var el = document.elementFromPoint(e.clientX, e.clientY);
    return el && el.classList.contains('w') && page.contains(el) ? el : null;
  }

  // Ink, in the page's own points.
  function point(e) {
    var r = page.getBoundingClientRect(), z = r.width / page.offsetWidth;
    return [(e.clientX - r.left) / z, (e.clientY - r.top) / z];
  }
  function path(cls) {
    var p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    if (cls) p.setAttribute('class', cls);
    ink.append(p);
    did(function () { p.remove(); });
    return p;
  }

  function note(x, y, words) {
    var n = document.createElement('div');
    n.className = 'demo__note';
    n.style.left = Math.min(x, page.clientWidth - 185) + 'px';
    n.style.top = y + 'px';
    var t = document.createElement('textarea');
    t.setAttribute('aria-label', 'Note');
    t.placeholder = 'Write a note';
    t.value = words || '';
    n.append(document.createElement('i'), t);
    page.append(n);
    did(function () { n.remove(); });
    if (!words) t.focus({ preventScroll: true });
  }

  var from = null, over = null, line = null, d = '';
  function down(e) {
    if (e.button || e.target.closest('.demo__note')) return;
    if (tool === 'highlight' || tool === 'redact') {
      from = over = wordAt(e);
      if (from) { page.setPointerCapture(e.pointerId); e.preventDefault(); }
    } else if (tool === 'draw' || (tool === 'sign' && box.contains(e.target))) {
      page.setPointerCapture(e.pointerId);
      var p = point(e);
      d = 'M' + p + 'l.1 0';
      line = path(tool === 'sign' ? 'sig' : '');
      line.setAttribute('d', d);
      e.preventDefault();
    } else if (tool === 'note') {
      e.preventDefault();
      var at = point(e);
      note(at[0], at[1]);
    }
  }
  function between(a, b) {
    var all = [].slice.call(page.querySelectorAll('.w'));
    var i = all.indexOf(a), j = all.indexOf(b);
    return all.slice(Math.min(i, j), Math.max(i, j) + 1);
  }
  function move(e) {
    if (line) {
      var p = point(e);
      if (tool === 'sign') {
        // A signature stays in its box.
        p[0] = Math.min(Math.max(p[0], box.offsetLeft + 4), box.offsetLeft + box.offsetWidth - 4);
        p[1] = Math.min(Math.max(p[1], box.offsetTop + 4), box.offsetTop + box.offsetHeight - 4);
      }
      d += 'L' + p[0].toFixed(1) + ' ' + p[1].toFixed(1);
      line.setAttribute('d', d);
    } else if (from) {
      over = wordAt(e) || over;
      var on = between(from, over);
      page.querySelectorAll('.w.live').forEach(function (w) { w.classList.remove('live', 'hi'); });
      on.forEach(function (w) { if (!w.classList.contains('hi') && !w.classList.contains('gone')) w.classList.add('live', 'hi'); });
    }
  }
  function end(e) {
    page.querySelectorAll('.w.live').forEach(function (w) { w.classList.remove('live', 'hi'); });
    if (from && e.type === 'pointerup') mark(between(from, over), tool === 'redact' ? 'gone' : 'hi');
    from = over = line = null;
  }
  pages.forEach(function (p) {
    p.addEventListener('pointerdown', down);
    p.addEventListener('pointermove', move);
    p.addEventListener('pointerup', end);
    p.addEventListener('pointercancel', end);
  });

  // Edit: the text in hand (page.text), what's selected in it (page.sel, in characters), and its look.
  var bar = $('demo-type'), font = $('demo-font');
  function snap(el) { return [].slice.call(el.childNodes).map(function (n) { return n.cloneNode(true); }); }
  function put(el, before) {
    did(function () {
      el.replaceChildren.apply(el, before);
      if (el.was) el.was = snap(el);
      typing();
    });
  }
  function commit(el) {
    var before = el.was;
    if (!before || el.textContent === before.map(function (n) { return n.textContent; }).join('')) return;
    words(el);
    put(el, before);
    el.was = snap(el);
  }
  // The words the bar changes: the ones selected, or the whole text.
  function chosen() {
    var el = page.text, sel = page.sel, at = 0, all = [], some = [];
    if (!el) return all;
    [].forEach.call(el.childNodes, function (n) {
      var end = at + n.textContent.length;
      if (n.nodeType === 1 && n.classList.contains('w') && !n.classList.contains('gone')) {
        all.push(n);
        if (sel && sel[0] < sel[1] && sel[0] < end && sel[1] > at) some.push(n);
      }
      at = end;
    });
    return some.length ? some : all;
  }
  function look(w) {
    var c = getComputedStyle(w);
    return { size: Math.round(parseFloat(c.fontSize)), bold: +c.fontWeight >= 600, italic: c.fontStyle === 'italic', ink: c.color };
  }
  function typing() {
    if (tool === 'edit' && !page.text) page.text = page.querySelector('.demo__title');
    bar.hidden = tool !== 'edit';
    texts.forEach(function (el) { el.classList.toggle('on', el === page.text); });
    var w = chosen()[0];
    if (bar.hidden || !w) return;
    var now = look(w);
    $('demo-size').textContent = now.size;
    font.value = '';
    [].forEach.call(font.options, function (o, i) { if (w.dataset.font === o.text) font.selectedIndex = i; });
    bar.querySelectorAll('[data-style]').forEach(function (b) { b.setAttribute('aria-pressed', String(now[b.dataset.style])); });
    bar.querySelectorAll('[data-ink]').forEach(function (b) { b.setAttribute('aria-pressed', String(getComputedStyle(b).color === now.ink)); });
  }
  function select(el, sel) {
    var r = document.createRange(), at = 0, walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT), n;
    r.selectNodeContents(el);
    r.collapse(false);
    var open = false;
    while ((n = walk.nextNode())) {
      if (!open && sel[0] <= at + n.length) { r.setStart(n, sel[0] - at); open = true; }
      if (sel[1] <= at + n.length) { r.setEnd(n, sel[1] - at); break; }
      at += n.length;
    }
    getSelection().removeAllRanges();
    getSelection().addRange(r);
  }
  // One change to the look, taken back on its own. Typing goes on where it was.
  function dress(change) {
    var el = page.text, sel = page.sel;
    if (!el) return;
    commit(el);
    var before = snap(el), list = chosen();
    if (!list.length) return;
    var first = look(list[0]);
    list.forEach(function (w) { change(w, look(w), first); });
    put(el, before);
    if (document.activeElement === el) {
      el.was = snap(el);
      if (sel) select(el, sel);
    }
    page.sel = sel;
    typing();
  }
  function style(name) {
    dress(function (w, own, first) {
      if (name === 'bold') w.style.fontWeight = first.bold ? 400 : 700;
      else w.style.fontStyle = first.italic ? 'normal' : 'italic';
    });
  }
  // The bar's buttons leave the selection alone.
  bar.addEventListener('pointerdown', function (e) { if (e.target.closest('button')) e.preventDefault(); });
  bar.addEventListener('mousedown', function (e) { if (e.target.closest('button')) e.preventDefault(); });
  bar.addEventListener('click', function (e) {
    var b = e.target.closest('button');
    if (!b) return;
    if (b.dataset.style) style(b.dataset.style);
    else if (b.dataset.ink) dress(function (w) { w.style.color = b.dataset.ink; });
    else dress(function (w, own) { w.style.fontSize = Math.min(60, Math.max(8, own.size + +b.dataset.size)) + 'px'; });
  });
  font.addEventListener('change', function () {
    var to = font.options[font.selectedIndex];
    dress(function (w) { w.style.fontFamily = to.value; w.dataset.font = to.value ? to.text : ''; });
  });
  document.addEventListener('selectionchange', function () {
    var el = page.text, s = getSelection();
    if (!el || document.activeElement !== el || !s.rangeCount || !el.contains(s.anchorNode) || !el.contains(s.focusNode)) return;
    var r = s.getRangeAt(0), b = document.createRange();
    b.selectNodeContents(el);
    b.setEnd(r.startContainer, r.startOffset);
    var from = b.toString().length;
    page.sel = [from, from + r.toString().length];
    typing();
  });
  texts.forEach(function (el) {
    el.addEventListener('focus', function () {
      if (page.text !== el) page.sel = null;
      page.text = el;
      el.was = snap(el);
      typing();
    });
    el.addEventListener('blur', function () { commit(el); el.was = null; typing(); });
    el.addEventListener('paste', function (e) {
      e.preventDefault();
      document.execCommand('insertText', false, (e.clipboardData || { getData: function () { return ''; } }).getData('text/plain').replace(/\s+/g, ' '));
    });
    el.addEventListener('keydown', function (e) {
      if (!el.isContentEditable) return;
      var key = e.key.toLowerCase();
      if (key === 'enter' || key === 'escape') { e.preventDefault(); el.blur(); }
      else if ((e.metaKey || e.ctrlKey) && 'biu'.indexOf(key) >= 0 && key.length === 1) {
        e.preventDefault();
        if (key !== 'u') style(key === 'b' ? 'bold' : 'italic');
      }
    });
  });

  // Show me: the tool in hand, used once.
  $('demo-show').addEventListener('click', function () {
    var example = page.querySelector('[data-example]'), secret = page.querySelector('[data-secret]');
    var list = function (el, a, b) { return [].slice.call(el.querySelectorAll('.w')).slice(a, b); };
    var lab = page.id === 'doc-lab';
    if (tool === 'highlight') mark(lab ? list(example, 6, 15) : list(example, 14, 18), 'hi');
    else if (tool === 'redact') mark(lab ? list(secret, 6, 8) : list(secret, 7, 9), 'gone');
    else if (tool === 'edit') {
      var t = page.querySelector('.demo__title');
      t.focus({ preventScroll: true });
      t.textContent = page.id === 'doc-lab' ? 'Lab 4: Amplifiers' : 'Camera loan form';
      t.blur();
      page.sel = null;
      dress(function (w) { w.style.color = '#b5610f'; w.style.fontStyle = 'italic'; });
    } else if (tool === 'note') note(page.clientWidth * .62, page.querySelector('h4').offsetTop + 6, 'Ask about this in class.');
    else {
      var sign = tool === 'sign';
      var p = path((sign ? 'sig' : '') + ' self');
      p.setAttribute('pathLength', '1');
      if (sign) {
        var x = box.offsetLeft + 26, y = box.offsetTop + 54;
        p.setAttribute('d', 'M' + x + ' ' + y + 'c8-34 26-52 30-34s-22 44-30 42 26-22 44-26-6 24 8 22 14-20 26-20-8 22 6 20 12-16 24-18-4 18 10 16 20-10 44-14');
      } else {
        var r = example.offsetTop + example.offsetHeight, w = Math.min(230, page.clientWidth * .5);
        p.setAttribute('d', 'M' + (example.offsetLeft + 4) + ' ' + (r + 4) + 'c' + w * .3 + '-7 ' + w * .6 + ' 7 ' + w + '-2');
      }
    }
  });

  // The window: its documents' tabs, the home screen behind +, the sidebar and the zoom.
  var docs = [].slice.call(document.querySelectorAll('[data-doc]'));
  function front(id) {
    var home = !id;
    $('demo-home').hidden = !home;
    $('demo-bar').hidden = $('demo-body').hidden = home;
    $('demo-new').setAttribute('aria-pressed', String(home));
    docs.forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.doc === id)); });
    if (home) return;
    pages.forEach(function (p) { p.hidden = p.id !== id; });
    page = $(id);
    ink = page.querySelector('.demo__ink');
    box = page.querySelector('.demo__sign');
    done = page.done;
    typing();
    undo.disabled = !done.length;
  }
  docs.forEach(function (b) { b.addEventListener('click', function () { front(b.dataset.doc); }); });
  $('demo-new').addEventListener('click', function () { front(''); });
  [].forEach.call(document.querySelectorAll('[data-start]'), function (b) {
    b.addEventListener('click', function () {
      front(b.dataset.start === 'sign' ? 'doc-form' : 'doc-lab');
      if (b.dataset.start) pick(b.dataset.start);
    });
  });
  $('demo-side').addEventListener('click', function () {
    var on = $('demo-body').dataset.side === 'off';
    $('demo-body').dataset.side = on ? '' : 'off';
    this.setAttribute('aria-pressed', String(on));
  });
  var zoom = 100;
  function scale(by) {
    zoom = Math.min(150, Math.max(70, zoom + by));
    pages.forEach(function (p) { p.style.zoom = zoom / 100; });
    $('demo-zoom').textContent = zoom + '%';
    $('demo-out').disabled = zoom === 70;
    $('demo-in').disabled = zoom === 150;
  }
  $('demo-in').addEventListener('click', function () { scale(10); });
  $('demo-out').addEventListener('click', function () { scale(-10); });
  front('doc-lab');
  pick('highlight');

  // The phone's screens: swiped, stepped, or turning by themselves until someone takes over.
  var track = $('phone-track');
  if (!track) return;
  var steps = [].slice.call(document.querySelectorAll('[data-slide]'));
  var play = $('phone-play'), at = 0, timer = 0, seen = false, playing = !calm.matches;
  function show(i, by) {
    at = (i + steps.length) % steps.length;
    steps.forEach(function (b, n) { if (n === at) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current'); });
    if (by !== 'swipe') track.scrollTo({ left: at * track.clientWidth, behavior: calm.matches ? 'auto' : 'smooth' });
  }
  function run() {
    clearInterval(timer);
    if (playing && seen) timer = setInterval(function () { show(at + 1); }, 3800);
    play.textContent = playing ? 'Pause' : 'Play';
    play.setAttribute('aria-pressed', String(playing));
  }
  function take(i) { playing = false; run(); show(i); }
  steps.forEach(function (b) { b.addEventListener('click', function () { take(+b.dataset.slide); }); });
  $('phone-prev').addEventListener('click', function () { take(at - 1); });
  $('phone-next').addEventListener('click', function () { take(at + 1); });
  play.addEventListener('click', function () { playing = !playing; run(); });
  track.addEventListener('pointerdown', function () { playing = false; run(); });
  track.addEventListener('keydown', function (e) {
    if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') { e.preventDefault(); take(at + (e.key === 'ArrowRight' ? 1 : -1)); }
  });
  var settle = 0;
  track.addEventListener('scroll', function () {
    clearTimeout(settle);
    settle = setTimeout(function () {
      var i = Math.round(track.scrollLeft / track.clientWidth);
      if (i !== at && !playing) show(i, 'swipe');
    }, 120);
  }, { passive: true });
  addEventListener('resize', function () { track.scrollTo({ left: at * track.clientWidth }); });
  // Only while it's on screen.
  new IntersectionObserver(function (e) { seen = e[0].isIntersecting; run(); }, { threshold: .35 }).observe(track);
})();
