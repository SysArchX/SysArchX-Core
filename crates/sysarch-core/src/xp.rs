pub fn level_for_xp(xp: i64) -> i64 {
    // gentle curve: level grows with sqrt
    // lvl 1:0, 2:100, 3:250, 5:700, 8:1800, 12:4200, 20:10000, 30:22500
    let mut level = 1i64;
    loop {
        let need = xp_needed_for_level(level + 1);
        if xp >= need { level += 1; } else { break; }
        if level > 999 { break; }
    }
    level
}

pub fn xp_needed_for_level(level: i64) -> i64 {
    if level <= 1 { return 0; }
    // quadratic-ish: 25 * (level-1)^2
    let n = level - 1;
    25 * n * n
}

pub fn xp_for_next(xp: i64) -> (i64, i64, i64) {
    let lvl = level_for_xp(xp);
    let cur_base = xp_needed_for_level(lvl);
    let next_base = xp_needed_for_level(lvl + 1);
    let in_level = xp - cur_base;
    let span = (next_base - cur_base).max(1);
    (lvl, in_level, span)
}

pub fn streak_bonus(streak: i64) -> i64 {
    if streak >= 30 { 50 }
    else if streak >= 14 { 30 }
    else if streak >= 7 { 20 }
    else if streak >= 3 { 10 }
    else { 0 }
}

pub fn task_xp() -> i64 { 15 }
pub fn note_xp() -> i64 { 5 }
pub fn diary_xp() -> i64 { 8 }
pub fn challenge_xp() -> i64 { 25 }
