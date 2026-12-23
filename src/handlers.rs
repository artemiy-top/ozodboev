use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Json, Redirect, Response};
use axum::Form;
use chrono::{Datelike, Local, NaiveDate, Weekday};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::json;
use crate::{calc, db, pages};

pub type AppState = Arc<Mutex<Connection>>;

pub struct AppError(pub String);
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("Ошибка: {}", self.0)).into_response()
    }
}
impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self { AppError(e.to_string()) }
}
impl From<axum::extract::multipart::MultipartError> for AppError {
    fn from(e: axum::extract::multipart::MultipartError) -> Self { AppError(e.to_string()) }
}
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError(e.to_string()) }
}

fn today() -> NaiveDate { Local::now().date_naive() }
fn parse_date(s: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").map_err(|_| AppError(format!("Неверная дата: {s}")))
}
fn html(s: String) -> Response { Html(s).into_response() }
fn back(url: &str) -> Response { Redirect::to(url).into_response() }
fn next_month_first(y: i32, m: u32) -> NaiveDate {
    if m == 12 { NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap() }
    else { NaiveDate::from_ymd_opt(y, m + 1, 1).unwrap() }
}

pub async fn home(State(st): State<AppState>) -> Result<Response, AppError> {
    day(State(st), Path(today().format("%Y-%m-%d").to_string())).await
}

pub async fn day(State(st): State<AppState>, Path(date): Path<String>) -> Result<Response, AppError> {
    let d = parse_date(&date)?;
    let conn = st.lock().unwrap();
    let entries = db::entries_for_day(&conn, &date)?;
    let t = db::totals(&conn, &date, &date)?;
    let products = db::products(&conn)?;
    let s = db::get_settings(&conn)?;
    let tg = calc::targets(&s);
    Ok(html(pages::day(d, &entries, &products, &t, &tg, &s, today())))
}

pub async fn years(State(st): State<AppState>) -> Result<Response, AppError> {
    let conn = st.lock().unwrap();
    let mut ys = db::years(&conn)?;
    let cur = today().year().to_string();
    if !ys.contains(&cur) { ys.insert(0, cur); }
    let mut list = vec![];
    for y in ys {
        let t = db::totals(&conn, &format!("{y}-01-01"), &format!("{y}-12-31"))?;
        list.push((y, t));
    }
    Ok(html(pages::years(&list)))
}

pub async fn year(State(st): State<AppState>, Path(y): Path<i32>) -> Result<Response, AppError> {
    let conn = st.lock().unwrap();
    let mut months = vec![];
    for m in 1..=12u32 {
        let from = NaiveDate::from_ymd_opt(y, m, 1).ok_or(AppError("неверный год".into()))?;
        let to = next_month_first(y, m).pred_opt().unwrap();
        let t = db::totals(&conn, &from.format("%Y-%m-%d").to_string(), &to.format("%Y-%m-%d").to_string())?;
        months.push((m, t));
    }
    let total = db::totals(&conn, &format!("{y}-01-01"), &format!("{y}-12-31"))?;
    Ok(html(pages::year(y, &months, &total)))
}

pub async fn month(State(st): State<AppState>, Path(ym): Path<String>) -> Result<Response, AppError> {
    let (ys, ms) = ym.split_once('-').ok_or(AppError("ожидалось ГГГГ-ММ".into()))?;
    let y: i32 = ys.parse().map_err(|_| AppError("неверный год".into()))?;
    let m: u32 = ms.parse().map_err(|_| AppError("неверный месяц".into()))?;
    let first = NaiveDate::from_ymd_opt(y, m, 1).ok_or(AppError("неверный месяц".into()))?;
    let last = next_month_first(y, m).pred_opt().unwrap();

    let conn = st.lock().unwrap();
    let mut weeks: Vec<(i32, u32, NaiveDate, NaiveDate)> = vec![];
    let mut d = first;
    while d <= last {
        let iw = d.iso_week();
        match weeks.last_mut() {
            Some(w) if w.0 == iw.year() && w.1 == iw.week() => w.3 = d,
            _ => weeks.push((iw.year(), iw.week(), d, d)),
        }
        d = d.succ_opt().unwrap();
    }
    let mut list = vec![];
    for (wy, wn, a, b) in weeks {
        let t = db::totals(&conn, &a.format("%Y-%m-%d").to_string(), &b.format("%Y-%m-%d").to_string())?;
        list.push((wy, wn, a, b, t));
    }
    let total = db::totals(&conn, &first.format("%Y-%m-%d").to_string(), &last.format("%Y-%m-%d").to_string())?;
    Ok(html(pages::month(y, m, &list, &total)))
}

