use crate::db::Settings;

pub struct Targets {
    pub kcal: f64,
    pub protein: f64,
    pub fat: f64,
    pub sugar: f64,
}

pub fn targets(s: &Settings) -> Targets {
    let bmr = 10.0 * s.weight + 6.25 * s.height - 5.0 * s.age as f64
        + if s.sex == "m" { 5.0 } else { -161.0 };
    let tdee = bmr * s.activity;

    let (kcal, protein_per_kg, fat_pct) = match s.goal.as_str() {
        "lose" => (tdee * 0.85, 1.8, 0.25),
        "gain" => (tdee * 1.12, 2.0, 0.30),
        _ => (tdee, 1.5, 0.28),
    };
    Targets {
        kcal,
        protein: s.weight * protein_per_kg,
        fat: kcal * fat_pct / 9.0,
        sugar: kcal * 0.10 / 4.0,
    }
}

pub fn goal_title(goal: &str) -> &'static str {
    match goal {
        "lose" => "Похудение",
        "gain" => "Набор массы",
        _ => "Поддержание веса",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deficit_works() {
        let s = Settings {
            sex: "f".into(), age: 30, height: 165.0, weight: 65.0,
            activity: 1.375, goal: "keep".into(), target_weight: 60.0,
        };
        let keep = targets(&s);
        let mut s2 = s.clone();
        s2.goal = "lose".into();
        let lose = targets(&s2);
        assert!(lose.kcal < keep.kcal);
        assert!(lose.protein > keep.protein);
    }
}