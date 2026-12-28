// Bảng rộng hơn khung (`data-keo`): giữ chuột trái và kéo để xem phần bị che. Kéo dưới 5 px vẫn là bấm như thường.
(function () {
  'use strict';
  if (window.__keoBang) return;
  window.__keoBang = true;
  var o = null, x = 0, y = 0, trai = 0, tren = 0, daKeo = false;
  function tran(e) { return e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1; }
  function khung(e) { return e.target.closest ? e.target.closest('[data-keo]') : null; }
  document.addEventListener('mouseover', function (e) {
    var k = khung(e);
    if (k && k !== o) k.style.cursor = tran(k) ? 'var(--cursor-tay-mo)' : '';
  });
  document.addEventListener('mousedown', function (e) {
    var k = khung(e);
    if (e.button !== 0 || !k || !tran(k) || e.target.closest('a,button,input,select,textarea,label')) return;
    // Bấm vào thanh cuộn thì để trình duyệt lo
    var r = k.getBoundingClientRect();
    if (e.clientX > r.left + k.clientLeft + k.clientWidth || e.clientY > r.top + k.clientTop + k.clientHeight) return;
    o = k; x = e.clientX; y = e.clientY; trai = k.scrollLeft; tren = k.scrollTop; daKeo = false;
  });
  function thoi() {
    if (!o) return;
    o.style.cursor = 'var(--cursor-tay-mo)';
    o.style.userSelect = '';
    o = null;
  }
  document.addEventListener('mousemove', function (e) {
    if (!o) return;
    if (e.buttons !== 1) return thoi();
    if (!daKeo && Math.abs(e.clientX - x) < 5 && Math.abs(e.clientY - y) < 5) return;
    if (!daKeo) {
      daKeo = true;
      o.style.cursor = 'var(--cursor-tay-nam)';
      o.style.userSelect = 'none';
      window.getSelection().removeAllRanges();
    }
    o.scrollLeft = trai - (e.clientX - x);
    o.scrollTop = tren - (e.clientY - y);
  });
  document.addEventListener('mouseup', thoi);
})();