pub async fn week(State(st): State<AppState>, Path(yw): Path<String>) -> Result<Response, AppError> {
    let (ys, ws) = yw.split_once("-W").ok_or(AppError("ожидалось ГГГГ-Wнн".into()))?;
    let y: i32 = ys.parse().map_err(|_| AppError("неверный год".into()))?;
    let w: u32 = ws.parse().map_err(|_| AppError("неверная неделя".into()))?;
    let mon = NaiveDate::from_isoywd_opt(y, w, Weekday::Mon).ok_or(AppError("неверная неделя".into()))?;

    let conn = st.lock().unwrap();
    let mut days = vec![];
    for i in 0..7 {
        let d = mon + chrono::Duration::days(i);
        let ds = d.format("%Y-%m-%d").to_string();
        let t = db::totals(&conn, &ds, &ds)?;
        days.push((d, t));
    }
    let sun = mon + chrono::Duration::days(6);
    let total = db::totals(&conn, &mon.format("%Y-%m-%d").to_string(), &sun.format("%Y-%m-%d").to_string())?;
    Ok(html(pages::week(y, w, &days, &total, today())))
}

pub async fn add(State(st): State<AppState>, mut mp: Multipart) -> Result<Response, AppError> {
    let mut f: HashMap<String, String> = HashMap::new();
    let mut photo: Option<String> = None;

    while let Some(field) = mp.next_field().await? {
        let name = field.name().unwrap_or("").to_string();
        if name == "photo" {
            let fname = field.file_name().unwrap_or("").to_string();
            let data = field.bytes().await?;
            if !fname.is_empty() && !data.is_empty() {
                if data.len() > 10 * 1024 * 1024 { return Err(AppError("Фото больше 10 МБ".into())); }
                let ext = fname.rsplit('.').next().unwrap_or("jpg").to_lowercase();
                let ext = if ["jpg", "jpeg", "png", "webp", "gif"].contains(&ext.as_str()) { ext } else { "jpg".to_string() };
                let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
                let file = format!("{ts}.{ext}");
                std::fs::write(format!("uploads/{file}"), &data)?;
                photo = Some(file);
            }
        } else {
            f.insert(name, field.text().await?);
        }
    }

    let date = f.get("date").cloned().unwrap_or_default();
    parse_date(&date)?;
    let meal_raw = f.get("meal").cloned().unwrap_or_default();
    let meal = if ["breakfast", "lunch", "dinner", "snack"].contains(&meal_raw.as_str()) {
        meal_raw
    } else { "snack".to_string() };

    let num = |k: &str| -> f64 { f.get(k).and_then(|v| v.parse().ok()).unwrap_or(0.0) };
    let pid = num("product") as i64;

    let (name, p, fa, s, k) = if pid > 0 {
        let grams = num("grams").clamp(1.0, 5000.0);
        let pr = {
            let conn = st.lock().unwrap();
            db::product(&conn, pid)?
        }.ok_or(AppError("Продукт не найден".into()))?;
        let g = grams / 100.0;
        (format!("{} — {:.0} г", pr.name, grams), pr.protein * g, pr.fat * g, pr.sugar * g, pr.kcal * g)
    } else {
        (f.get("name").cloned().unwrap_or_default(),
         num("protein").max(0.0), num("fat").max(0.0), num("sugar").max(0.0), num("kcal").max(0.0))
    };
    if name.trim().is_empty() { return Err(AppError("Укажи название продукта".into())); }

    let conn = st.lock().unwrap();
    db::add_entry(&conn, &date, &meal, &name, p, fa, s, k, photo)?;
    Ok(back(&format!("/day/{date}")))
}

#[derive(Deserialize)]
pub struct BackForm { back: String }

pub async fn delete(State(st): State<AppState>, Path(id): Path<i64>,
                    Form(f): Form<BackForm>) -> Result<Response, AppError> {
    let photo = {
        let conn = st.lock().unwrap();
        db::delete_entry(&conn, id)?
    };
    if let Some(p) = photo { let _ = std::fs::remove_file(format!("uploads/{p}")); }
    let to = if f.back.starts_with('/') { f.back } else { "/".to_string() };
    Ok(back(&to))
}

