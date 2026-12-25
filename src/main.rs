// 讀 content 資料夾、phones.txt、style.css，產生 index.html 和每個狀況一頁的 html。
// 執行：rustc --edition 2021 -O src/main.rs -o build.exe && ./build.exe
mod art;
use std::{collections::HashMap, fs};
const SITE: &str = "https://102938374jdk.github.io/parent-talk/";
const GROUPS: [&str; 5] = ["上學", "手機", "心情", "朋友", "家裡"];
// 每個分類裡的小分類，照這個順序排
const SUBS: [&[&str]; 5] = [
    &["剛上小學", "不想上學", "功課和考試", "老師和學校", "學校活動", "升學"],
    &["用太久", "打遊戲", "花錢和被騙", "照片和影片", "聊天和群組", "網路上的人和 AI"],
    &["難過和擔心", "愛生氣", "沒有信心", "有危險的事", "身體和長相", "性別和喜歡的人", "失去重要的人", "看醫生"],
    &["和同學相處", "被欺負", "孩子做錯了", "交到的朋友", "感情和性"],
    &["孩子的行為", "有危險的事", "爸媽和孩子", "家裡的變化", "錢和生活"],
];
// 清單上標紅點的狀況（最緊急的才標，標太多就不醒目）
const RED: &[&str] = &["p46", "p52", "p65", "p66", "p67", "p75", "h38", "h39", "h40", "h41", "h42", "h43", "h44", "h45", "h46", "h47", "f26", "f32", "f54", "f66", "f72", "j30", "j57", "j58", "life", "harm", "goodbye", "assault", "voices", "photo", "sext", "friendsecret", "dateviolence", "runaway", "hitparents", "drugs"];
// 首頁每個分類先露出的狀況，其他收在「看全部」
const TOP: [[&str; 4]; 5] = [["refuse", "late", "grade", "exam"], ["phone", "game", "photo", "scam"], ["life", "harm", "silent", "anger"], ["bullied", "leftout", "lonely", "love"], ["runaway", "lie", "divorce", "sorry"]];

#[derive(Default)]
struct Case { id: String, group: String, sub: String, key: String, title: String, one: HashMap<String, String>, say: Vec<[String; 3]>, not: Vec<[String; 2]>, back: Vec<[String; 2]>, worry: Vec<[String; 2]>, hold: Vec<[String; 2]>, step: Vec<[String; 2]>, mute: Vec<[String; 3]>, why: Vec<[String; 3]>, way: Vec<[String; 3]>, call: Vec<[String; 3]>, talk: Vec<(String, Vec<[String; 2]>)> }

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
// 整句已經有「」，裡面的引號改成『』
fn inner(s: &str) -> String { s.replace('「', "『").replace('」', "』") }
fn cols(s: &str) -> Vec<String> { s.split('|').map(|x| esc(x.trim())).collect() }

fn parse(t: &str) -> Vec<Case> {
    let mut v: Vec<Case> = vec![];
    for (n, l) in t.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        if let Some(h) = l.strip_prefix("# ") {
            let c = cols(h);
            let gi = GROUPS.iter().position(|g| *g == c[1]).unwrap_or_else(|| panic!("第 {} 行分類不對", n + 1));
            assert!(c.len() == 5 && SUBS[gi].contains(&c[2].as_str()), "第 {} 行標題要有：代號｜分類｜小分類｜標題｜搜尋字，小分類要在清單裡", n + 1);
            v.push(Case { id: c[0].clone(), group: c[1].clone(), sub: c[2].clone(), title: c[3].clone(), key: c[4].clone(), ..Default::default() });
            continue;
        }
        let (c, k) = (cols(l), v.last_mut().expect("第一行要是 # 開頭"));
        let pair = || { assert!(c.len() == 3, "第 {} 行要有三欄", n + 1); [c[1].clone(), c[2].clone()] };
        match c[0].as_str() {
            "說" => { assert!(c.len() == 4, "第 {} 行要有四欄：說｜什麼時候｜可以說的話｜為什麼這樣說", n + 1); k.say.push([c[1].clone(), c[2].clone(), c[3].clone()]) } "不" => k.not.push(pair()), "回" => k.back.push(pair()),
            "先" | "急" | "做" | "找" | "電" => { assert!(c.len() == 2, "第 {} 行要有兩欄", n + 1); k.one.insert(c[0].clone(), c[1].clone()); }
            x => panic!("第 {} 行看不懂：{}", n + 1, x),
        }
    }
    for c in &v {
        assert!(c.say.len() == 3 && c.not.len() == 3 && c.back.len() == 2, "{} 句數不對", c.id);
        for k in ["先", "做", "找", "電"] { assert!(c.one.contains_key(k), "{} 少了「{}」", c.id, k); }
    }
    v
}

