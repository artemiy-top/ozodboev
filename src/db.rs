use rusqlite::{params, Connection, OptionalExtension};

#[derive(Clone)]
pub struct Entry {
    pub id: i64,
    #[allow(dead_code)]
    pub date: String,
    pub meal: String,
    pub name: String,
    pub protein: f64,
    pub fat: f64,
    pub sugar: f64,
    pub kcal: f64,
    pub photo: Option<String>,
}

pub struct Product {
    pub id: i64,
    pub name: String,
    pub protein: f64,
    pub fat: f64,
    pub sugar: f64,
    pub kcal: f64,
}

#[derive(Clone, Copy, Default)]
pub struct Totals {
    pub protein: f64,
    pub fat: f64,
    pub sugar: f64,
    pub kcal: f64,
    pub meals: i64,
    pub days: i64,
}

#[derive(Clone)]
pub struct Settings {
    pub sex: String,
    pub age: i64,
    pub height: f64,
    pub weight: f64,
    pub activity: f64,
    pub goal: String,
    pub target_weight: f64,
}

pub fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS entries(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            meal TEXT NOT NULL,
            name TEXT NOT NULL,
            protein REAL NOT NULL,
            fat REAL NOT NULL DEFAULT 0,
            sugar REAL NOT NULL,
            kcal REAL NOT NULL,
            photo TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_entries_date ON entries(date);
        CREATE TABLE IF NOT EXISTS products(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            protein REAL NOT NULL,
            fat REAL NOT NULL,
            sugar REAL NOT NULL,
            kcal REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings(
            id INTEGER PRIMARY KEY CHECK(id = 1),
            sex TEXT NOT NULL, age INTEGER NOT NULL,
            height REAL NOT NULL, weight REAL NOT NULL,
            activity REAL NOT NULL, goal TEXT NOT NULL,
            target_weight REAL NOT NULL
        );
        CREATE TABLE IF NOT EXISTS weight_log(
            date TEXT PRIMARY KEY,
            kg REAL NOT NULL
        );
    ")?;

    let n: i64 = conn.query_row("SELECT COUNT(*) FROM products", [], |r| r.get(0))?;
    if n == 0 {
        let list = [
            ("Куриная грудка (варёная)", 31.0, 3.6, 0.0, 165.0),
            ("Рис отварной", 2.7, 0.3, 0.1, 116.0),
            ("Гречка отварная", 3.6, 0.6, 0.4, 110.0),
            ("Яйцо куриное", 12.7, 11.5, 0.7, 157.0),
            ("Творог 5%", 17.0, 5.0, 1.8, 121.0),
            ("Банан", 1.5, 0.3, 12.0, 95.0),
            ("Яблоко", 0.4, 0.2, 10.0, 47.0),
            ("Овсянка на воде", 3.0, 1.7, 0.3, 88.0),
            ("Хлеб белый", 8.0, 3.2, 4.9, 265.0),
            ("Кола", 0.0, 0.0, 10.6, 42.0),
            ("Печенье овсяное", 6.0, 15.0, 40.0, 437.0),
            ("Шоколад молочный", 7.0, 30.0, 52.0, 535.0),
            ("Молоко 2.5%", 2.9, 2.5, 4.7, 52.0),
            ("Лосось", 20.0, 13.0, 0.0, 208.0),
            ("Картофель отварной", 2.0, 0.1, 0.4, 82.0),
            ("Макароны отварные", 3.5, 0.5, 0.4, 112.0),
            ("Сок апельсиновый", 0.7, 0.2, 10.0, 45.0),
            ("Кефир 1%", 3.0, 1.0, 4.0, 40.0),
            ("Масло сливочное", 0.9, 82.5, 0.1, 748.0),
            ("Сыр твёрдый", 25.0, 30.0, 0.5, 380.0),
            ("Говядина (варёная)", 26.0, 15.0, 0.0, 254.0),
            ("Огурец", 0.8, 0.1, 1.8, 15.0),
            ("Помидор", 1.1, 0.2, 2.6, 20.0),
        ];
        for (name, p, f, s, k) in list {
            conn.execute(
                "INSERT INTO products(name,protein,fat,sugar,kcal) VALUES(?1,?2,?3,?4,?5)",
                params![name, p, f, s, k],
            )?;
        }
    }

    let n: i64 = conn.query_row("SELECT COUNT(*) FROM settings", [], |r| r.get(0))?;
    if n == 0 {
        conn.execute(
            "INSERT INTO settings(id,sex,age,height,weight,activity,goal,target_weight)
             VALUES(1,'f',30,165,65,1.375,'keep',65)", [],
        )?;
    }
    Ok(())
}

pub fn add_entry(conn: &Connection, date: &str, meal: &str, name: &str,
                 protein: f64, fat: f64, sugar: f64, kcal: f64, photo: Option<String>) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO entries(date,meal,name,protein,fat,sugar,kcal,photo) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![date, meal, name, protein, fat, sugar, kcal, photo],
    )?;
    Ok(())
}

