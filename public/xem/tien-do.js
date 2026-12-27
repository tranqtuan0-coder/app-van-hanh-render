// Lưu lâu thì hiện tiến độ: yêu cầu gửi quá 1 giây chưa xong thì hỏi máy chủ đang làm tới đâu (`src/server/tien_do.rs`) và hiện
// thanh ở cuối màn hình. Chỉ Admin thấy: máy chủ quyết định, vai trò khác nhận 403. File từ 1 MB gửi lên thì đếm số MB đã gửi. Yêu cầu chỉ đọc: máy chủ không trả bước nào thì không hiện.
(function () {
  'use strict';
  if (window.__tienDo || !window.fetch) return;
  window.__tienDo = true;
  var goc = window.fetch, CHO = 1000, NHIP = 1000, FILE_LON = 1e6;
  var cac = [], hen = null, hop = null, chu, so, thanh, dong;

  function taoMa() {
    var b = new Uint8Array(16);
    crypto.getRandomValues(b);
    return Array.prototype.map.call(b, function (x) { return ('0' + x.toString(16)).slice(-2); }).join('');
  }
  function soViet(n) { return String(n).replace(/\B(?=(\d{3})+$)/g, '.'); }
  function mb(n) { return (n / 1048576).toFixed(1).replace('.', ','); }

  function dungHop() {
    if (hop) return;
    var kieu = document.createElement('style');
    kieu.textContent = '.td-hop{position:fixed;left:50%;transform:translateX(-50%);bottom:calc(4.5rem + env(safe-area-inset-bottom));z-index:80;' +
      'box-sizing:border-box;width:min(26rem,calc(100vw - 2rem));padding:.75rem 1rem;border-radius:.75rem;border:1px solid var(--color-ui-line-strong,#d5d3cc);' +
      'background:var(--color-ui-surface,#fff);color:var(--color-ui-ink,#16202a);box-shadow:0 8px 28px rgba(22,32,42,.22);font-size:.875rem}' +
      '@media(min-width:1024px){.td-hop{bottom:1.5rem}}' +
      '.td-dong{display:flex;justify-content:space-between;gap:1rem;font-weight:600}.td-so{white-space:nowrap;color:var(--color-ui-muted,#5d6670);font-variant-numeric:tabular-nums}' +
      '.td-ranh{margin-top:.5rem;height:.5rem;border-radius:1rem;overflow:hidden;background:var(--color-ui-chip,#ecebe6)}' +
      '.td-day{height:100%;border-radius:1rem;background:var(--color-ui-accent-2,#0f5f63);transition:width .4s}' +
      '.td-chua-biet .td-day{width:30%!important;animation:td-chay 1.4s ease-in-out infinite alternate}' +
      '@keyframes td-chay{from{margin-left:0}to{margin-left:70%}}' +
      '@media(prefers-reduced-motion:reduce){.td-chua-biet .td-day{animation:none;width:100%!important;opacity:.4}.td-day{transition:none}}@media print{.td-hop{display:none}}';
    document.head.appendChild(kieu);
    hop = document.createElement('div');
    hop.className = 'td-hop';
    hop.setAttribute('data-testid', 'tien-do');
    dong = document.createElement('div'); dong.className = 'td-dong';
    chu = document.createElement('span'); chu.setAttribute('role', 'status');
    so = document.createElement('span'); so.className = 'td-so';
    dong.appendChild(chu); dong.appendChild(so);
    var ranh = document.createElement('div'); ranh.className = 'td-ranh';
    ranh.setAttribute('role', 'progressbar'); ranh.setAttribute('aria-label', 'Tiến độ');
    thanh = document.createElement('div'); thanh.className = 'td-day';
    ranh.appendChild(thanh); hop.appendChild(dong); hop.appendChild(ranh);
  }
  function ve() {
    // Việc gửi trước đang có bước thì hiện trước
    var v = cac.filter(function (x) { return x.duoc && x.buoc && Date.now() - x.luc >= CHO; })[0];
    if (!v) { if (hop) hop.remove(); return; }
    dungHop();
    var b = v.buoc, biet = b.tong > 0, giay = Math.floor((Date.now() - v.luc) / 1000);
    var pt = biet ? Math.min(100, Math.floor(b.xong * 100 / b.tong)) : 0;
    if (chu.textContent !== b.chu + '…') chu.textContent = b.chu + '…';
    so.textContent = biet ? (b.mb ? mb(b.xong) + '/' + mb(b.tong) + ' MB' : soViet(b.xong) + '/' + soViet(b.tong)) + ' · ' + pt + '%' : giay + ' giây';
    hop.classList.toggle('td-chua-biet', !biet);
    if (biet) thanh.parentNode.setAttribute('aria-valuenow', pt); else thanh.parentNode.removeAttribute('aria-valuenow');
    thanh.style.width = pt + '%';
    if (!hop.isConnected) document.body.appendChild(hop);
  }
  function nhip() {
    hen = null;
    if (!cac.length) return ve();
    cac.forEach(function (v) {
      // Đang gửi file: chỉ hỏi một lần xem tài khoản này có được hiện thanh không
      if (v.hoi || v.duoc === false || (v.gui && v.duoc) || Date.now() - v.luc < CHO - 100) return;
      v.hoi = true;
      goc.call(window, '/tien-do?ma=' + v.ma, { cache: 'no-store' }).then(function (r) {
        if (!r.ok || r.redirected) { v.duoc = false; return null; }
        return r.json().then(function (b) { if (b) v.duoc = true; return b; });
      }).then(function (b) {
        v.hoi = false;
        // Giữa hai bước máy chủ chưa kịp ghi: giữ bước trước
        if (b && !v.gui) v.buoc = b;
        ve();
      }).catch(function () { v.hoi = false; });
    });
    ve();
    hen = setTimeout(nhip, NHIP);
  }
  function mo(ma) {
    var v = { ma: ma, luc: Date.now(), buoc: null, duoc: undefined, gui: false, hoi: false };
    cac.push(v);
    if (!hen) hen = setTimeout(nhip, CHO);
    return v;
  }
  function dongLai(v) {
    var i = cac.indexOf(v);
    if (i >= 0) cac.splice(i, 1);
    ve();
  }
  // `fetch` không cho biết đã gửi được bao nhiêu, nên file lớn gửi bằng XMLHttpRequest rồi trả về dạng Response như cũ
  function guiFile(url, tuyChon, v) {
    v.gui = true;
    return new Promise(function (xong, hong) {
      var x = new XMLHttpRequest();
      x.open('POST', url);
      x.responseType = 'blob';
      new Headers(tuyChon.headers || {}).forEach(function (gt, k) { x.setRequestHeader(k, gt); });
      x.setRequestHeader('x-tien-do', v.ma);
      x.upload.onprogress = function (e) {
        v.buoc = { chu: 'Đang gửi file', xong: e.loaded, tong: e.total, mb: true };
        ve();
      };
      x.upload.onload = function () { v.gui = false; v.buoc = { chu: 'Đã gửi xong, máy chủ đang lưu', xong: 0, tong: 0 }; ve(); };
      x.onload = function () {
        var h = new Headers();
        x.getAllResponseHeaders().trim().split(/[\r\n]+/).forEach(function (d) {
          var i = d.indexOf(':');
          if (i > 0) h.append(d.slice(0, i), d.slice(i + 1).trim());
        });
        var trong = x.status === 204 || x.status === 304;
        var r = new Response(trong ? null : x.response, { status: x.status, statusText: x.statusText, headers: h });
        var dich = new URL(url, location.href).href;
        Object.defineProperty(r, 'url', { value: x.responseURL || dich });
        Object.defineProperty(r, 'redirected', { value: !!x.responseURL && x.responseURL !== dich });
        if (x.status === 401) window.dispatchEvent(new Event('het-phien'));
        xong(r);
      };
      x.onerror = x.onabort = x.ontimeout = function () { hong(new TypeError('Failed to fetch')); };
      x.send(tuyChon.body);
    });
  }

  window.fetch = function (vao, tuyChon) {
    var yc = vao instanceof Request ? vao : null, u;
    var cach = ((tuyChon && tuyChon.method) || (yc && yc.method) || 'GET').toUpperCase();
    try { u = new URL(yc ? yc.url : String(vao), location.href); } catch (e) { return goc.call(window, vao, tuyChon); }
    var than = tuyChon && tuyChon.body, laFile = than instanceof Blob;
    // Ảnh nhỏ gửi từng tấm: trang đã tự đếm số ảnh
    if (cach !== 'POST' || u.origin !== location.origin || (laFile && than.size < FILE_LON) || u.pathname.indexOf('/api/bong_bong_so') === 0) {
      return goc.call(window, vao, tuyChon);
    }
    var v = mo(taoMa()), kq;
    if (laFile && !yc) {
      kq = guiFile(u.href, tuyChon, v);
    } else {
      if (yc && !(tuyChon && tuyChon.headers)) {
        yc.headers.set('x-tien-do', v.ma);
      } else {
        var h = new Headers((tuyChon && tuyChon.headers) || {});
        h.set('x-tien-do', v.ma);
        tuyChon = Object.assign({}, tuyChon, { headers: h });
      }
      kq = goc.call(window, vao, tuyChon);
    }
    function het() { dongLai(v); }
    kq.then(het, het);
    return kq;
  };
})();
