use chrono::{Datelike, NaiveDate};
use crate::calc::{goal_title, Targets};
use crate::db::{Entry, Product, Settings, Totals};

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

const MONTHS: [&str; 12] = ["Январь","Февраль","Март","Апрель","Май","Июнь",
                            "Июль","Август","Сентябрь","Октябрь","Ноябрь","Декабрь"];
const WD: [&str; 7] = ["Пн","Вт","Ср","Чт","Пт","Сб","Вс"];
const WD_FULL: [&str; 7] = ["Понедельник","Вторник","Среда","Четверг","Пятница","Суббота","Воскресенье"];

pub fn layout(title: &str, body: &str, extra_js: &str) -> String {
    format!(r#"<!DOCTYPE html>
<html lang="ru"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
<title>{title}</title>
<script src="https://cdn.jsdelivr.net/npm/chart.js@4.4.0/dist/chart.umd.min.js"></script>
<style>
:root {{
  --ios-bg: #f2f2f7;
  --ios-card: rgba(255,255,255,0.82);
  --ios-card-border: rgba(255,255,255,0.5);
  --ios-blue: #007aff;
  --ios-red: #ff3b30;
  --ios-green: #34c759;
  --ios-orange: #ff9500;
  --ios-gray: #8e8e93;
  --ios-separator: rgba(60,60,67,0.12);
  --xmas-red: #c41e3a;
  --xmas-green: #0f5132;
  --xmas-gold: #d4af37;
  --xmas-snow: #e8f4f8;
}}
* {{ box-sizing: border-box; -webkit-tap-highlight-color: transparent; }}
html, body {{
  margin: 0; padding: 0;
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Helvetica Neue", Arial, sans-serif;
  background: linear-gradient(180deg, #0f5132 0%, #1a7a4a 40%, #c41e3a 100%);
  background-attachment: fixed;
  color: #1c1c1e;
  min-height: 100vh;
  padding-bottom: 90px;
  overflow-x: hidden;
}}
.snow {{
  position: fixed; top: -10px; color: #fff; font-size: 18px;
  animation: fall linear infinite; pointer-events: none; z-index: 1;
  text-shadow: 0 0 4px rgba(255,255,255,0.8);
}}
@keyframes fall {{
  0% {{ transform: translateY(-10vh) rotate(0deg); opacity: 1; }}
  100% {{ transform: translateY(110vh) rotate(360deg); opacity: 0.3; }}
}}
header {{
  position: sticky; top: 0; z-index: 100;
  background: rgba(15,81,50,0.85);
  backdrop-filter: saturate(180%) blur(20px);
  -webkit-backdrop-filter: saturate(180%) blur(20px);
  border-bottom: 0.5px solid rgba(255,255,255,0.2);
  padding: 14px 16px 10px;
  display: flex; justify-content: space-between; align-items: center;
}}
header .title {{
  color: #fff; font-size: 17px; font-weight: 600;
  text-shadow: 0 1px 2px rgba(0,0,0,0.3);
}}
header .title .xmas {{ color: var(--xmas-gold); }}
header .nav-btn {{
  background: rgba(255,255,255,0.15);
  color: #fff; border: none;
  padding: 7px 14px; border-radius: 18px;
  font-size: 14px; font-weight: 500;
  text-decoration: none;
  transition: all 0.2s ease;
  backdrop-filter: blur(10px);
}}
header .nav-btn:active {{
  background: rgba(255,255,255,0.3);
  transform: scale(0.95);
}}
main {{
  max-width: 680px; margin: 0 auto;
  padding: 16px 16px 20px;
  position: relative; z-index: 2;
}}
.card {{
  background: var(--ios-card);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border: 0.5px solid var(--ios-card-border);
  border-radius: 14px;
  padding: 16px;
  margin-bottom: 14px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.08);
}}
.card h2 {{
  font-size: 17px; font-weight: 600;
  margin: 0 0 10px; color: #1c1c1e;
  display: flex; align-items: center; gap: 6px;
}}
h1 {{
  font-size: 28px; font-weight: 700;
  margin: 8px 0 14px; color: #fff;
  text-shadow: 0 2px 8px rgba(0,0,0,0.3);
  letter-spacing: -0.5px;
}}
table {{ width: 100%; border-collapse: collapse; background: transparent; }}
td, th {{
  padding: 10px 8px;
  border-bottom: 0.5px solid var(--ios-separator);
  text-align: left; font-size: 15px;
}}
tr:last-child td {{ border-bottom: none; }}
th {{
  color: var(--ios-gray); font-size: 12px;
  font-weight: 500; text-transform: uppercase;
  letter-spacing: 0.3px;
}}
.bar {{
  background: rgba(0,0,0,0.08);
  border-radius: 6px; height: 8px;
  overflow: hidden; margin: 6px 0 14px;
}}
.bar div {{
  height: 100%;
  background: linear-gradient(90deg, var(--xmas-green), var(--ios-green));
  border-radius: 6px;
  transition: width 0.5s cubic-bezier(0.4,0,0.2,1);
}}
.bar div.over {{
  background: linear-gradient(90deg, var(--xmas-red), var(--ios-red));
}}
button, .ios-btn {{
  display: inline-block;
  background: var(--ios-blue);
  color: #fff; border: none;
  padding: 11px 20px;
  border-radius: 12px;
  font-size: 15px; font-weight: 600;
  cursor: pointer;
  transition: all 0.2s ease;
  font-family: inherit;
  text-decoration: none;
  text-align: center;
}}
button:active, .ios-btn:active {{
  transform: scale(0.96);
  opacity: 0.85;
}}
button.del {{
  background: rgba(255,59,48,0.15);
  color: var(--ios-red);
  padding: 6px 12px;
  font-size: 13px;
  border-radius: 8px;
}}
button.del:active {{ background: rgba(255,59,48,0.3); }}
button.primary {{
  background: linear-gradient(135deg, var(--xmas-red), #a01830);
  box-shadow: 0 4px 12px rgba(196,30,58,0.3);
}}
input, select {{
  width: 100%;
  padding: 11px 12px;
  border: 0.5px solid var(--ios-separator);
  border-radius: 10px;
  font-size: 15px;
  background: rgba(255,255,255,0.9);
  margin: 4px 0 10px;
  font-family: inherit;
  transition: border-color 0.2s;
}}
input:focus, select:focus {{
  outline: none;
  border-color: var(--ios-blue);
}}
label {{
  font-size: 13px; color: var(--ios-gray);
  display: block; margin-top: 10px;
  font-weight: 500;
}}
.grid {{
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 10px;
}}
.tile {{
  display: block;
  background: var(--ios-card);
  backdrop-filter: blur(20px);
  border: 0.5px solid var(--ios-card-border);
  border-radius: 14px;
  padding: 14px;
  text-decoration: none;
  color: #1c1c1e;
  transition: all 0.2s ease;
}}
.tile:active {{
  transform: scale(0.97);
  background: rgba(255,255,255,0.95);
}}
.tile b {{
  color: var(--xmas-green);
  font-size: 16px; font-weight: 600;
}}
.tile small {{
  color: var(--ios-gray);
  display: block; margin-top: 4px;
  font-size: 12px; line-height: 1.4;
}}
.crumbs {{
  font-size: 13px; margin-bottom: 8px;
  color: rgba(255,255,255,0.8);
}}
.crumbs a {{
  color: var(--xmas-gold);
  text-decoration: none;
  font-weight: 500;
}}
.crumbs a:active {{ opacity: 0.6; }}
.thumb {{
  width: 48px; height: 48px;
  object-fit: cover;
  border-radius: 10px;
  border: 0.5px solid var(--ios-separator);
}}
.muted {{ color: var(--ios-gray); font-size: 13px; }}
form.inline {{ display: inline; }}
.charts-grid {{
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}}
.chart-box {{
  background: var(--ios-card);
  backdrop-filter: blur(20px);
  border: 0.5px solid var(--ios-card-border);
  border-radius: 14px;
  padding: 14px;
  box-shadow: 0 2px 12px rgba(0,0,0,0.08);
}}
.chart-box h3 {{
  margin: 0 0 10px;
  font-size: 14px; font-weight: 600;
  color: var(--xmas-green);
}}
.chart-box canvas {{ max-height: 200px; }}
.tabbar {{
  position: fixed; bottom: 0; left: 0; right: 0;
  background: rgba(255,255,255,0.85);
  backdrop-filter: saturate(180%) blur(20px);
  -webkit-backdrop-filter: saturate(180%) blur(20px);
  border-top: 0.5px solid var(--ios-separator);
  display: flex; justify-content: space-around;
  padding: 8px 0 max(8px, env(safe-area-inset-bottom));
  z-index: 200;
}}
.tabbar a {{
  flex: 1; text-align: center;
  text-decoration: none;
  color: var(--ios-gray);
  font-size: 10px; font-weight: 500;
  padding: 4px 0;
  transition: color 0.2s;
}}
.tabbar a .icon {{
  display: block; font-size: 22px;
  margin-bottom: 2px;
}}
.tabbar a.active {{ color: var(--xmas-red); }}
.tabbar a:active {{ opacity: 0.6; }}
.swipe-hint {{
  text-align: center;
  color: rgba(255,255,255,0.7);
  font-size: 12px;
  margin-top: 12px;
  font-style: italic;
}}
@media (max-width: 500px) {{
  .charts-grid {{ grid-template-columns: 1fr; }}
  .grid {{ grid-template-columns: 1fr 1fr; }}
  h1 {{ font-size: 24px; }}
  main {{ padding: 12px 12px 20px; }}
}}
@media (max-width: 360px) {{
  .grid {{ grid-template-columns: 1fr; }}
}}
</style></head><body>
<div id="snow-container"></div>
<header>
  <div class="title">🎄 <span class="xmas">Nutrition</span> Tracker</div>
  <a class="nav-btn" href="/settings">⚙️</a>
</header>
<main>{body}</main>
<nav class="tabbar">
  <a href="/" class="active"><span class="icon">🍽</span>Сегодня</a>
  <a href="/years"><span class="icon">📅</span>Периоды</a>
  <a href="/compare"><span class="icon">📊</span>Сравнить</a>
  <a href="/settings"><span class="icon">🎯</span>Цель</a>
</nav>
<script>
(function(){{
  const flakes = ['❄','❅','❆','✻','✼'];
  const container = document.getElementById('snow-container');
  for(let i=0;i<25;i++){{
    const s = document.createElement('div');
    s.className = 'snow';
    s.textContent = flakes[Math.floor(Math.random()*flakes.length)];
    s.style.left = Math.random()*100 + 'vw';
    s.style.animationDuration = (5 + Math.random()*10) + 's';
    s.style.animationDelay = Math.random()*10 + 's';
    s.style.fontSize = (12 + Math.random()*14) + 'px';
    s.style.opacity = 0.6 + Math.random()*0.4;
    container.appendChild(s);
  }}
}})();
// уведомления
if ('serviceWorker' in navigator) {{
  navigator.serviceWorker.register('/sw.js').catch(function(){{}});
}}
{extra_js}
</script>
</body></html>"#, title = esc(title))
}

fn bar(label: &str, cur: f64, target: f64, unit: &str, is_limit: bool) -> String {
    let pct = if target > 0.0 { (cur / target * 100.0).min(100.0) } else { 0.0 };
    let over = is_limit && cur > target;
    let cls = if over { r#" class="over""# } else { "" };
    let mark = if over { " ⚠️" } else { "" };
    format!(r#"<b>{label}: {cur:.0} / {target:.0} {unit}{mark}</b>
<div class="bar"><div{cls} style="width:{pct:.0}%"></div></div>"#)
}

fn summary(t: &Totals) -> String {
    let avg = if t.days > 0 { format!(" · ≈ {:.0} ккал/день", t.kcal / t.days as f64) } else { String::new() };
    format!("<b>Итого:</b> {:.0} ккал · Б {:.0} г · Ж {:.0} г · С {:.0} г · приёмов: {}{}",
            t.kcal, t.protein, t.fat, t.sugar, t.meals, avg)
}

fn tile(href: &str, title: &str, sub: &str, t: &Totals) -> String {
    let (p, f, s, k) = (t.protein, t.fat, t.sugar, t.kcal);
    let avg = if t.days > 0 { format!("<small>≈ {:.0} ккал/день</small>", k / t.days as f64) } else { String::new() };
    let sub_html = if sub.is_empty() { String::new() } else { format!("<small>{sub}</small>") };
    format!(r#"<a class="tile" href="{href}"><b>{title}</b>{sub_html}
<small>{k:.0} ккал · Б {p:.0} · Ж {f:.0} · С {s:.0}</small>
<small>Приёмов: {}</small>{avg}</a>"#, t.meals)
}

pub fn day(d: NaiveDate, entries: &[Entry], products: &[Product],
           t: &Totals, tg: &Targets, s: &Settings, today: NaiveDate) -> String {
    let date_s = d.format("%Y-%m-%d").to_string();
    let head = if d == today {
        format!("Сегодня, {}", d.format("%d.%m"))
    } else {
        d.format("%d.%m.%Y").to_string()
    };
    let iso = d.iso_week();
    let bars = format!("{}{}{}{}",
        bar("Калории", t.kcal, tg.kcal, "ккал", true),
        bar("Белки", t.protein, tg.protein, "г", false),
        bar("Жиры", t.fat, tg.fat, "г", false),
        bar("Сахар", t.sugar, tg.sugar, "г", true));

    let mut body = format!(r#"<div class="crumbs"><a href="/years">Годы</a> →
<a href="/year/{y}">{y}</a> → <a href="/month/{ym}">{mn}</a> →
<a href="/week/{yw}-W{wn:02}">Неделя {wn}</a></div>
<h1>{head} · {wd}</h1>
<div class="charts-grid">
 <div class="chart-box"><h3>🎁 БЖУ за день</h3><canvas id="bjuChart"></canvas></div>
 <div class="chart-box"><h3>🎄 Калории за 7 дней</h3><canvas id="kcalChart"></canvas></div>
</div>
<div class="card" style="margin-top:14px"><h2>🎯 Цель: {goal}</h2>{bars}
<button class="primary" onclick="enableNotif()">🔔 Напоминания о еде</button></div>"#,
        y = d.year(), ym = d.format("%Y-%m"), mn = MONTHS[d.month0() as usize],
        yw = iso.year(), wn = iso.week(),
        wd = WD[d.weekday().num_days_from_monday() as usize],
        goal = goal_title(&s.goal));

    for (key, title) in [("breakfast", "🍳 Завтрак"), ("lunch", "🍲 Обед"),
                         ("dinner", "🥗 Ужин"), ("snack", "🍪 Перекусы")] {
        let list: Vec<&Entry> = entries.iter().filter(|e| e.meal == key).collect();
        let (mut p, mut fa, mut sg, mut k) = (0.0, 0.0, 0.0, 0.0);
        let mut rows = String::new();
        for e in &list {
            p += e.protein; fa += e.fat; sg += e.sugar; k += e.kcal;
            let photo = match &e.photo {
                Some(f) => format!(r#"<a href="/uploads/{f}" target="_blank"><img class="thumb" src="/uploads/{f}" alt="фото"></a>"#),
                None => "—".to_string(),
            };
            rows.push_str(&format!(r#"<tr><td>{photo}</td><td>{name}</td><td>{p:.1}</td><td>{f:.1}</td><td>{s:.1}</td><td>{k:.0}</td>
<td><form class="inline" method="post" action="/delete/{id}">
<input type="hidden" name="back" value="/day/{date_s}">
<button class="del" title="Удалить">✕</button></form></td></tr>"#,
                name = esc(&e.name), p = e.protein, f = e.fat, s = e.sugar, k = e.kcal, id = e.id));
        }
        let content = if list.is_empty() {
            r#"<p class="muted">Пока пусто 🎅</p>"#.to_string()
        } else {
            format!(r#"<table><tr><th>Фото</th><th>Блюдо</th><th>Б</th><th>Ж</th><th>С</th><th>ккал</th><th></th></tr>{rows}</table>"#)
        };
        body.push_str(&format!(r#"<div class="card"><h2>{title}
<span class="muted">— {k:.0} ккал · Б {p:.1} · Ж {fa:.1} · С {sg:.1}</span></h2>{content}</div>"#));
    }

    let mut opts = String::from(r#"<option value="0">— свой продукт —</option>"#);
    for pr in products {
        opts.push_str(&format!(r#"<option value="{id}">{name} — Б {p:.0} / Ж {f:.0} / С {s:.0} / {k:.0} ккал</option>"#,
            id = pr.id, name = esc(&pr.name), p = pr.protein, f = pr.fat, s = pr.sugar, k = pr.kcal));
    }
    body.push_str(&format!(r#"<div class="card"><h2>➕ Добавить приём пищи</h2>
<p class="muted">Выбери продукт и укажи граммы — БЖУ посчитаются сами.</p>
<form method="post" action="/add" enctype="multipart/form-data">
<input type="hidden" name="date" value="{date_s}">
<label>Приём пищи</label>
<select name="meal">
 <option value="breakfast">🍳 Завтрак</option>
 <option value="lunch">🍲 Обед</option>
 <option value="dinner">🥗 Ужин</option>
 <option value="snack">🍪 Перекус</option>
</select>
<label>Продукт из справочника</label>
<select name="product">{opts}</select>
<label>Количество, г</label>
<input type="number" name="grams" value="100" min="1" max="5000" step="1">
<label>Или свой продукт: название</label>
<input type="text" name="name" placeholder="Например: домашний суп">
<label>Белки / Жиры / Сахар / Калории</label>
<input type="number" name="protein" step="0.1" min="0" placeholder="Белки, г">
<input type="number" name="fat" step="0.1" min="0" placeholder="Жиры, г">
<input type="number" name="sugar" step="0.1" min="0" placeholder="Сахар, г">
<input type="number" name="kcal" step="1" min="0" placeholder="Ккал">
<label>Фото еды (необязательно)</label>
<input type="file" name="photo" accept="image/*">
<button type="submit" class="primary">🎄 Добавить</button>
</form></div>"#));

    body.push_str(r#"<p class="swipe-hint">← Свайпни для перехода между днями →</p>"#);

    let js = format!(r#"
function enableNotif(){{
  if(!('Notification' in window)){{ alert('Браузер не поддерживает уведомления'); return; }}
  Notification.requestPermission().then(function(p){{
    if(p==='granted'){{
      navigator.serviceWorker.ready.then(function(reg){{
        reg.active.postMessage({{type:'SCHEDULE_NOTIFICATIONS', meals:['breakfast','lunch','dinner','snack']}});
      }});
      alert('Уведомления включены! 🎄');
    }} else {{ alert('Разрешение не выдано'); }}
  }});
}}
fetch('/api/charts').then(r=>r.json()).then(d=>{{
  new Chart(document.getElementById('bjuChart'),{{
    type:'doughnut',
    data:{{labels:['Белки','Жиры','Сахар'],
      datasets:[{{data:[d.protein,d.fat,d.sugar],
        backgroundColor:['#0f5132','#d4af37','#c41e3a'],
        borderWidth:0}}]}},
    options:{{responsive:true,plugins:{{legend:{{position:'bottom',labels:{{font:{{size:11}}}}}}}}}}
  }});
}});
fetch('/api/kcal7').then(r=>r.json()).then(d=>{{
  new Chart(document.getElementById('kcalChart'),{{
    type:'bar',
    data:{{labels:d.data.map(x=>x[0].slice(5)),
      datasets:[{{label:'ккал',data:d.data.map(x=>x[1]),
        backgroundColor:'#c41e3a',borderRadius:6}}]}},
    options:{{responsive:true,plugins:{{legend:{{display:false}}}},scales:{{y:{{beginAtZero:true}}}}}}
  }});
}});
let tx=0;
document.addEventListener('touchstart',e=>{{tx=e.touches[0].clientX}});
document.addEventListener('touchend',e=>{{
  const dx=e.changedTouches[0].clientX-tx;
  if(Math.abs(dx)>60){{
    const cur='{date_s}';
    const nd=new Date(cur);
    nd.setDate(nd.getDate()+(dx<0?1:-1));
    location.href='/day/'+nd.toISOString().slice(0,10);
  }}
}});
"#, date_s = date_s);

    layout(&head, &body, &js)
}

pub fn years(list: &[(String, Totals)]) -> String {
    let mut body = String::from(r#"<h1>📅 Годы</h1><div class="grid">"#);
    for (y, t) in list {
        body.push_str(&tile(&format!("/year/{y}"), y, "", t));
    }
    body.push_str("</div>");
    layout("Годы", &body, "")
}

pub fn year(y: i32, months: &[(u32, Totals)], total: &Totals) -> String {
    let mut body = format!(r#"<div class="crumbs"><a href="/years">Годы</a> → {y}</div>
<h1>{y} год 🎄</h1><div class="card">{}</div><div class="grid">"#, summary(total));
    for (m, t) in months {
        body.push_str(&tile(&format!("/month/{y}-{m:02}"), MONTHS[(m - 1) as usize], "", t));
    }
    body.push_str("</div>");
    layout(&format!("{y} год"), &body, "")
}

pub fn month(y: i32, m: u32, weeks: &[(i32, u32, NaiveDate, NaiveDate, Totals)], total: &Totals) -> String {
    let mn = MONTHS[(m - 1) as usize];
    let mut body = format!(r#"<div class="crumbs"><a href="/years">Годы</a> → <a href="/year/{y}">{y}</a> → {mn}</div>
<h1>{mn} {y} ❄️</h1><div class="card">{}</div><div class="grid">"#, summary(total));
    for (wy, wn, a, b, t) in weeks {
        let title = format!("Неделя {wn}");
        let sub = format!("{} – {}", a.format("%d.%m"), b.format("%d.%m"));
        body.push_str(&tile(&format!("/week/{wy}-W{wn:02}"), &title, &sub, t));
    }
    body.push_str("</div>");
    layout(&format!("{mn} {y}"), &body, "")
}

pub fn week(y: i32, w: u32, days: &[(NaiveDate, Totals)], total: &Totals, today: NaiveDate) -> String {
    let mon = days[0].0;
    let sun = days[6].0;
    let mut body = format!(r#"<div class="crumbs"><a href="/years">Годы</a> → <a href="/year/{y}">{y}</a> → Неделя {w}</div>
<h1>Неделя {w} 🎁: {a} – {b}</h1>
<div class="card">{sum}</div><div class="grid">"#,
        a = mon.format("%d.%m"), b = sun.format("%d.%m.%Y"), sum = summary(total));
    for (d, t) in days {
        let mark = if *d == today { " · сегодня" } else { "" };
        let title = format!("{}{mark}", d.format("%d.%m"));
        let sub = WD_FULL[d.weekday().num_days_from_monday() as usize];
        body.push_str(&tile(&format!("/day/{}", d.format("%Y-%m-%d")), &title, sub, t));
    }
    body.push_str("</div>");
    layout(&format!("Неделя {w}"), &body, "")
}

pub fn settings(s: &Settings, tg: &Targets, hist: &[(String, f64)], today: NaiveDate) -> String {
    let sel = |a: &str, b: &str| if a == b { " selected" } else { "" };
    let asel = |v: f64| if (s.activity - v).abs() < 0.001 { " selected" } else { "" };
    let diff = s.weight - s.target_weight;
    let goal_line = match s.goal.as_str() {
        "lose" => format!("Осталось сбросить: {:.1} кг 🎯", diff.max(0.0)),
        "gain" => format!("Осталось набрать: {:.1} кг 💪", (-diff).max(0.0)),
        _ => String::from("Цель — удерживать вес ⚖️"),
    };
    let mut rows = String::new();
    for (d, kg) in hist {
        let dd = NaiveDate::parse_from_str(d, "%Y-%m-%d")
            .map(|x| x.format("%d.%m.%Y").to_string())
            .unwrap_or_else(|_| d.clone());
        rows.push_str(&format!("<tr><td>{dd}</td><td>{kg:.1} кг</td></tr>"));
    }
    let hist_html = if hist.is_empty() {
        r#"<p class="muted">Записей пока нет</p>"#.to_string()
    } else {
        format!("<table><tr><th>Дата</th><th>Вес</th></tr>{rows}</table>")
    };
    let body = format!(r#"<h1>🎯 Цель и вес</h1>
<div class="charts-grid">
 <div class="chart-box"><h3>📈 Динамика веса</h3><canvas id="weightChart"></canvas></div>
 <div class="chart-box"><h3>📊 Дневная норма</h3><canvas id="normChart"></canvas></div>
</div>
<div class="card" style="margin-top:14px">
 <p><b style="color:var(--xmas-red);font-size:20px">{kcal:.0} ккал</b></p>
 <p>Белки <b>{prot:.0} г</b> · Жиры <b>{fat:.0} г</b> · Сахар ≤ <b>{sug:.0} г</b></p>
 <p class="muted">Формула Миффлина — Сан-Жеора. Похудение −15%, набор +12%.</p>
 <p><b>{goal_line}</b></p>
</div>
<div class="card"><h2>⚙️ Настройки</h2>
<form method="post" action="/settings">
 <label>Пол</label>
 <select name="sex"><option value="f"{sf}>Женский</option><option value="m"{sm}>Мужской</option></select>
 <label>Возраст</label><input type="number" name="age" value="{age}" min="10" max="100">
 <label>Рост, см</label><input type="number" name="height" value="{height:.0}" min="100" max="250">
 <label>Текущий вес, кг</label><input type="number" name="weight" value="{weight:.1}" step="0.1" min="30" max="300">
 <label>Активность</label>
 <select name="activity">
  <option value="1.2"{a1}>Малоподвижный</option>
  <option value="1.375"{a2}>Лёгкая (1–3 тренировки/нед)</option>
  <option value="1.55"{a3}>Средняя (3–5 тренировок)</option>
  <option value="1.725"{a4}>Высокая (6–7 тренировок)</option>
 </select>
 <label>Цель</label>
 <select name="goal">
  <option value="lose"{gl}>🔥 Похудение</option>
  <option value="keep"{gk}>⚖️ Поддержание</option>
  <option value="gain"{gg}>💪 Набор массы</option>
 </select>
 <label>Желаемый вес, кг</label>
 <input type="number" name="target_weight" value="{tw:.1}" step="0.1" min="30" max="300">
 <button type="submit" class="primary">💾 Сохранить</button>
</form></div>
<div class="card"><h2>⚖️ Записать вес</h2>
<form method="post" action="/weight">
 <input type="date" name="date" value="{today}">
 <input type="number" name="kg" step="0.1" min="30" max="300" placeholder="Вес, кг" required>
 <button type="submit" class="primary">📝 Записать</button>
</form>
<h2 style="margin-top:16px">📋 История веса</h2>
{hist_html}
</div>"#,
        kcal = tg.kcal, prot = tg.protein, fat = tg.fat, sug = tg.sugar,
        sf = sel(&s.sex, "f"), sm = sel(&s.sex, "m"),
        age = s.age, height = s.height, weight = s.weight, tw = s.target_weight,
        a1 = asel(1.2), a2 = asel(1.375), a3 = asel(1.55), a4 = asel(1.725),
        gl = sel(&s.goal, "lose"), gk = sel(&s.goal, "keep"), gg = sel(&s.goal, "gain"),
        today = today.format("%Y-%m-%d"));

    let js = r#"
fetch('/api/weight').then(r=>r.json()).then(d=>{
  if(d.data.length>0){
    new Chart(document.getElementById('weightChart'),{
      type:'line',
      data:{labels:d.data.map(x=>x[0].slice(5)),
        datasets:[{label:'Вес, кг',data:d.data.map(x=>x[1]),
          borderColor:'#c41e3a',backgroundColor:'rgba(196,30,58,0.1)',
          tension:0.3,fill:true,borderWidth:2,pointRadius:3}]},
      options:{responsive:true,scales:{y:{beginAtZero:false}}}
    });
  }
});
fetch('/api/charts').then(r=>r.json()).then(d=>{
  new Chart(document.getElementById('normChart'),{
    type:'bar',
    data:{labels:['Белки','Жиры','Сахар','Ккал/100'],
      datasets:[{data:[d.protein,d.fat,d.sugar,d.kcal/100],
        backgroundColor:['#0f5132','#d4af37','#c41e3a','#007aff'],
        borderRadius:6}]},
    options:{responsive:true,indexAxis:'y',plugins:{legend:{display:false}}}
  });
});
"#;

    layout("Цель и вес", &body, js)
}

// ===== СРАВНЕНИЕ ПЕРИОДОВ =====
pub fn compare_form(tg: &Targets, today: NaiveDate) -> String {
    let ts = today.format("%Y-%m-%d").to_string();
    let week_ago = (today - chrono::Duration::days(6)).format("%Y-%m-%d").to_string();
    let _ = tg; // норма используется в заголовке карточки
    let body = format!(r#"<h1>📊 Сравнение периодов</h1>
<div class="card">
 <h2>🔍 Выбери два периода</h2>
 <form method="post" action="/compare">
  <label style="color:var(--xmas-green);font-weight:600">Период 1</label>
  <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
   <input type="date" name="from1" value="{week_ago}" required>
   <input type="date" name="to1" value="{ts}" required>
  </div>
  <label style="color:var(--xmas-red);font-weight:600;margin-top:12px">Период 2</label>
  <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px">
   <input type="date" name="from2" value="{ts}" required>
   <input type="date" name="to2" value="{ts}" required>
  </div>
  <button type="submit" class="primary" style="margin-top:14px;width:100%">📊 Сравнить</button>
 </form>
</div>"#);
    layout("Сравнение", &body, "")
}

pub fn compare_result(from1: &str, to1: &str, t1: &Totals, days1: &str,
                      from2: &str, to2: &str, t2: &Totals, days2: &str) -> String {
    let d1 = t1.days.max(1) as f64;
    let d2 = t2.days.max(1) as f64;
    let a1 = t1.kcal / d1;
    let a2 = t2.kcal / d2;
    let diff = a2 - a1;
    let sign = if diff > 0.0 { "↑" } else if diff < 0.0 { "↓" } else { "=" };
    let msg = if diff > 50.0 { "Второй период — больше калорий" }
              else if diff < -50.0 { "Второй период — меньше калорий" }
              else { "Периоды примерно одинаковые" };

    let body = format!(r#"<div class="crumbs"><a href="/compare">← Назад</a></div>
<h1>📊 Результат сравнения</h1>
<div class="charts-grid">
 <div class="chart-box"><h3>Период 1: {from1} – {to1}</h3>
  <p><b>{a1:.0} ккал/день</b> · Б {p1:.0} · Ж {f1:.0} · С {s1:.0}</p>
  <p class="muted">{d1i} дней · {m1} приёмов</p>
 </div>
 <div class="chart-box"><h3>Период 2: {from2} – {to2}</h3>
  <p><b>{a2:.0} ккал/день</b> · Б {p2:.0} · Ж {f2:.0} · С {s2:.0}</p>
  <p class="muted">{d2i} дней · {m2} приёмов</p>
 </div>
</div>
<div class="card" style="margin-top:14px">
 <h2>Разница: {sign} {diffabs:.0} ккал/день</h2>
 <p class="muted">{msg}</p>
</div>
<div class="charts-grid">
 <div class="chart-box"><h3>📈 Калории по дням</h3><canvas id="kcalCompare"></canvas></div>
 <div class="chart-box"><h3>🎯 БЖУ: период 1 vs 2</h3><canvas id="bjuCompare"></canvas></div>
</div>"#,
        from1 = esc(from1), to1 = esc(to1), from2 = esc(from2), to2 = esc(to2),
        a1 = a1, p1 = t1.protein / d1, f1 = t1.fat / d1, s1 = t1.sugar / d1,
        a2 = a2, p2 = t2.protein / d2, f2 = t2.fat / d2, s2 = t2.sugar / d2,
        d1i = t1.days, m1 = t1.meals, d2i = t2.days, m2 = t2.meals,
        sign = sign, diffabs = diff.abs(), msg = msg);

    let js = format!(r#"
const d1 = {days1};
const d2 = {days2};
new Chart(document.getElementById('kcalCompare'),{{
  type:'line',
  data:{{
    labels:[...new Set([...d1.map(x=>x.d),...d2.map(x=>x.d)])].sort(),
    datasets:[
      {{label:'Период 1',data:d1.map(x=>({{x:x.d,y:x.k}})),borderColor:'#0f5132',backgroundColor:'rgba(15,81,50,0.1)',tension:0.3}},
      {{label:'Период 2',data:d2.map(x=>({{x:x.d,y:x.k}})),borderColor:'#c41e3a',backgroundColor:'rgba(196,30,58,0.1)',tension:0.3}}
    ]
  }},
  options:{{responsive:true,scales:{{y:{{beginAtZero:true}}}}}}
}});
new Chart(document.getElementById('bjuCompare'),{{
  type:'bar',
  data:{{
    labels:['Белки/день','Жиры/день','Сахар/день'],
    datasets:[
      {{label:'Период 1',data:[{p1:.0},{f1:.0},{s1:.0}],backgroundColor:'#0f5132',borderRadius:6}},
      {{label:'Период 2',data:[{p2:.0},{f2:.0},{s2:.0}],backgroundColor:'#c41e3a',borderRadius:6}}
    ]
  }},
  options:{{responsive:true,scales:{{y:{{beginAtZero:true}}}}}}
}});
"#, days1 = days1, days2 = days2,
   p1 = t1.protein / d1, f1 = t1.fat / d1, s1 = t1.sugar / d1,
   p2 = t2.protein / d2, f2 = t2.fat / d2, s2 = t2.sugar / d2);

    layout("Результат сравнения", &body, &js)
}