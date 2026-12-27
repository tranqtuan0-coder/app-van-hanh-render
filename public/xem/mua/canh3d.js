// Ảnh nền theo mùa có chiều sâu (src/components/mua.rs). Ảnh chụp thật + bản đồ độ sâu (`<cảnh>-sau.webp`, trắng = gần):
// chỗ gần dịch nhiều hơn chỗ xa khi rê chuột hoặc tự đưa nhẹ; mây trôi, cây và cờ lay, mặt nước gợn, đèn đêm lấp lánh, sương trôi, pháo hoa nổ.
// Chỉ vẽ vào <canvas class="canh-3d"> có sẵn trong trang, không thêm bớt thẻ. Máy không có WebGL hoặc bật "giảm chuyển động"
// thì ảnh tĩnh ở dưới vẫn hiện.
(function () {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const VS = 'attribute vec2 a;varying vec2 u;void main(){u=a*.5+.5;u.y=1.-u.y;gl_Position=vec4(a,0.,1.);}';
  const FS = `precision highp float;varying vec2 u;uniform sampler2D A,D,E,O;uniform float Q;uniform vec4 K;uniform vec2 M;uniform float T,N,S;uniform vec4 Y;uniform vec4 P[3];uniform vec2 L[3];uniform vec4 B[4];uniform float R;
float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float n(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y);}
float g(vec2 p){return n(p)*.5+n(p*2.1)*.3+n(p*4.3)*.2;}
void main(){vec2 b=K.xy+u*K.zw,q0=b;for(int i=0;i<4;i++)if(B[i].z>0.){vec2 v=(b-B[i].xy)*vec2(1.,R);float o=1.-smoothstep(.25,1.,length(v)/B[i].z);q0+=(b-B[i].xy)*vec2(1.5,.55)*B[i].w*o;}
vec2 p=q0;for(int i=0;i<5;i++)p=q0+M*(texture2D(D,p).r-.45);
vec3 m=texture2D(O,p).rgb;float gi=.35+n(p*vec2(3.,2.)-vec2(T*.5,0.)),w1=sin(T*1.7-p.x*Y.y+p.y*Y.y*.6),w2=sin(T*2.6-p.y*Y.y*1.7+p.x*9.);
p+=m.g*Y.x*gi*vec2(w1+w2*.5,(w2-w1*.4)*.55/R);
if(Y.w<.5&&m.b>0.){float y=p.y*R;p+=m.b*vec2(sin(y*140.+T*2.+sin(p.x*22.+T*.7)*1.6)*.0019,sin(y*80.-T*1.6+p.x*14.)*.0016);}
vec2 fo=vec2(.07,.006)*m.r;float f1=fract(T/13.),f2=fract(f1+.5);vec2 p1=p-fo*(f1-.5),p2=p-fo*(f2-.5);float fm=abs(f1*2.-1.);
vec3 c=texture2D(A,p).rgb,c0=c;if(Q>0.)c0=mix(texture2D(E,p1).rgb,texture2D(E,p2).rgb,fm);else if(m.r>0.)c=mix(texture2D(A,p1).rgb,texture2D(A,p2).rgb,fm);if(Q>1.)c=c0;
c*=1.+m.g*Y.z*w1;float l=dot(c,vec3(.3,.59,.11));
if(N>0.)c*=1.+smoothstep(.45,.85,l)*smoothstep(.04,.3,c.r-c.b)*.32*sin(T*2.2+n(p*vec2(95.,60.))*12.);
if(Y.w<.5)c*=1.+m.b*smoothstep(.25,.8,l)*.22*(n(vec2(p.x*60.+T*.8,p.y*R*220.-T*1.5))-.5)*2.;
else if(Y.w<1.5)c=mix(c,vec3(1.,.78,.28),clamp(m.b*1.3,0.,1.)*(.62+.38*n(vec2(T*5.,p.x*3.))));
else c=mix(c,vec3(1.),m.b*smoothstep(.36,.72,g(vec2(p.x*7.+sin(p.y*9.+T*.5)*.3,p.y*6.+T*.45)))*.6);
if(S>0.){float m=g(vec2(p.x*3.2-T*.05,p.y*5.+T*.012));float y=smoothstep(.95,.35,abs(p.y-.5)*2.);c=mix(c,vec3(.9,.93,.94),smoothstep(.42,.82,m)*.42*y);}
for(int i=0;i<3;i++)if(P[i].z>0.){vec2 v=(p-P[i].xy)*vec2(1.,R);float d=length(v)/P[i].z;float q=L[i].x,o=smoothstep(1.18,.98,d);float e=1.15*(1.-pow(1.-min(q/.42,1.),3.));
float s=smoothstep(e,e-.16,d)*(1.-smoothstep(.5,.95,q-d*.12))*(1.+.7*smoothstep(.2,0.,abs(d-e))*step(q,.5));c=mix(c,c0+max(c-c0,0.)*s*1.12,o);}
gl_FragColor=vec4(c,1.);}`;
  const SHAPES = { hoa: ['mai', 'dao', 'mai'], sen: ['senhong', 'sen'], li_xi: ['lixi', 'xu', 'mai'], phao_giay: ['giay', 'sao', 'xu'], long_den: ['den', 'sao'], sao: ['sao'], tuyet: ['tuyet'], tim: ['tim', 'dao'], bong_bay: ['bong'], bi_ngo: ['bingo'] };
  const UP = { long_den: 1, bong_bay: 1, tim: 1 };
  // Vùng tự chuyển động trong ảnh: `<cảnh>-dong.webp` (đỏ = trời, mây trôi; lục = cây, cờ, lồng đèn đung đưa; lam = mặt nước).
  // [độ đung đưa, độ dày của sóng, sáng tối theo sóng, vùng lam là: 0 nước, 1 lửa trong bí ngô, 2 khói bếp]; không ghi = SWAY0
  const SWAY0 = [0.0022, 14, 0.03, 0];
  const SWAY = { le_lon: [0.0045, 20, 0.16, 0], nha_giao: [0.0038, 22, 0.1, 0], mot_cot: [0.003, 18, 0.05, 0], trung_thu: [0.006, 5, 0, 0], chap_26: [0.004, 4, 0, 0], thieu_nhi: [0.007, 5, 0, 0], giang_sinh: [0.0035, 7, 0, 0], phu_nu: [0.0045, 9, 0.02, 0], giao_thua: [0.005, 40, 0.15, 0], halloween: [0, 1, 0, 1], mung_3: [0, 1, 0, 2] };
  // Pháo hoa chụp sẵn trong ảnh `giao_thua`: tâm, bán kính (theo bề ngang ảnh) và nhịp nổ của từng chùm
  const BURSTS = { giao_thua: [[0.343, 0.156, 0.165, 0], [0.272, 0.41, 0.115, 2.6], [0.104, 0.752, 0.036, 4.1]] };
  // Hoa trong ảnh tự nở: tâm, bán kính (theo bề ngang ảnh), nhịp
  const BLOOMS = {
    tinh_nhan: [[0.545, 0.2, 0.15, 0], [0.345, 0.3, 0.17, 2], [0.7, 0.42, 0.15, 4], [0.5, 0.47, 0.12, 6]],
    phu_nu: [[0.735, 0.46, 0.13, 0], [0.33, 0.5, 0.12, 2.4], [0.53, 0.52, 0.1, 4.6], [0.93, 0.35, 0.13, 6.4]],
  };
  // Hoa sen tách từng cánh từ ảnh thật (`vu_lan-canh.webp`, nền đã xóa hoa ở `vu_lan-nen.webp`), xếp từ sau ra trước:
  // [chỗ trong ảnh 2400 x 1658: x, y, rộng, cao, chỗ trong tờ: x, y] + lúc búp: [góc quay, co ngang, co dọc] + thứ tự nở (0 = trước)
  const PETALS = [
    [774, 586, 122, 246, 0, 0], [998, 461, 280, 296, 124, 0], [824, 383, 208, 449, 406, 0], [606, 427, 210, 346, 616, 0], [1206, 505, 356, 299, 828, 0], [1341, 519, 241, 257, 1186, 0],
    [1173, 752, 68, 83, 1429, 0], [1283, 804, 492, 237, 0, 451], [633, 670, 354, 336, 494, 451], [1160, 748, 339, 279, 850, 451], [893, 614, 303, 334, 1191, 451], [964, 861, 369, 242, 0, 789],
  ];
  const SHUT = [[0.62, 0.6, 0.86, 0.5], [-0.12, 0.62, 0.86, 0.75], [0.3, 0.6, 0.84, 0.7], [0.86, 0.5, 0.78, 0.25], [-0.68, 0.5, 0.8, 0.3], [-0.92, 0.5, 0.72, 0.2], [0, 0.5, 0.6, 0.6], [-1.2, 0.55, 0.66, 0], [0.98, 0.62, 0.9, 0.05], [-0.72, 0.62, 1.02, 0.12], [0.1, 0.78, 1.12, 0.45], [-0.08, 0.66, 2.05, 0.3]];
  const PIVOT = [1092, 1062];
  // 0 = nở hết, 1 = còn nụ: nở trong 4,5 giây, giữ, rồi khép lại từ từ
  const bud = (t, p) => { const q = (((t - p) % 17) + 17) % 17, e = (x) => { x = Math.min(Math.max(x, 0), 1); return x * x * (3 - 2 * x); }; return t < p ? 1 : 1 - e(q / 4.5) + e((q - 13) / 4); };
  const BASE = '/xem/mua/', COLORS = ['255,214,120', '255,120,90', '255,160,210', '150,205,255', '255,240,200', '165,240,170'];
  const live = new Map(), sprites = {};
  let mx = 0, my = 0, px = 0, py = 0, raf = 0, last = 0;
  addEventListener('pointermove', (e) => { px = e.clientX / innerWidth - 0.5; py = e.clientY / innerHeight - 0.5; }, { passive: true });
  const load = (src) => new Promise((ok, no) => { const i = new Image(); i.decoding = 'async'; i.onload = () => ok(i); i.onerror = no; i.src = src; });
  const sprite = (k) => sprites[k] || (load(BASE + 'roi/' + k + '.webp').then((i) => (sprites[k] = i), () => {}), (sprites[k] = {}));

  function start(cv) {
    const d = cv.dataset, it = { cv, d, t0: performance.now(), box: null, dead: false, dust: [], sky: [], next: 0.4 };
    live.set(cv, it);
    if (d.hat !== undefined) { it.ctx = cv.getContext('2d'); (SHAPES[d.hat] || []).forEach(sprite); return; }
    const img = cv.parentElement.querySelector('img');
    const src = img && (img.currentSrc || img.src);
    if (!src) { live.delete(cv); return; }
    const nen = d.canh === 'vu_lan' ? 2 : d.canh === 'giao_thua' ? 1 : 0, f = (x) => load(BASE + 'anh/' + d.canh + '-' + x + '.webp');
    Promise.all([load(src), f('sau'), f('dong')].concat(nen ? [f('nen')] : [])).then(([a, s, o, e]) => {
      if (it.dead) return;
      const gl = cv.getContext('webgl', { alpha: true, antialias: false, powerPreference: 'low-power' });
      if (!gl) return;
      const pr = gl.createProgram();
      for (const [ty, tx] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]]) {
        const sh = gl.createShader(ty); gl.shaderSource(sh, tx); gl.compileShader(sh);
        if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) return;
        gl.attachShader(pr, sh);
      }
      gl.linkProgram(pr); gl.useProgram(pr);
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const at = gl.getAttribLocation(pr, 'a'); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0);
      [a, s, o].concat(e || []).forEach((im, i) => {
        gl.activeTexture(gl.TEXTURE0 + i); gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, im);
        for (const [k, v] of [[gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
      });
      const U = {}; ['A', 'D', 'E', 'Q', 'K', 'M', 'T', 'O', 'Y', 'N', 'S', 'P', 'L', 'B', 'R'].forEach((k) => (U[k] = gl.getUniformLocation(pr, k)));
      gl.uniform1i(U.A, 0); gl.uniform1i(U.D, 1); gl.uniform1i(U.O, 2); gl.uniform1i(U.E, e ? 3 : 2); gl.uniform1f(U.Q, nen);
      gl.uniform4fv(U.Y, SWAY[d.canh] || SWAY0); gl.uniform1f(U.N, +d.dem); gl.uniform1f(U.S, +d.suong); gl.uniform1f(U.R, a.height / a.width);
      it.B = BURSTS[d.canh] || [];
      gl.uniform4fv(U.P, new Float32Array([0, 1, 2].flatMap((i) => (it.B[i] ? it.B[i].slice(0, 3).concat(0) : [0, 0, 0, 0]))));
      it.H = BLOOMS[d.canh] || [];
      it.gl = gl; it.U = U; it.r = a.height / a.width;
    }, () => {});
  }

  // Khung ảnh đang thấy: [x, y, rộng, cao] theo tỉ lệ ảnh, và độ lệch khi rê chuột
  function view(w, h, r, y, t) {
    const z = 1.045, kw = Math.min(1, w / h * r) / z, kh = Math.min(1, h / w / r) / z;
    return [(1 - kw) / 2, (1 - 1 / z) / 2 + (1 / z - kh) * y, kw, kh, (mx * 0.05 + Math.sin(t * 0.45) * 0.011) * kw, (my * 0.03 + Math.cos(t * 0.37) * 0.006) * kw];
  }
  function photo(it, t) {
    const { gl, U, cv } = it, w = cv.width, h = cv.height;
    if (!gl || gl.isContextLost()) return;
    const v = view(w, h, it.r, +it.d.y / 100, t);
    gl.viewport(0, 0, w, h);
    gl.uniform4f(U.K, v[0], v[1], v[2], v[3]);
    gl.uniform2f(U.M, v[4], v[5]);
    gl.uniform1f(U.T, t);
    gl.uniform2fv(U.L, new Float32Array([0, 1, 2].flatMap((i) => (it.B[i] ? [((t + 6.2 - it.B[i][3]) % 6.2) / 6.2, 0] : [0, 0]))));
    gl.uniform4fv(U.B, new Float32Array([0, 1, 2, 3].flatMap((i) => (it.H[i] ? it.H[i].slice(0, 3).concat(bud(t, it.H[i][3]) * 0.34) : [0, 0, 0, 0]))));
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    cv.style.opacity = 1;
  }

  const F = 620; // tiêu cự: vật ở độ sâu z được vẽ nhỏ đi F / (F + z)
  const rnd = (a, b) => a + Math.random() * (b - a);
  function dust(it, t, dt, w, h) {
    const c = it.ctx, kind = it.d.hat, up = UP[kind], hoa = kind === 'hoa' || kind === 'sen', list = SHAPES[kind], phone = w < 700;
    if (!list) return;
    const max = phone ? 14 : 34;
    while (it.dust.length < max) {
      const z = rnd(-330, 800), first = it.dust.full !== true;
      it.dust.push({ k: list[it.dust.length % list.length], x: rnd(-1.1, 1.1), y: first ? rnd(-1.1, 1.1) : 0, z, s: rnd(44, 70) * (kind === 'sen' ? 1.5 : 1) * (phone ? 0.7 : 1), v: rnd(0.1, 0.17), a: rnd(0, 6.28), b: rnd(0, 6.28), c: rnd(0, 6.28), wa: rnd(-1.6, 1.6), wb: rnd(-1.9, 1.9), wc: rnd(-0.7, 0.7), n: hoa && it.dust.length % 2 ? rnd(-3, 0) : 9 });
    }
    it.dust.full = true;
    it.dust.sort((p, q) => q.z - p.z);
    for (const p of it.dust) {
      // Đang nở tại chỗ (n < 4,5 giây) thì chưa rơi
      p.n += dt;
      const no = p.n < 4.5;
      if (!no) p.y += (up ? -p.v * 0.6 : p.v) * dt; if (!no) { p.a += p.wa * dt; p.b += p.wb * dt; p.c += p.wc * dt; } else { p.a = p.b = 0; p.c += dt * 0.12; }
      const f = F / (F + p.z), lim = 1.12 / f + 0.1;
      if (p.y > lim) { if (hoa) { p.n = rnd(-2, 0); p.y = rnd(-0.95, 0.15) / f; p.x = rnd(-1, 1); } else p.y = -lim; } else if (p.y < -lim) p.y = lim;
      const X = w / 2 + (p.x / f * 0.5 + Math.sin(t * 0.5 + p.c) * 0.05 - mx * 0.1) * w * f + 0, Y = h / 2 + (p.y * 0.5 - my * 0.06) * h * f, i = sprites[p.k];
      if (!i || !i.width) continue;
      const e = Math.min(Math.max(p.n / 2.6, 0), 1);
      if (!e) continue;
      const s = p.s * f * 1.25 * (no ? 0.55 + 0.45 * e : 1), sway = up ? Math.sin(t * 0.9 + p.c) * 0.13 : p.c;
      const sx = up ? 1 : Math.cos(p.b) * 0.82 + Math.sign(Math.cos(p.b) || 1) * 0.18, sy = up ? 1 : 0.62 + 0.38 * Math.cos(p.a), co = Math.cos(sway), si = Math.sin(sway);
      if (kind === 'long_den') { const g = c.createRadialGradient(X, Y, 0, X, Y, s * 1.5); g.addColorStop(0, 'rgba(255,170,70,.42)'); g.addColorStop(1, 'rgba(255,150,50,0)'); c.fillStyle = g; c.fillRect(X - s * 1.5, Y - s * 1.5, s * 3, s * 3); }
      c.save(); c.globalAlpha = Math.min(1, 0.55 + f * 0.45); c.transform(co * sx, si * sx, -si * sy, co * sy, X, Y); if (no && kind === 'hoa') blossom(c, i, s, e); else c.drawImage(i, -s / 2, -s / 2 * i.height / i.width, s, s * i.height / i.width); c.restore();
    }
  }

  // Búp sen bung từng cánh: cánh ngoài mở trước, cánh trong mở sau; giữ lúc nở rồi khép lại từ từ
  function lotus(it, t, w, h) {
    const c = it.ctx, i = sprite('../anh/vu_lan-canh'), r = 1658 / 2400, v = view(w, h, r, +it.d.y / 100, t), q = t % 24, ez = (x) => { x = Math.min(Math.max(x, 0), 1); return x * x * x * (x * (6 * x - 15) + 10); };
    if (!i.width) return;
    const k = w / v[2] / 2400, ox = -(v[0] + v[4] * 0.4) * 2400 * k, oy = -(v[1] + v[5] * 0.4) * 1658 * k;
    c.save(); c.translate(ox + PIVOT[0] * k, oy + PIVOT[1] * k); c.scale(k, k); c.rotate(Math.sin(t * 0.7) * 0.012);
    PETALS.forEach((p, n) => {
      const b = SHUT[n], o = ez((q - 1 - b[3] * 4.5) / 4.6) - ez((q - 18 - (0.75 - b[3]) * 2) / 4), u = 1 - o, br = o * Math.sin(t * 0.9 + n) * 0.008;
      const ax = n === 11 ? 0.06 : Math.atan2(p[0] + p[2] / 2 - PIVOT[0], PIVOT[1] - p[1] - p[3] / 2);
      c.save(); c.rotate(b[0] * u + br + ax); c.scale(1 - (1 - b[1]) * u, 1 + (b[2] - 1) * u); c.rotate(-ax);
      c.drawImage(i, p[4], p[5], p[2], p[3], p[0] - PIVOT[0], p[1] - PIVOT[1], p[2], p[3]); c.restore();
    });
    c.restore();
  }

  // Mai, đào nở từ nụ: từng cánh (1/5 hình hoa) mở ra từ tâm
  function blossom(c, i, s, e) {
    for (let k = 0; k < 5; k++) {
      const o = Math.min(Math.max(e * 1.5 - k * 0.1, 0), 1), g = 0.16 + 0.84 * (1 - Math.pow(1 - o, 3)), a = k * 1.2566;
      c.save(); c.rotate(a + (1 - o) * 0.7); c.scale(0.45 + 0.55 * o, g); c.rotate(-a);
      c.beginPath(); c.moveTo(0, 0); c.arc(0, 0, s, a - 1.5708 - 0.66, a - 1.5708 + 0.66); c.closePath(); c.clip();
      c.drawImage(i, -s / 2, -s / 2, s, s); c.restore();
    }
  }

  // Pháo hoa: quả pháo bay lên rồi nổ thành khối cầu 3 chiều, tàn rơi theo trọng lực
  function fireworks(it, t, dt, w, h) {
    const c = it.ctx, k = Math.min(w, 1500) / 1200 + 0.25;
    if (t > it.next) {
      it.next = t + rnd(0.7, 1.7);
      it.sky.push({ x: rnd(-0.42, 0.46) * w, y: h * 0.62, z: rnd(0, 520), top: rnd(-0.36, -0.08) * h, c: COLORS[(Math.random() * 6) | 0], r: rnd(150, 235) * k, up: 0, two: Math.random() < 0.4, lieu: Math.random() < 0.45 });
    }
    c.globalCompositeOperation = 'lighter'; c.lineCap = 'round';
    const at = (x, y, z) => { const f = F / (F + z); return [w / 2 + (x - mx * 60) * f, h / 2 + (y - my * 30) * f, f]; };
    it.sky = it.sky.filter((b) => {
      if (!b.sp) {
        b.up += dt / 0.75;
        const e = 1 - Math.pow(1 - Math.min(b.up, 1), 2), y = b.y + (b.top - b.y) * e, [X, Y, f] = at(b.x, y, b.z);
        c.strokeStyle = `rgba(255,225,170,${0.8 * f})`; c.lineWidth = 2.2 * f; c.beginPath(); c.moveTo(X, Y); c.lineTo(X, Y + 26 * f * (1.2 - e)); c.stroke();
        if (b.up < 1) return true;
        b.t = 0; b.sp = [];
        const n = w < 700 ? 90 : 170;
        for (let i = 0; i < n; i++) { const q = Math.acos(1 - 2 * (i + 0.5) / n), a = i * 2.39996, v = rnd(0.86, 1.05) * (b.two && i % 3 === 0 ? 0.5 : 1); b.sp.push([Math.sin(q) * Math.cos(a) * v, Math.cos(q) * v, Math.sin(q) * Math.sin(a) * v, i % 3 === 0]); }
        return true;
      }
      b.t += dt;
      const life = b.lieu ? 4.4 : 2.7, G = b.lieu ? 21 : 34; if (b.t > life) return false;
      const e = (s) => 1 - Math.exp(-3.1 * Math.max(s, 0)), g = (s) => G * Math.max(s, 0) * Math.max(s, 0) * k, now = e(b.t), tail = b.lieu ? 0.32 : 0.13, old = e(b.t - tail - b.t * 0.09), fade = Math.pow(1 - b.t / life, 1.25);
      if (b.t < 0.35) { const [X, Y, f] = at(b.x, b.top, b.z), R = b.r * f * (0.5 + b.t * 2.2), gr = c.createRadialGradient(X, Y, 0, X, Y, R); gr.addColorStop(0, `rgba(${b.c},${0.55 * (1 - b.t / 0.35)})`); gr.addColorStop(1, `rgba(${b.c},0)`); c.fillStyle = gr; c.fillRect(X - R, Y - R, R * 2, R * 2); }
      for (const s of b.sp) {
        const [x1, y1, f] = at(b.x + s[0] * b.r * now, b.top + s[1] * b.r * now + g(b.t), b.z + s[2] * b.r * now), [x0, y0] = at(b.x + s[0] * b.r * old, b.top + s[1] * b.r * old + g(b.t - tail), b.z + s[2] * b.r * old);
        const tw = b.t > 1.1 ? 0.45 + 0.55 * Math.random() : 1;
        c.strokeStyle = `rgba(${s[3] && b.two ? '255,250,235' : b.c},${Math.min(1, fade * f * 1.15) * tw})`; c.lineWidth = Math.max(0.7, 2.1 * f * k); c.beginPath(); c.moveTo(x0, y0); c.lineTo(x1, y1); c.stroke();
      }
      return true;
    });
    c.globalCompositeOperation = 'source-over';
  }

  function frame(now) {
    raf = requestAnimationFrame(frame);
    if (now - last < 15) return;
    const dt = Math.min((now - last) / 1000, 0.05); last = now;
    mx += (px - mx) * 0.06; my += (py - my) * 0.06;
    for (const [cv, it] of live) {
      if (!cv.isConnected) { it.dead = true; live.delete(cv); const x = it.gl && it.gl.getExtension('WEBGL_lose_context'); x && x.loseContext(); continue; }
      const b = cv.getBoundingClientRect();
      if (b.bottom < 0 || b.top > innerHeight || !b.width) continue;
      const q = Math.min(devicePixelRatio || 1, 2), W = Math.round(b.width * q), H = Math.round(b.height * q);
      if (cv.width !== W || cv.height !== H) { cv.width = W; cv.height = H; }
      const t = (now - it.t0) / 1000;
      if (it.ctx) {
        it.ctx.setTransform(q, 0, 0, q, 0, 0); it.ctx.clearRect(0, 0, b.width, b.height);
        const vis = Math.min(b.height, cv.closest('.canh') ? cv.closest('.canh').clientHeight : b.height);
        if (it.d.canh === 'vu_lan') lotus(it, t, b.width, b.height);
        (it.d.hat === 'phao_hoa' ? fireworks : dust)(it, t, dt, b.width, vis);
      } else photo(it, t);
    }
    if (!live.size) { cancelAnimationFrame(raf); raf = 0; }
  }
  function scan() {
    for (const cv of document.querySelectorAll('canvas.canh-3d')) if (!live.has(cv)) start(cv);
    if (live.size && !raf) { last = performance.now(); raf = requestAnimationFrame(frame); }
  }
  // Chờ trang gắn xong (hydrate) rồi mới vẽ; đổi trang thì có canvas mới
  new MutationObserver(scan).observe(document.documentElement, { childList: true, subtree: true });
  scan();
})();
