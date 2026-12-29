// The home page's live demo (the app's tools on a sample page) and its phone screens. Nothing here is
// sent or kept: it all happens in the page and goes with it.
(function () {
  var page = document.getElementById('demo-page');
  if (!page) return;
  var $ = function (id) { return document.getElementById(id); };
  var calm = matchMedia('(prefers-reduced-motion: reduce)');
  var ink = $('demo-ink'), box = $('demo-sign'), hint = $('demo-hint'), undo = $('demo-undo');
  var tools = [].slice.call(document.querySelectorAll('.demo__bar [data-tool]'));
  var done = [];
  var tool = 'highlight';

  function did(back) { done.push(back); undo.disabled = false; }
  undo.addEventListener('click', function () {
    var back = done.pop();
    if (back) back();
    undo.disabled = !done.length;
  });

  // Each word its own element, so a drag marks whole words.
  function words(el) {
    var text = el.textContent;
    el.textContent = '';
    text.split(/(\s+)/).forEach(function (part) {
      if (!part) return;
      if (/^\s+$/.test(part)) return el.append(' ');
      var w = document.createElement('span');
      w.className = 'w';
      w.textContent = part;
      el.append(w);
    });
  }
  var texts = [].slice.call(page.querySelectorAll('[data-text]'));
  texts.forEach(words);

  function pick(t) {
    tool = t;
    page.dataset.tool = t;
    tools.forEach(function (b) {
      var on = b.dataset.tool === t;
      b.setAttribute('aria-pressed', String(on));
      if (on) hint.textContent = b.dataset.hint;
    });
    texts.forEach(function (el) {
      if (t === 'edit') el.contentEditable = 'true';
      else el.removeAttribute('contenteditable');
    });
  }
  tools.forEach(function (b) { b.addEventListener('click', function () { pick(b.dataset.tool); }); });

  // Highlight and Redact. What's redacted leaves the page, as in the app: only its width stays.
  function mark(list, kind) {
    list = list.filter(function (w) { return !w.classList.contains('gone') && !(kind === 'hi' && w.classList.contains('hi')); });
    if (!list.length) return;
    var was = list.map(function (w) { return { w: w, text: w.textContent, cls: w.className }; });
    list.forEach(function (w) {
      w.classList.add(kind);
      if (kind === 'gone') w.textContent = '\u2007'.repeat(Math.max(2, w.textContent.length));
    });
    did(function () { was.forEach(function (o) { o.w.className = o.cls; o.w.textContent = o.text; }); });
  }
  function wordAt(e) {
    var el = document.elementFromPoint(e.clientX, e.clientY);
    return el && el.classList.contains('w') && page.contains(el) ? el : null;
  }

  // Ink, in the page's own points.
  function point(e) {
    var r = page.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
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
  page.addEventListener('pointerdown', function (e) {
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
  });
  function between(a, b) {
    var all = [].slice.call(page.querySelectorAll('.w'));
    var i = all.indexOf(a), j = all.indexOf(b);
    return all.slice(Math.min(i, j), Math.max(i, j) + 1);
  }
  page.addEventListener('pointermove', function (e) {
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
  });
  function end(e) {
    page.querySelectorAll('.w.live').forEach(function (w) { w.classList.remove('live', 'hi'); });
    if (from && e.type === 'pointerup') mark(between(from, over), tool === 'redact' ? 'gone' : 'hi');
    from = over = line = null;
  }
  page.addEventListener('pointerup', end);
  page.addEventListener('pointercancel', end);

  // Edit: plain text, taken back whole.
  texts.forEach(function (el) {
    var was;
    el.addEventListener('focus', function () { was = [].slice.call(el.childNodes).map(function (n) { return n.cloneNode(true); }); });
    el.addEventListener('blur', function () {
      if (!was) return;
      var before = was, old = before.map(function (n) { return n.textContent; }).join('');
      was = null;
      if (el.textContent === old) return;
      words(el);
      did(function () { el.replaceChildren.apply(el, before); });
    });
    el.addEventListener('paste', function (e) {
      e.preventDefault();
      document.execCommand('insertText', false, (e.clipboardData || { getData: function () { return ''; } }).getData('text/plain').replace(/\s+/g, ' '));
    });
    el.addEventListener('keydown', function (e) { if (el.isContentEditable && (e.key === 'Enter' || e.key === 'Escape')) { e.preventDefault(); el.blur(); } });
  });

  // Show me: the tool in hand, used once.
  $('demo-show').addEventListener('click', function () {
    var example = page.querySelector('[data-example]'), secret = page.querySelector('[data-secret]');
    var list = function (el, a, b) { return [].slice.call(el.querySelectorAll('.w')).slice(a, b); };
    if (tool === 'highlight') mark(list(example, 6, 15), 'hi');
    else if (tool === 'redact') mark(list(secret, 6, 8), 'gone');
    else if (tool === 'edit') {
      var t = page.querySelector('h2');
      t.focus({ preventScroll: true });
      t.textContent = 'Lab 4: Amplifiers';
      t.blur();
    } else if (tool === 'note') note(page.clientWidth * .62, page.querySelector('h3').offsetTop + 6, 'Ask about this in class.');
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