pub fn entries_for_day(conn: &Connection, date: &str) -> rusqlite::Result<Vec<Entry>> {
    let mut st = conn.prepare(
        "SELECT id,date,meal,name,protein,fat,sugar,kcal,photo FROM entries WHERE date=?1 ORDER BY id")?;
    let rows = st.query_map(params![date], |r| Ok(Entry {
        id: r.get(0)?, date: r.get(1)?, meal: r.get(2)?, name: r.get(3)?,
        protein: r.get(4)?, fat: r.get(5)?, sugar: r.get(6)?, kcal: r.get(7)?, photo: r.get(8)?,
    }))?;
    rows.collect()
}

pub fn delete_entry(conn: &Connection, id: i64) -> rusqlite::Result<Option<String>> {
    let photo: Option<String> = conn
        .query_row("SELECT photo FROM entries WHERE id=?1", params![id], |r| r.get(0))
        .optional()?;
    conn.execute("DELETE FROM entries WHERE id=?1", params![id])?;
    Ok(photo)
}

pub fn totals(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<Totals> {
    conn.query_row(
        "SELECT COALESCE(SUM(protein),0), COALESCE(SUM(fat),0), COALESCE(SUM(sugar),0),
                COALESCE(SUM(kcal),0), COUNT(*), COUNT(DISTINCT date)
         FROM entries WHERE date BETWEEN ?1 AND ?2",
        params![from, to],
        |r| Ok(Totals {
            protein: r.get(0)?, fat: r.get(1)?, sugar: r.get(2)?,
            kcal: r.get(3)?, meals: r.get(4)?, days: r.get(5)?,
        }),
    )
}

// калории по дням для графика сравнения
pub fn daily_kcal(conn: &Connection, from: &str, to: &str) -> rusqlite::Result<Vec<(String, f64)>> {
    let mut st = conn.prepare(
        "SELECT date, SUM(kcal) FROM entries WHERE date BETWEEN ?1 AND ?2 GROUP BY date ORDER BY date")?;
    let rows = st.query_map(params![from, to], |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}

pub fn years(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut st = conn.prepare("SELECT DISTINCT substr(date,1,4) FROM entries ORDER BY 1 DESC")?;
    let rows = st.query_map([], |r| r.get::<_, String>(0))?;
    rows.collect()
}

pub fn products(conn: &Connection) -> rusqlite::Result<Vec<Product>> {
    let mut st = conn.prepare("SELECT id,name,protein,fat,sugar,kcal FROM products ORDER BY name")?;
    let rows = st.query_map([], |r| Ok(Product {
        id: r.get(0)?, name: r.get(1)?, protein: r.get(2)?, fat: r.get(3)?,
        sugar: r.get(4)?, kcal: r.get(5)?,
    }))?;
    rows.collect()
}

pub fn product(conn: &Connection, id: i64) -> rusqlite::Result<Option<Product>> {
    conn.query_row(
        "SELECT id,name,protein,fat,sugar,kcal FROM products WHERE id=?1",
        params![id],
        |r| Ok(Product {
            id: r.get(0)?, name: r.get(1)?, protein: r.get(2)?, fat: r.get(3)?,
            sugar: r.get(4)?, kcal: r.get(5)?,
        }),
    ).optional()
}

pub fn get_settings(conn: &Connection) -> rusqlite::Result<Settings> {
    conn.query_row(
        "SELECT sex,age,height,weight,activity,goal,target_weight FROM settings WHERE id=1",
        [],
        |r| Ok(Settings {
            sex: r.get(0)?, age: r.get(1)?, height: r.get(2)?, weight: r.get(3)?,
            activity: r.get(4)?, goal: r.get(5)?, target_weight: r.get(6)?,
        }),
    )
}

pub fn save_settings(conn: &Connection, s: &Settings) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE settings SET sex=?1,age=?2,height=?3,weight=?4,activity=?5,goal=?6,target_weight=?7 WHERE id=1",
        params![s.sex, s.age, s.height, s.weight, s.activity, s.goal, s.target_weight],
    )?;
    Ok(())
}

pub fn log_weight(conn: &Connection, date: &str, kg: f64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO weight_log(date,kg) VALUES(?1,?2) ON CONFLICT(date) DO UPDATE SET kg=?2",
        params![date, kg],
    )?;
    conn.execute("UPDATE settings SET weight=?1 WHERE id=1", params![kg])?;
    Ok(())
}

pub fn weight_history(conn: &Connection, limit: i64) -> rusqlite::Result<Vec<(String, f64)>> {
    let mut st = conn.prepare("SELECT date,kg FROM weight_log ORDER BY date ASC LIMIT ?1")?;
    let rows = st.query_map(params![limit], |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}

pub fn kcal_last_7_days(conn: &Connection) -> rusqlite::Result<Vec<(String, f64)>> {
    let mut st = conn.prepare(
        "SELECT date, COALESCE(SUM(kcal),0) FROM entries
         WHERE date BETWEEN date('now', '-6 days') AND date('now')
         GROUP BY date ORDER BY date")?;
    let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    rows.collect()
}