pub async fn settings_get(State(st): State<AppState>) -> Result<Response, AppError> {
    let conn = st.lock().unwrap();
    let s = db::get_settings(&conn)?;
    let tg = calc::targets(&s);
    let hist = db::weight_history(&conn, 30)?;
    Ok(html(pages::settings(&s, &tg, &hist, today())))
}

#[derive(Deserialize)]
pub struct SettingsForm {
    sex: String, age: i64, height: f64, weight: f64,
    activity: f64, goal: String, target_weight: f64,
}

pub async fn settings_post(State(st): State<AppState>,
                           Form(f): Form<SettingsForm>) -> Result<Response, AppError> {
    let s = db::Settings {
        sex: if f.sex == "m" { "m".into() } else { "f".into() },
        age: f.age.clamp(10, 100),
        height: f.height.clamp(100.0, 250.0),
        weight: f.weight.clamp(30.0, 300.0),
        activity: [1.2, 1.375, 1.55, 1.725].iter().cloned()
            .find(|a| (a - f.activity).abs() < 0.001).unwrap_or(1.2),
        goal: match f.goal.as_str() { "lose" | "gain" => f.goal.clone(), _ => "keep".into() },
        target_weight: f.target_weight.clamp(30.0, 300.0),
    };
    let conn = st.lock().unwrap();
    db::save_settings(&conn, &s)?;
    Ok(back("/settings"))
}

#[derive(Deserialize)]
pub struct WeightForm { date: String, kg: f64 }

pub async fn weight_post(State(st): State<AppState>,
                         Form(f): Form<WeightForm>) -> Result<Response, AppError> {
    parse_date(&f.date)?;
    let kg = f.kg.clamp(30.0, 300.0);
    let conn = st.lock().unwrap();
    db::log_weight(&conn, &f.date, kg)?;
    Ok(back("/settings"))
}

pub async fn charts_json(State(st): State<AppState>) -> Result<Json<serde_json::Value>, AppError> {
    let conn = st.lock().unwrap();
    let ds = today().format("%Y-%m-%d").to_string();
    let t = db::totals(&conn, &ds, &ds)?;
    Ok(Json(json!({
        "protein": t.protein, "fat": t.fat, "sugar": t.sugar, "kcal": t.kcal,
    })))
}

pub async fn weight_json(State(st): State<AppState>) -> Result<Json<serde_json::Value>, AppError> {
    let conn = st.lock().unwrap();
    let hist = db::weight_history(&conn, 30)?;
    Ok(Json(json!({ "data": hist })))
}

pub async fn kcal7_json(State(st): State<AppState>) -> Result<Json<serde_json::Value>, AppError> {
    let conn = st.lock().unwrap();
    let data = db::kcal_last_7_days(&conn)?;
    Ok(Json(json!({ "data": data })))
}

pub async fn service_worker() -> impl IntoResponse {
    let content = include_str!("sw.js");
    (
        [("Content-Type", "application/javascript")],
        content,
    )
}

// ===== СРАВНЕНИЕ ПЕРИОДОВ =====
#[derive(Deserialize)]
pub struct CompareForm {
    from1: String, to1: String,
    from2: String, to2: String,
}

pub async fn compare_get(State(st): State<AppState>) -> Result<Response, AppError> {
    let conn = st.lock().unwrap();
    let s = db::get_settings(&conn)?;
    let tg = calc::targets(&s);
    Ok(html(pages::compare_form(&tg, today())))
}

pub async fn compare_post(State(st): State<AppState>,
                          Form(f): Form<CompareForm>) -> Result<Response, AppError> {
    parse_date(&f.from1)?; parse_date(&f.to1)?;
    parse_date(&f.from2)?; parse_date(&f.to2)?;
    let conn = st.lock().unwrap();
    let t1 = db::totals(&conn, &f.from1, &f.to1)?;
    let t2 = db::totals(&conn, &f.from2, &f.to2)?;
    let d1 = db::daily_kcal(&conn, &f.from1, &f.to1)?;
    let d2 = db::daily_kcal(&conn, &f.from2, &f.to2)?;
    // собираем JS-массивы вручную, без serde_json в pages
    let arr = |v: &[(String, f64)]| -> String {
        let items: Vec<String> = v.iter()
            .map(|(d, k)| format!("{{d:'{}',k:{:.0}}}", d[5..].to_string(), k))
            .collect();
        format!("[{}]", items.join(","))
    };
    Ok(html(pages::compare_result(
        &f.from1, &f.to1, &t1, &arr(&d1),
        &f.from2, &f.to2, &t2, &arr(&d2),
    )))
}