// deep 資料夾：同一個代號的加深內容。「先」「說」會換掉原本的，「回」原本有同一句就換掉，沒有就加在後面
fn deepen(cases: &mut Vec<Case>, t: &str, name: &str) -> usize {
    let (mut at, mut fresh, mut done) = (usize::MAX, true, vec![]);
    for (n, l) in t.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        if let Some(id) = l.strip_prefix("# ") {
            at = cases.iter().position(|c| c.id == id.trim()).unwrap_or_else(|| panic!("{name} 第 {} 行沒有這個代號：{id}", n + 1));
            assert!(cases[at].step.is_empty(), "{name} 重複加深：{id}"); fresh = true; done.push(at); continue;
        }
        let (c, k) = (cols(l), &mut cases[at]);
        let want = match c[0].as_str() { "先" | "景" => 2, "安" | "立" | "回" | "步" | "演" => 3, "說" | "默" | "因" | "法" | "聯" => 4, x => panic!("{name} 第 {} 行看不懂：{x}", n + 1) };
        assert!(c.len() == want && c.iter().all(|x| !x.is_empty()), "{name} 第 {} 行要有 {want} 欄", n + 1);
        let two = || [c[1].clone(), c[2].clone()];
        let three = || [c[1].clone(), c[2].clone(), c[3].clone()];
        match c[0].as_str() {
            "先" => { k.one.insert("先".into(), c[1].clone()); }
            "安" => k.worry.push(two()), "立" => k.hold.push(two()), "步" => k.step.push(two()),
            "法" => k.way.push(three()), "聯" => k.call.push(three()), "景" => k.talk.push((c[1].clone(), vec![])),
            "演" => { assert!(["爸媽", "孩子", "長輩", "另一半", "老師"].contains(&c[1].as_str()), "{name} 第 {} 行「演」只能是爸媽、孩子、長輩、另一半、老師", n + 1); k.talk.last_mut().expect("演 前面要有 景").1.push(two()) }
            "默" => k.mute.push(three()), "因" => k.why.push(three()),
            "說" => { if fresh { k.say.clear(); fresh = false; } assert!(c[1].ends_with("的時候"), "{name} 第 {} 行「什麼時候」要用「的時候」結尾", n + 1); k.say.push(three()) }
            _ => { if let Some(b) = k.back.iter_mut().find(|b| b[0] == c[1]) { *b = two() } else { k.back.push(two()) } }
        }
    }
    let mut thin = 0;
    for &i in &done { let c = &cases[i];
        let n = [("安", c.worry.len(), 4, 6), ("立", c.hold.len(), 1, 1), ("說", c.say.len(), 5, 8), ("默", c.mute.len(), 4, 7), ("因", c.why.len(), 4, 8), ("法", c.way.len(), 6, 12), ("回（加上原本的）", c.back.len(), 7, 14), ("景", c.talk.len(), 2, 4), ("聯", c.call.len(), 2, 5), ("步", c.step.len(), 5, 8)];
        for (k, x, lo, hi) in n { assert!(x >= lo && x <= hi, "{name} {}：「{k}」有 {x} 個，要 {lo} 到 {hi} 個", c.id); }
        // 太短＝省略太多，家長看不懂要怎麼做
        let mut short: Vec<String> = vec![];
        let mut need = |k: &str, t: &str, min: usize| { let n = t.chars().count(); if n < min { short.push(format!("  「{k}」只有 {n} 字，至少 {min}：{t}")); } };
        need("先", c.one.get("先").unwrap(), 60);
        for x in &c.worry { need("安 回答", &x[1], 50); }
        for x in &c.say { need("說 為什麼", &x[2], 22); }
        for x in &c.mute { need("默 做法", &x[1], 30); need("默 話", &x[2], 16); }
        for x in &c.why { need("因 做法", &x[1], 36); need("因 話", &x[2], 24); }
        for x in &c.way { need("法 做法", &x[1], 40); need("法 注意", &x[2], 24); }
        for x in &c.hold { need("立 堅持", &x[0], 34); need("立 商量", &x[1], 34); }
        for x in &c.call { need("聯 話", &x[1], 55); need("聯 問清楚", &x[2], 24); }
        for x in &c.step { need("步", &x[1], 45); }
        if !short.is_empty() { println!("{name} {} 有 {} 處太短：\n{}", c.id, short.len(), short.join("\n")); thin += short.len(); }
        for (t, v) in &c.talk { assert!(v.len() >= 6, "{name} {}：「{t}」對話太短，至少 6 句", c.id); }
    }
    if thin > 0 { println!("{name} 還有 {thin} 處太短，要補完"); if std::env::args().nth(1).as_deref() == Some("--deep") { std::process::exit(1); } }
    done.len()
}

