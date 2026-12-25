// node tools/test.cjs <截圖資料夾> <shots|width|ui|links> [只測一種寬度，例如 360] [只測第幾份，例如 1/3；頁面很長，360 和 768 一定要分份跑，不然會逾時]（記憶體夠時可同時跑）　每頁 3 種寬度檢查溢出、連結、互動
const { chromium } = require('../../scholar-duel/tests/node_modules/playwright-core'), path = require('path'), fs = require('fs');
const root = path.resolve(__dirname, '..'), out = process.argv[2], part = process.argv[3], bad = [], thin = []; fs.mkdirSync(out, { recursive: true });
const files = fs.readdirSync(root).filter(f => f.endsWith('.html')), U = f => 'file:///' + root.replace(/\\/g, '/') + '/' + f;
(async () => {
  setTimeout(() => { console.log('逾時', bad); process.exit(1); }, 55000);
  // links：只讀檔案、不開瀏覽器；ui 也會一起做
  if (!part || part === 'ui' || part === 'links') {
  for (const f of files) for (const m of fs.readFileSync(path.join(root, f), 'utf8').matchAll(/href='([^':]+\.html)'/g)) if (!files.includes(m[1])) bad.push(f + ' 斷連結 ' + m[1]);
  for (const f of files) { const t = fs.readFileSync(path.join(root, f), 'utf8'); if (f !== 'index.html' && !t.includes("id='step'")) thin.push(f); for (const m of t.matchAll(/href='#([^']+)'/g)) if (!t.includes(`id='${m[1]}'`)) bad.push(f + ' 頁內連結找不到 ' + m[1]); } console.log('還沒加深：' + thin.length + ' 頁');
  }
  if (part === 'links') { console.log('links：' + files.length + ' 頁；問題：', bad); process.exit(bad.length ? 1 : 0); }
  const b = await chromium.launch({ channel: 'msedge', args: ['--disable-extensions', '--disable-gpu'] });
  const p = await b.newPage(); p.setDefaultTimeout(20000); p.on('pageerror', e => bad.push(p.url() + e.message));
  const shot = async (f, w, n, full = true) => { await p.setViewportSize({ width: w, height: w === 1200 ? 630 : 800 }); await p.goto(U(f)); await p.evaluate(() => document.fonts.ready); await p.screenshot({ path: path.join(out, n), fullPage: full, type: n.endsWith('jpg') ? 'jpeg' : 'png' }); };
  if (!part || part === 'shots') {
  await shot('index.html', 1200, 'og.jpg', false); await shot('index.html', 1280, 'hub.jpg', false); await shot('index.html', 1280, 'home.png'); await shot('refuse.html', 1280, 'refuse.png'); await shot('life.html', 390, 'life-m.png'); await shot('index.html', 390, 'home-m.png');
  console.log('文楷／明體字型', await p.evaluate(() => [document.fonts.check('20px "LXGW WenKai TC"', '孩'), document.fonts.check('700 20px "Noto Serif TC"', '孩')]));
  for (const g of ['refuse', 'phone', 'silent', 'bullied', 'lie']) { await p.setViewportSize({ width: 1000, height: 600 }); await p.goto(U(g + '.html')); await p.locator('.hero').screenshot({ path: path.join(out, 'art-' + g + '.png') }); await p.setViewportSize({ width: 360, height: 800 }); await p.screenshot({ path: path.join(out, g + '-m.png') });
    if (await p.evaluate(() => (document.querySelector('.jump') || document.querySelector('.say p')).getBoundingClientRect().top) > 760) bad.push(g + ' 手機第一屏看不到目錄或第一句'); }
  }
  if (part !== 'shots') await p.route(/googleapis|gstatic/, r => r.abort());
  if (!part || part === 'width') {
  // 每頁都用同一份 style.css，所以只載入一次，再把各頁的內容換進去量寬度（全部重新載入太慢）
  const [pi, pn] = (process.argv[5] || '1/1').split('/').map(Number), part1 = files.filter((_, i) => i % pn === pi - 1);
  const H = part1.map(f => { const t = fs.readFileSync(path.join(root, f), 'utf8'); return { f, c: t.match(/<body class='([^']*)'/)[1], h: t.slice(t.indexOf('>', t.indexOf('<body')) + 1, t.indexOf('</body>')).replace(/<script>[\s\S]*?<\/script>/g, '').replace(/(<svg[^>]*>)[\s\S]*?<\/svg>/g, '$1</svg>') }; });
  let seen = 0;
  const ws = process.argv[4] ? [+process.argv[4]] : [1280, 768, 360];
  for (const w of ws) { await p.setViewportSize({ width: w, height: 800 }); await p.goto(U('index.html'));
    const r = await p.evaluate(H => H.map(({ f, c, h }) => { document.body.className = c; document.body.innerHTML = h; document.querySelectorAll('details').forEach(d => d.open = true); return [f, document.documentElement.scrollWidth - innerWidth, !!document.querySelector('main h1')]; }), H);
    for (const [f, o, k] of r) { seen++; if (o > 0) bad.push(`${f} 寬 ${w} 溢出 ${o}`); if (!k) bad.push(f + ' 沒內容'); } }
  console.log('檢查了', seen, '頁次'); if (seen !== part1.length * ws.length) bad.push('頁次不足');
  }
  if (!part || part === 'ui') {
  for (const f of ['skip', 'aichat', 'assault', 'pregnant', 'runaway']) await p.goto(U(f + '.html'));
  await p.goto(U('refuse.html')); if (await p.locator('.back li').count() < 2 || !await p.isVisible('.back p')) bad.push('接話沒顯示');
  await p.goto(U('quit.html')); for (const h of await p.$$eval('.jump a', a => a.map(x => x.getAttribute('href')))) { await p.click(`.jump a[href='${h}']`); await p.waitForTimeout(700); const y = await p.evaluate(h => document.querySelector(h).getBoundingClientRect().top, h); if (y < 40 || y > 120) bad.push('目錄 ' + h + ' 跳到的位置不對 ' + y); } await p.goto(U('refuse.html')); await p.click('#share'); await p.waitForTimeout(300); if (!await p.textContent('#toast')) bad.push('分享沒反應');
  await p.setViewportSize({ width: 1280, height: 800 }); await p.goto(U('index.html')); if (new Set(await p.$$eval('.cols .pick', e => e.map(x => Math.round(x.getBoundingClientRect().left)))).size !== 3) bad.push('首頁桌機不是三欄'); if (!await p.isVisible('.top4 a')) bad.push('首頁看不到常見狀況'); const n = await p.locator('.pick details a').count(); if (n !== files.length - 1) bad.push('首頁狀況數 ' + n);
  await p.click('.pick summary'); if (!await p.isVisible('.sub a')) bad.push('看全部打不開'); await p.click('.sub summary >> nth=1'); if (!await p.isVisible('.sub:nth-of-type(2) a')) bad.push('小分類打不開'); await p.fill('#q', '霸凌'); if (await p.locator('#hit a:visible').count() < 2 || await p.isVisible('.cols')) bad.push('搜尋沒結果'); await p.fill('#q', 'zzz'); if (!await p.isVisible('.cols') || !/沒有找到/.test(await p.textContent('#none'))) bad.push('搜尋無結果沒提示');
  }
  console.log((part || '全部') + '：' + files.length + ' 頁；問題：', bad); await Promise.race([b.close(), new Promise(r => setTimeout(r, 12000))]); process.exit(bad.length ? 1 : 0);
})();
