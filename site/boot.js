// The downloads: the visitor's own system comes first (?platform=mac|win|linux shows another), and the
// install commands copy. Without this script every download is still a link.
(function () {
  var ua = navigator.userAgent, hint = navigator.userAgentData;
  var p = (hint && hint.platform) || navigator.platform || '';
  var phone = /Android|iPhone|iPad|iPod/i.test(ua) || (/Mac/.test(p) && navigator.maxTouchPoints > 1);
  var forced = new URLSearchParams(location.search).get('platform');
  var os = document.getElementById('get-' + forced) ? forced : phone ? '' : /Win/i.test(p) ? 'win' : /Mac/i.test(p) ? 'mac' : /Linux|X11|CrOS/i.test(p + ua) ? 'linux' : '';
  var card = document.getElementById('get-' + os);
  if (card) {
    card.classList.add('you');
    card.querySelector('.get__you').hidden = false;
    // First to read and to reach with Tab too, not only to see.
    card.parentNode.prepend(card);
  }
  [].forEach.call(document.querySelectorAll('.copy'), function (b) {
    if (!navigator.clipboard) { b.hidden = true; return; }
    b.addEventListener('click', function () {
      navigator.clipboard.writeText(b.parentNode.querySelector('code').textContent).then(function () {
        b.classList.add('done');
        b.title = 'Copied';
        clearTimeout(b.timer);
        b.timer = setTimeout(function () { b.classList.remove('done'); b.title = 'Copy'; }, 1600);
      }, function () {});
    });
  });
})();