fn page(file: &str, cls: &str, title: &str, desc: &str, body: &str) {
    let url = format!("{SITE}{}", if file == "index.html" { "" } else { file });
    let html = format!("<!DOCTYPE html>
<html lang='zh-Hant-TW'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width,initial-scale=1'><meta name='theme-color' content='#1b1f3f'>
<title>{title}</title><meta name='description' content='{desc}'>
<meta property='og:title' content='{title}'><meta property='og:description' content='{desc}'><meta property='og:url' content='{url}'><meta property='og:image' content='{SITE}og.jpg'><meta property='og:type' content='website'><meta property='og:locale' content='zh_TW'>
<link rel='icon' href=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='7' fill='%23262b4f'/%3E%3Crect x='7' y='6' width='18' height='20' rx='2' fill='%23f8ecd4'/%3E%3Crect x='9.500' y='8.500' width='13' height='15' fill='%23ffd070'/%3E%3Cpath d='M16 8.500v15M9.500 16h13' stroke='%23f8ecd4' stroke-width='1.600'/%3E%3C/svg%3E\">
<link rel='preconnect' href='https://fonts.gstatic.com' crossorigin><link rel='stylesheet' href='https://fonts.googleapis.com/css2?family=LXGW+WenKai+TC:wght@400;700&family=Noto+Serif+TC:wght@700&display=swap'>
<link rel='stylesheet' href='style.css'></head><body class='{cls}'>
{}
<header class='top'><div class='in'><a class='brand' href='index.html'><svg viewBox='0 0 32 32' aria-hidden='true'><rect x='5' y='4' width='22' height='24' rx='3' fill='#f8ecd4'/><rect x='8' y='7' width='16' height='18' rx='1' fill='#ffd070'/><path d='M16 7v18M8 16h16' stroke='#f8ecd4' stroke-width='2'/><rect x='3' y='26' width='26' height='3.500' rx='1.500' fill='#f8ecd4'/></svg>爸媽怎麼說</a><button id='share' type='button'>傳給家長</button></div></header>
{body}
<footer><div class='in'><p>這裡的話是參考，可以改成你平常的講法。內容不能取代醫療或專業評估。</p><p>電話查證日：2026 年 12 月 24 日</p></div></footer>
<div id='toast' role='status'></div>
<script>{{const b=document.getElementById('share'),t=document.getElementById('toast');b.onclick=async()=>{{const u=location.href.split('#')[0];if(navigator.share&&matchMedia('(pointer:coarse)').matches){{try{{await navigator.share({{title:document.title,url:u}});return}}catch(e){{if(e.name==='AbortError')return}}}}try{{await navigator.clipboard.writeText(document.title+'\\n'+u);t.textContent='連結已複製，可以貼到 LINE'}}catch(e){{t.textContent='請複製網址列的連結'}}setTimeout(()=>t.textContent='',3000)}}}}</script>
</body></html>", art::defs());
    fs::write(file, html).unwrap();
}

fn links(cs: &[&Case]) -> String {
    cs.iter().map(|c| format!("<li><a{} href='{}.html'>{}</a></li>", if RED.contains(&c.id.as_str()) { " class='u'" } else { "" }, c.id, c.title)).collect()
}

fn main() {
    // build.exe --check 檔案：只檢查格式，不產生網頁
    let phones: HashMap<String, Vec<String>> = fs::read_to_string("phones.txt").unwrap().lines().map(cols).filter(|c| c.len() == 4).map(|c| (c[0].clone(), c)).collect();
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args.len() != 3 { eprintln!("--check、--deep 後面要接一個檔名；要產生全站就不要加任何字"); std::process::exit(2); }
    if args.len() == 3 && args[1] == "--check" {
        let v = parse(&fs::read_to_string(&args[2]).unwrap());
        for c in &v { for k in c.one["電"].split(',') { assert!(phones.contains_key(k.trim()), "{} 的電話代號不對：{}", c.id, k); } }
        println!("格式正確：{} 個狀況", v.len());
        return;
    }
    let list = |d: &str| { let mut v: Vec<_> = fs::read_dir(d).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().map_or(false, |e| e == "txt")).collect(); v.sort(); v };
    let mut files: Vec<_> = fs::read_dir("content").unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().map_or(false, |e| e == "txt")).collect();
    files.sort();
    let mut cases: Vec<Case> = files.iter().flat_map(|f| { parse(&fs::read_to_string(f).unwrap()) }).collect();
    // build.exe --deep 檔案：只檢查一個加深檔
    if args.len() == 3 && args[1] == "--deep" { let n = deepen(&mut cases, &fs::read_to_string(&args[2]).unwrap(), &args[2]); println!("加深格式正確：{n} 個狀況"); return; }
    let n: usize = list("deep").iter().map(|f| deepen(&mut cases, &fs::read_to_string(f).unwrap(), &f.display().to_string())).sum();
    println!("已加深 {n} 個");
    cases.sort_by_key(|c| { let g = GROUPS.iter().position(|g| *g == c.group).unwrap(); (g, SUBS[g].iter().position(|s| *s == c.sub).unwrap()) });
    let mut seen = std::collections::HashSet::new();
    for c in &cases { assert!(seen.insert(c.id.clone()), "代號重複：{}", c.id); }
    let tel = |ks: &str| -> String { ks.split(',').map(|k| { let p = phones.get(k.trim()).unwrap_or_else(|| panic!("沒有這支電話：{k}")); format!("<li><a href='tel:{}'>{}</a><span>{}</span></li>", p[1], p[2], p[3]) }).collect() };

    let groups: String = GROUPS.iter().enumerate().map(|(gi, g)| {
        let top: Vec<&Case> = TOP[gi].iter().filter_map(|t| cases.iter().find(|c| c.id == *t)).collect();
        let n = cases.iter().filter(|c| c.group == *g).count();
        let all: String = SUBS[gi].iter().enumerate().map(|(si, s)| { let v: Vec<&Case> = cases.iter().filter(|c| c.group == *g && c.sub == *s).collect(); if v.is_empty() { String::new() } else { format!("<details class='sub'{}><summary>{s}<small>{}</small></summary><ul>{}</ul></details>", if si == 0 { " open" } else { "" }, v.len(), links(&v)) } }).collect();
        format!("<section class='pick'><figure>{}</figure><h2>{g}</h2><ul class='top4'>{}</ul><details class='all'><summary>看「{g}」全部 {n} 個狀況</summary>{all}</details></section>", art::window(g), links(&top))
    }).collect();
    let index: String = cases.iter().map(|c| format!("<li data-k='{} {} {} {}'><a{} href='{}.html'>{}</a></li>", c.title, c.group, c.sub, c.key, if RED.contains(&c.id.as_str()) { " class='u'" } else { "" }, c.id, c.title)).collect();
    page("index.html", "home", "爸媽怎麼說", "孩子不去上學、一直滑手機、不說話，爸媽可以怎麼開口？點一個最像你家現在的狀況，裡面會一句一句告訴你，可以怎麼跟孩子說。",
        &format!("<main><div class='hero'><div class='in txt'><h1>孩子怎麼了？</h1><p>點一個最像你家現在的狀況，裡面會一句一句告訴你，可以怎麼跟孩子說。</p></div><figure>{}</figure></div>
<div class='wall'><div class='in find'><label for='q'>找不到嗎？打幾個字找找看，例如：不吃飯、作弊、被騙</label><input id='q' type='search' autocomplete='off'><ul id='hit' class='pick' hidden>{index}</ul><p id='none' role='status'></p></div><div class='in cols'>{groups}<section class='now'><h2>很緊急，現在就要找人幫忙</h2><ul class='tel'>{}</ul></section></div></div></main>
<script>{{const q=document.getElementById('q'),h=document.getElementById('hit'),n=document.getElementById('none'),c=document.querySelector('.cols'),L=[...h.children];q.oninput=()=>{{const w=q.value.trim().toLowerCase().split(/\\s+/).filter(Boolean);let k=0;L.forEach(l=>{{const t=l.dataset.k.toLowerCase(),ok=w.length>0&&w.every(x=>t.includes(x));l.hidden=!ok;if(ok)k++}});h.hidden=!k;c.hidden=w.length>0&&k>0;n.textContent=w.length?(k?'找到 '+k+' 個狀況':'沒有找到。換一個字試試看，或從下面的分類找。'):''}};q.oninput();document.querySelectorAll('.all').forEach(d=>d.addEventListener('toggle',()=>{{if(d.open){{document.querySelectorAll('.all[open]').forEach(x=>{{if(x!==d)x.open=false}});d.closest('.pick').scrollIntoView()}}}}))}}</script>", art::skyline(), tel("119,1925,113,家庭")));

    for c in &cases {
        // 文中提到別頁的標題（「標題」），直接做成連結
        let link = |s: &str| cases.iter().fold(s.to_string(), |t, x| {
            if x.id == c.id || !t.contains('「') { return t; }
            let i = x.title.replace('「', "『").replace('」', "』");
            let a = |s: &str| format!("<a href='{}.html'>{}</a>", x.id, s);
            t.replace(&format!("「{i}」"), &a(&format!("「{i}」"))).replace(&format!("「{}」那一頁", x.title), &format!("{}那一頁", a(&format!("「{i}」"))))
        });
        let o = |k: &str| link(c.one.get(k).map_or("", |s| s.as_str()));
        // 緊急提醒裡的 119、110 直接可以按
        let urgent = if c.one.contains_key("急") { format!("<div class='urgent'><div class='in'><p>{}</p></div></div>", o("急").replace("打 119", "打 <a href='tel:119'>119</a>").replace("打 110", "打 <a href='tel:110'>110</a>")) } else { String::new() };
        let say: String = c.say.iter().map(|[w, l, y]| format!("<li><span>{w}，你可以說：</span><p>「{}」</p><div class='why'><b>為什麼這樣說</b>{y}</div></li>", inner(l))).collect();
        let not: String = c.not.iter().map(|[l, h]| format!("<li><q>「{l}」</q><p><small>孩子聽了，心裡可能會想：</small>{h}</p></li>")).collect();
        let back: String = c.back.iter().map(|[q, a]| { let act = !q.contains("：「"); format!("<li><span>如果{q}{}</span>{}</li>", if act { "，可以這樣做：" } else { " 你可以說：" }, if act { format!("<div class='act'>{a}</div>") } else { format!("<p>「{}」</p>", inner(a)) }) }).collect();
        let deep = !c.step.is_empty();
        let sec = |cls: &str, id: &str, h: &str, li: String| if li.is_empty() { String::new() } else { format!("<section class='blk {cls}' id='{id}'><div class='in'><h2>{h}</h2><ul>{li}</ul></div></section>") };
        let worry = sec("worry", "worry", "你現在可能很擔心", c.worry.iter().map(|[q, a]| format!("<li><h3>{q}</h3><p>{a}</p></li>")).collect());
        let hold: String = c.hold.iter().map(|[a, b]| format!("<section class='blk hold'><div class='in'><h2>哪些要堅持，哪些可以商量</h2><div class='two'><div><h3>爸媽可以堅持</h3><p>{a}</p></div><div><h3>可以跟孩子商量</h3><p>{b}</p></div></div></div></section>")).collect();
        let mute = sec("say mute", "mute", "孩子不回應的時候", c.mute.iter().map(|[s, d, w]| format!("<li><span>{s}</span><div class='act'>{d}</div><p>「{}」</p></li>", inner(w))).collect());
        let why = sec("say cause", "cause", "原因不一樣，做法也不一樣", c.why.iter().map(|[s, d, w]| { let (h, t) = s.split_once('：').unwrap_or((s, "")); format!("<li><h3>{h}</h3>{}<div class='act'>{d}</div><p>「{}」</p></li>", if t.is_empty() { String::new() } else { format!("<div class='see'>{t}</div>") }, inner(w)) }).collect());
        let way = sec("way", "way", "可以試的方法", c.way.iter().map(|[n, d, w]| format!("<li><h3>{n}</h3><p>{d}</p><div class='see'><b>什麼時候適合、要注意什麼：</b>{w}</div></li>")).collect());
        let talk = sec("talk", "talk", "整段對話可以這樣說", c.talk.iter().map(|(t, v)| format!("<li><h3>{t}</h3>{}</li>", v.iter().map(|[w, l]| format!("<div class='{}'><b>{w}</b><p>{l}</p></div>", if w == "爸媽" { "me" } else { "kid" })).collect::<String>())).collect());
        let calls = sec("say calls", "calls", "打電話或找人談，可以照著唸", c.call.iter().map(|[w, l, q]| format!("<li><h3>{w}</h3><p>「{}」</p><div class='see'><b>記得問清楚：</b>{q}</div></li>", inner(l))).collect());
        let todo = if deep { format!("<section class='blk step' id='step'><div class='in'><h2>一步一步來</h2><ol>{}</ol></div></section>", c.step.iter().map(|[w, d]| format!("<li><h3>{w}</h3><p>{}</p></li>", link(d))).collect::<String>()) } else { String::new() };
        let jump = if deep { "<nav class='jump' aria-label='這一頁有什麼'><div class='in'><a href='#worry'>我很擔心</a><a href='#say'>怎麼開口</a><a href='#mute'>孩子不回應</a><a href='#cause'>找出原因</a><a href='#way'>可以試的方法</a><a href='#back'>孩子頂嘴</a><a href='#talk'>對話示範</a><a href='#calls'>打給老師怎麼說</a><a href='#step'>一步一步來</a></div></nav>" } else { "" };
        // 同小分類裡，從這一個往後數最多 6 個（到底就從頭接）
        let same: Vec<&Case> = cases.iter().filter(|x| x.group == c.group && x.sub == c.sub).collect();
        let at = same.iter().position(|x| x.id == c.id).unwrap();
        let more = links(&(1..same.len().min(7)).map(|k| same[(at + k) % same.len()]).collect::<Vec<_>>());
        let gi = GROUPS.iter().position(|g| *g == c.group).unwrap();
        page(&format!("{}.html", c.id), &format!("page g{gi}"), &format!("{}，爸媽怎麼說", c.title), &format!("你可以說：「{}」裡面還有先不要說的話，和要找誰幫忙。", c.say[0][1]),
            &format!("<main>{urgent}<div class='hero'><div class='in'><figure>{}</figure><div class='txt'><h1>{}</h1><p>{}</p></div></div></div>{jump}{worry}
<section class='blk say' id='say'><div class='in'><h2>你可以這樣跟孩子說</h2><ul>{say}</ul></div></section>{mute}{why}{way}
{hold}<section class='blk not'><div class='in'><h2>這些話先不要說</h2><ul>{not}</ul></div></section>
<section class='blk say back' id='back'><div class='in'><h2>孩子回你的時候，你可以這樣接話</h2><ul>{back}</ul></div></section>
{talk}{calls}{todo}<section class='blk do'><div class='in{}'>{}<div class='note help'><h2>什麼情況要找人幫忙？要找誰？</h2><p>{}</p></div></div></section>
<section class='blk call'><div class='in'><h2>需要幫忙，可以打這些電話</h2><ul class='tel'>{}</ul></div></section>
<nav class='blk more' aria-label='其他狀況'><div class='in'><h2>看看其他狀況</h2><ul>{more}<li><a href='index.html'>回首頁看全部狀況</a></li></ul></div></nav></main>", art::window(&c.group), c.title, o("先"), if deep { " one" } else { "" }, if deep { String::new() } else { format!("<div class='note'><h2>今天可以先做這件事</h2><p>{}</p></div>", o("做")) }, o("找"), tel(&o("電"))));
    }
    println!("完成：首頁＋{} 個狀況", cases.len());
}
