// Light/dark theme toggle for the site. The theme is stored in localStorage
// ("different-theme") and defaults to the OS color scheme preference.
(function () {
  var KEY = 'different-theme';
  function stored() {
    try { return localStorage.getItem(KEY); } catch (e) { return null; }
  }
  function osDark() {
    return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
  }
  function current() {
    var s = stored();
    if (s === 'light' || s === 'dark') return s;
    return osDark() ? 'dark' : 'light';
  }
  function apply(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    var btn = document.getElementById('theme-toggle');
    if (btn) btn.setAttribute('aria-pressed', theme === 'dark' ? 'true' : 'false');
  }
  function toggle() {
    var next = document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem(KEY, next); } catch (e) { /* private mode */ }
    apply(next);
  }
  function bind() {
    var btn = document.getElementById('theme-toggle');
    if (btn) btn.addEventListener('click', function (e) { e.preventDefault(); toggle(); });
  }
  apply(current());
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', bind);
  } else {
    bind();
  }
})();
