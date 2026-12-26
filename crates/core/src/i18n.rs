//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Interface languages the shell ships in. English is the source; the others are mapped from it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Lang {
    #[default]
    En,
    Pl,
    Zh,
}

static CURRENT: AtomicU8 = AtomicU8::new(0); // 0 En, 1 Pl, 2 Zh

pub fn set_lang(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}
pub fn lang() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Pl,
        2 => Lang::Zh,
        _ => Lang::En,
    }
}

/// Back-compat: switch Polish on or off (anything else falls back to English).
pub fn set_polish(on: bool) {
    set_lang(if on { Lang::Pl } else { Lang::En });
}
pub fn polish() -> bool {
    lang() == Lang::Pl
}

fn table(lang: Lang) -> &'static HashMap<&'static str, &'static str> {
    static PL: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static ZH: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    match lang {
        Lang::Pl => PL.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect()),
        Lang::Zh => ZH.get_or_init(|| include_str!("zh.txt").lines().filter_map(|l| l.split_once(" = ")).collect()),
        Lang::En => unreachable!("English needs no table"),
    }
}

pub fn tr(en: &'static str) -> &'static str {
    match lang() {
        Lang::Pl => table(Lang::Pl).get(en).copied().unwrap_or(en),
        Lang::Zh => table(Lang::Zh).get(en).copied().unwrap_or(en),
        Lang::En => en,
    }
}
pub fn known(en: &str) -> bool {
    match lang() {
        Lang::En => true,
        Lang::Pl => table(Lang::Pl).contains_key(en),
        Lang::Zh => table(Lang::Zh).contains_key(en),
    }
}

/// `n` of something, with language-specific plural forms:
/// `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = match lang() {
        Lang::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Lang::Zh => zh_noun(one).unwrap_or(many),
        Lang::En => {
            if n == 1 { one } else { many }
        }
    };
    format!("{n} {word}")
}

/// Chinese measure words for the countable nouns passed to `plural`, keyed by the English singular.
fn zh_noun(one: &str) -> Option<&'static str> {
    static ZH: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    ZH.get_or_init(|| {
        HashMap::from([
            ("day", "天"),
            ("window", "个窗口"),
            ("agent waits for you", "个代理等待你"),
            ("agent at work", "个代理工作中"),
            ("item", "项"),
            ("character", "个字符"),
            ("account with limits", "个有额度的账户"),
            ("reset left to use", "次可用额度"),
        ])
    })
    .get(one)
    .copied()
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const DAYS_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const SHORT_ZH: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];

pub fn weekday(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => DAYS_PL[w % 7],
        Lang::Zh => DAYS_ZH[w % 7],
        Lang::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match lang() {
        Lang::Pl => SHORT_PL[w % 7],
        Lang::Zh => SHORT_ZH[w % 7],
        Lang::En => &DAYS[w % 7][..3],
    }
}
/// Calendar title: `December 2026` / `Grudzień 2026` / `2026年12月`.
pub fn month_year(y: i32, m: u8) -> String {
    let i = (m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Zh => format!("{y}年{}", MONTHS_ZH[i]),
        Lang::Pl => format!("{} {y}", MONTHS_PL_NOM[i]),
        Lang::En => format!("{} {y}", MONTHS[i]),
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `周四, 12月24日`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match lang() {
        Lang::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Lang::Zh => format!("{}, {}月{}日", weekday(d.weekday()), d.m, d.d),
        Lang::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_lang(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_lang(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }

    #[test]
    fn chinese_dates_and_plural() {
        set_lang(Lang::Zh);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "周四, 12月24日");
        assert_eq!(month_year(2026, 12), "2026年12月");
        assert_eq!(weekday_short(0), "一");
        assert_eq!(plural(5, "window", "windows", ["okno", "okna", "okien"]), "5 个窗口");
        set_lang(Lang::En);
    }
}
