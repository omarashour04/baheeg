//! Franco-Arabic lines, grouped by situation (data shared with the Python buddy's phrases.py).
use std::collections::HashMap;

pub struct Phrases {
    bank: HashMap<String, Vec<String>>,
    bags: HashMap<String, Vec<usize>>,
    recent: Vec<(f64, String)>,
    pub name: String,
}

impl Phrases {
    pub fn new(name: &str, extra: &[std::path::PathBuf]) -> Self {
        let mut bank: HashMap<String, Vec<String>> = serde_json::from_str(include_str!("phrases.json")).unwrap_or_default();
        // optional own lines: "category: text" per line, plain lines go to "idle"
        for p in extra {
            if let Ok(t) = std::fs::read_to_string(p) {
                for l in t.trim_start_matches('\u{feff}').lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
                    match l.split_once(':') {
                        Some((c, txt)) if bank.contains_key(c.trim()) && !txt.trim().is_empty() => {
                            bank.get_mut(c.trim()).unwrap().push(txt.trim().to_string())
                        }
                        _ => bank.entry("idle".into()).or_default().push(l.to_string()),
                    }
                }
            }
        }
        Self { bank, bags: HashMap::new(), recent: vec![], name: name.to_string() }
    }

    /// A shuffled bag per category; skips lines said in the last 10 minutes.
    pub fn pick(&mut self, cat: &str, now: f64) -> String {
        let Some(items) = self.bank.get(cat) else { return String::new() };
        if items.is_empty() {
            return String::new();
        }
        self.recent.retain(|r| now - r.0 < 600.0);
        let bag = self.bags.entry(cat.to_string()).or_default();
        if bag.is_empty() || bag.iter().any(|&i| i >= items.len()) {
            *bag = (0..items.len()).collect();
            fastrand::shuffle(bag);
        }
        for _ in 0..bag.len() {
            let i = bag.remove(0);
            if items.len() > 3 && self.recent.iter().any(|r| r.1 == items[i]) {
                bag.push(i);
                continue;
            }
            self.recent.push((now, items[i].clone()));
            return items[i].replace("{name}", &self.name);
        }
        items[fastrand::usize(..items.len())].replace("{name}", &self.name)
    }

    /// pick() with one %d / %s filled in
    pub fn pick_fmt(&mut self, cat: &str, now: f64, arg: &str) -> String {
        let l = self.pick(cat, now);
        let l = l.replacen("%d", arg, 1);
        l.replacen("%s", arg, 1)
    }
}
