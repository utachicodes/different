// Light/dark theme toggle for the site. The theme is stored in localStorage
// ("different-theme"); it is light until the visitor chooses dark.
(function () {
  var KEY = 'different-theme';
  function stored() {
    try { return localStorage.getItem(KEY); } catch (e) { return null; }
  }
  function current() {
    return stored() === 'dark' ? 'dark' : 'light';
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
