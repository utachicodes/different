(function () {
  // Opens the tab for the visitor's platform (?platform=mac|win|linux|web overrides it) and picks
  // their architecture. Without this script the macOS tab shows and index.md lists every download.
  var ua = navigator.userAgent;
  var hint = navigator.userAgentData;
  var p = (hint && hint.platform) || navigator.platform || '';
  var mobile = /Android|iPhone|iPad|iPod/i.test(ua) || (hint && hint.mobile) || (/Mac/.test(p) && navigator.maxTouchPoints > 1);
  var tabs = document.querySelector('.tabs');
  var has = function (id) { return !!document.getElementById('tab-' + id); };
  var forced = new URLSearchParams(location.search).get('platform');
  var os = forced && has(forced) ? forced
    : mobile ? (has('web') ? 'web' : 'mac')
    : /Win/i.test(p) ? 'win' : /Mac/i.test(p) ? 'mac' : /Linux|X11|CrOS/i.test(p + ua) ? 'linux' : 'mac';
  var state = { arch: /arm|aarch64/i.test(ua) ? 'arm64' : 'x64', pkg: '-deb' };
  function all(sel) { return [].slice.call(document.querySelectorAll(sel)); }
  function render() {
    all('[data-arch]').forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.arch === state.arch)); });
    all('[data-pkg]').forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.pkg === state.pkg)); });
    all('a[data-tpl]').forEach(function (a) { a.href = a.dataset.tpl.replace('{arch}', state.arch).replace('{pkg}', state.pkg); });
  }
  function pick(id) {
    all('.tabs [role="tab"]').forEach(function (t) {
      var on = t.dataset.os === id;
      t.setAttribute('aria-selected', String(on));
      t.tabIndex = on ? 0 : -1;
      document.getElementById(t.getAttribute('aria-controls')).toggleAttribute('data-active', on);
    });
  }
  pick(os);
  render();
  tabs.addEventListener('click', function (e) {
    var t = e.target.closest('[role="tab"]');
    if (!t) return;
    pick(t.dataset.os);
  });
  tabs.addEventListener('keydown', function (e) {
    var list = all('.tabs [role="tab"]');
    var i = list.indexOf(document.activeElement);
    var d = e.key === 'ArrowRight' ? 1 : e.key === 'ArrowLeft' ? -1 : 0;
    if (i < 0 || !d) return;
    var next = list[(i + d + list.length) % list.length];
    pick(next.dataset.os);
    next.focus();
  });
  document.querySelector('.panels').addEventListener('click', function (e) {
    var b = e.target.closest('button');
    if (!b) return;
    if (b.dataset.arch) state.arch = b.dataset.arch;
    else if (b.dataset.pkg !== undefined) state.pkg = b.dataset.pkg;
    else if (b.classList.contains('copy') && navigator.clipboard) {
      navigator.clipboard.writeText(b.parentNode.querySelector('code').textContent).then(function () {
        b.classList.add('done');
        b.title = 'Copied';
        clearTimeout(b.timer);
        b.timer = setTimeout(function () { b.classList.remove('done'); b.title = 'Copy'; }, 1600);
      }, function () {});
      return;
    }
    render();
  });
})();
