//! Lõi gõ tiếng Việt. Không gọi API hệ điều hành.
//!
//! Host gửi từng phím vào `Engine`, nhận lại `Action`: để phím đi qua,
//! hoặc xóa `del` ký tự rồi chèn `ins`.
#![no_std]
extern crate alloc;
pub mod hotkeys;
mod macros;
mod tables;
use alloc::{string::String, vec::Vec};
pub use macros::MacroTable;
use tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Method { Telex, Vni }

#[derive(Clone, Debug)]
pub struct Options {
    pub method: Method,
    /// true: "hoà", false: "hòa"
    pub modern_tone: bool,
    /// Trả lại chữ gốc khi từ không phải âm tiết tiếng Việt.
    pub restore_invalid: bool,
    pub macros: bool,
    /// cc -> ch, gg -> gi, kk -> kh, nn -> ng, pp -> ph, qq -> qu, tt -> th
    pub quick_consonants: bool,
    pub vietnamese: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { method: Method::Telex, modern_tone: false, restore_invalid: true,
                  macros: true, quick_consonants: false, vietnamese: true }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// Để phím gốc đi tới ứng dụng.
    Pass,
    /// Nuốt phím gốc, xóa `del` ký tự, chèn `ins`.
    /// Với phím ngắt từ, host gửi lại phím đó sau khi chèn.
    Replace { del: usize, ins: String },
}

#[derive(Clone, Copy, Debug)]
struct Letter { base: char, mark: Mark, upper: bool }

struct Expanded { len: usize, short: String }

pub struct Engine {
    pub opt: Options,
    pub table: MacroTable,
    word: Vec<Letter>,
    tone: u8,
    raw: String,
    /// Phím gốc còn khớp với `word` (sai sau khi Backspace).
    raw_ok: bool,
    /// Phần còn lại của từ gõ nguyên văn (sau khi người dùng hủy dấu).
    literal: bool,
    /// Từ quá dài hoặc vừa hoàn tác gõ tắt: không xử lý khi ngắt từ.
    skip_break: bool,
    expanded: Option<Expanded>,
}

const MAX_WORD: usize = 64;

impl Engine {
    pub fn new(opt: Options) -> Self {
        Engine { opt, table: MacroTable::default(), word: Vec::new(), tone: 0, raw: String::new(),
                 raw_ok: true, literal: false, skip_break: false, expanded: None }
    }

    /// Quên từ đang gõ: con trỏ di chuyển, đổi cửa sổ, bấm chuột.
    pub fn reset(&mut self) {
        self.word.clear();
        self.raw.clear();
        self.tone = 0;
        self.raw_ok = true;
        self.literal = false;
        self.skip_break = false;
        self.expanded = None;
    }

    /// Chữ và số.
    pub fn key(&mut self, c: char) -> Action {
        self.expanded = None;
        let before = self.text();
        if self.word.len() >= MAX_WORD { self.literal = true; self.skip_break = true; }
        if self.raw.len() < MAX_WORD * 2 { self.raw.push(c); }
        let upper = c.is_uppercase();
        let k = c.to_ascii_lowercase();
        let done = self.opt.vietnamese && !self.literal && match self.opt.method {
            Method::Telex => self.telex(k, upper),
            Method::Vni => self.vni(k),
        };
        if !done { self.push(k, upper); }
        let after = self.text();
        diff(&before, &after, Some(c))
    }

    /// Dấu cách, Enter, Tab, dấu câu: kết thúc từ.
    /// `undoable`: host có thể xóa ký tự ngắt này bằng một Backspace.
    pub fn word_break(&mut self, undoable: bool) -> Action {
        let shown = self.text();
        let mut act = Action::Pass;
        let mut expanded = None;
        if !shown.is_empty() && !self.skip_break {
            let hit = if self.opt.macros {
                let by_raw = if self.raw_ok { self.table.expand(&self.raw) } else { None };
                by_raw.or_else(|| self.table.expand(&shown))
            } else { None };
            if let Some(full) = hit {
                if undoable {
                    expanded = Some(Expanded { len: full.chars().count(), short: shown.clone() });
                }
                act = Action::Replace { del: shown.chars().count(), ins: full };
            } else if self.opt.vietnamese && self.opt.restore_invalid && self.raw_ok
                && !self.literal && shown != self.raw && self.has_vowel() && !self.complete()
            {
                act = diff(&shown, &self.raw, None);
            }
        }
        self.reset();
        self.expanded = expanded;
        act
    }

    pub fn backspace(&mut self) -> Action {
        if let Some(e) = self.expanded.take() {
            self.reset();
            for c in e.short.chars() { self.push_shown(c); }
            self.literal = true;
            self.skip_break = true;
            return Action::Replace { del: e.len + 1, ins: e.short };
        }
        if self.word.is_empty() { self.reset(); return Action::Pass; }
        let before = self.text();
        let tone_deleted = self.tone_pos() == Some(self.word.len() - 1);
        self.word.pop();
        self.raw_ok = false;
        if tone_deleted || !self.has_vowel() { self.tone = 0; }
        if self.word.is_empty() { self.reset(); return Action::Pass; }
        let after = self.text();
        match diff(&before, &after, None) {
            Action::Replace { del: 1, ins } if ins.is_empty() => Action::Pass,
            a => a,
        }
    }

    /// Chữ đang hiển thị của từ hiện tại.
    pub fn text(&self) -> String {
        let at = if self.tone > 0 { self.tone_pos() } else { None };
        self.word.iter().enumerate()
            .map(|(i, l)| render(l.base, l.mark, if Some(i) == at { self.tone } else { 0 }, l.upper))
            .collect()
    }

    // --- phân tích âm tiết ---

    /// Vị trí (đầu, cuối) của cụm nguyên âm, sau khi trừ "qu" và "gi".
    fn nucleus(&self) -> Option<(usize, usize)> {
        let w = &self.word;
        let v = |i: usize| w.get(i).is_some_and(|l| is_vowel(l.base));
        let mut s = (0..w.len()).find(|&i| v(i))?;
        let prev = if s == 1 { w[0].base } else { ' ' };
        if prev == 'q' && w[s].base == 'u' {
            if !v(s + 1) { return None; }
            s += 1;
        } else if prev == 'g' && w[s].base == 'i' && v(s + 1) {
            s += 1;
        }
        let mut e = s;
        while v(e) { e += 1; }
        Some((s, e))
    }

    fn has_vowel(&self) -> bool { self.word.iter().any(|l| is_vowel(l.base)) }

    /// `exact`: từ đã gõ xong. Ngược lại chấp nhận âm tiết còn gõ dở.
    fn valid(&self, exact: bool) -> bool {
        let w = &self.word;
        let Some((s, e)) = self.nucleus() else { return false };
        let eq = |part: &[Letter], t: &str| part.len() == t.len()
            && part.iter().zip(t.chars()).all(|(l, c)| l.base == c);
        let init = &w[..s];
        if init.iter().any(|l| l.mark == Mark::Stroke) && init.len() > 1 { return false; }
        if !INITIALS.iter().any(|t| eq(init, t)) { return false; }
        let fin = &w[e..];
        if fin.iter().any(|l| l.mark != Mark::None) { return false; }
        if !fin.is_empty() && !FINALS.iter().any(|t| eq(fin, t)) { return false; }
        if exact && self.tone != 0 && self.tone != 1 && self.tone != 5
            && ["c", "ch", "p", "t"].iter().any(|t| eq(fin, t)) { return false; }
        let nuc = &w[s..e];
        NUCLEI.iter().any(|&(t, can, must)| {
            let n = t.chars().count();
            let len_ok = if exact || !fin.is_empty() { nuc.len() == n } else { nuc.len() <= n };
            len_ok && (fin.is_empty() || can) && !(exact && must && fin.is_empty())
                && nuc.iter().zip(t.chars()).all(|(l, c)| {
                    let (b, m) = split_mark(c);
                    l.base == b && (l.mark == m || (!exact && l.mark == Mark::None))
                })
        })
    }

    fn complete(&self) -> bool { self.valid(true) }

    fn tone_pos(&self) -> Option<usize> {
        let (s, e) = match self.nucleus() {
            Some(x) => x,
            None => { let i = self.word.iter().position(|l| is_vowel(l.base))?; (i, i + 1) }
        };
        let w = &self.word;
        if let Some(i) = (s..e).rev().find(|&i| w[i].mark != Mark::None) { return Some(i); }
        let closed = e < w.len();
        Some(match e - s {
            1 => s,
            2 if closed => s + 1,
            2 if self.opt.modern_tone && matches!((w[s].base, w[s + 1].base),
                ('o', 'a') | ('o', 'e') | ('u', 'y')) => s + 1,
            2 => s,
            _ => s + 1,
        })
    }

    // --- áp dụng phím ---

    fn push(&mut self, k: char, upper: bool) {
        if self.opt.vietnamese && self.opt.quick_consonants && !self.literal {
            if let Some(last) = self.word.last() {
                let first = self.word.len() == 1;
                let to = match (last.base, k) {
                    ('c', 'c') => 'h', ('n', 'n') => 'g',
                    ('g', 'g') if first => 'i', ('k', 'k') if first => 'h',
                    ('p', 'p') if first => 'h', ('q', 'q') if first => 'u',
                    ('t', 't') if first => 'h', _ => k,
                };
                self.word.push(Letter { base: to, mark: Mark::None, upper });
                return;
            }
        }
        self.word.push(Letter { base: k, mark: Mark::None, upper });
        if self.opt.vietnamese && !self.literal { self.fix_uo(); }
    }

    fn push_shown(&mut self, c: char) {
        // Chỉ dùng để dựng lại chữ viết tắt; giữ nguyên ký tự.
        let low = c.to_lowercase().next().unwrap_or(c);
        self.word.push(Letter { base: low, mark: Mark::None, upper: low != c });
    }

    /// "ưo" hoặc "uơ" có chữ theo sau thì thành "ươ" (hương, thương).
    fn fix_uo(&mut self) {
        let n = self.word.len();
        if n < 3 { return; }
        let Some((s, _)) = self.nucleus() else { return };
        if s + 1 >= n - 1 { return; }
        let (a, b) = (self.word[s], self.word[s + 1]);
        if a.base == 'u' && b.base == 'o' && (a.mark == Mark::Horn) != (b.mark == Mark::Horn)
            && a.mark != Mark::Circ && b.mark != Mark::Circ {
            self.word[s].mark = Mark::Horn;
            self.word[s + 1].mark = Mark::Horn;
        }
    }

    fn undo(&mut self, k: char, upper: bool) -> bool {
        self.literal = true;
        self.push(k, upper);
        true
    }

    fn set_tone(&mut self, t: u8, k: char, upper: bool) -> bool {
        if !self.valid(false) { return false; }
        if self.tone == t { self.tone = 0; return self.undo(k, upper); }
        self.tone = t;
        true
    }

    fn clear_tone(&mut self) -> bool {
        if self.tone == 0 { return false; }
        self.tone = 0;
        true
    }

    fn stroke(&mut self, k: char, upper: bool) -> bool {
        let Some(f) = self.word.first().copied() else { return false };
        if f.base != 'd' { return false; }
        if f.mark == Mark::Stroke {
            if self.word.len() > 1 && self.has_vowel() && !self.valid(false) { return false; }
            self.word[0].mark = Mark::None;
            return self.undo(k, upper);
        }
        if self.word.len() > 1 && !self.valid(false) { return false; }
        self.word[0].mark = Mark::Stroke;
        true
    }

    /// Dấu mũ cho nguyên âm trong `set` ("a", "e", "o").
    fn circ(&mut self, set: &str, k: char, upper: bool) -> bool {
        let Some((s, e)) = self.nucleus() else { return false };
        let Some(i) = (s..e).rev().find(|&i| set.contains(self.word[i].base)) else { return false };
        let old = self.word[i].mark;
        if old == Mark::Circ {
            if !self.valid(false) { return false; }
            self.word[i].mark = Mark::None; return self.undo(k, upper); }
        let saved = self.word.clone();
        if i > s && self.word[i].base == 'o' && self.word[i - 1].base == 'u' {
            self.word[i - 1].mark = Mark::None; // ươ -> uô
        }
        self.word[i].mark = Mark::Circ;
        if self.valid(false) { return true; }
        self.word = saved;
        false
    }

    /// Dấu móc và dấu trăng. `horn`: cho phép ơ/ư, `breve`: cho phép ă.
    fn hook(&mut self, horn: bool, breve: bool, k: char, upper: bool) -> bool {
        let Some((s, e)) = self.nucleus() else { return false };
        let saved = self.word.clone();
        let at = |w: &[Letter], c: char| (s..e).find(|&i| w[i].base == c);
        let (u, o, a) = (at(&self.word, 'u'), at(&self.word, 'o'), at(&self.word, 'a'));
        let mut plan: [Option<(usize, Mark)>; 2] = [None, None];
        if horn && u == Some(s) && o == Some(s + 1) {
            let init: String = self.word[..s].iter().map(|l| l.base).collect();
            let open = e == s + 2 && e == self.word.len();
            plan[1] = Some((s + 1, Mark::Horn));
            if !(open && matches!(init.as_str(), "" | "h" | "th" | "kh")
                 && self.word[s].mark == Mark::None) {
                plan[0] = Some((s, Mark::Horn));
            }
        } else if breve && a.is_some() && !(horn && u == Some(s) && a == Some(s + 1)) {
            plan[0] = a.map(|i| (i, Mark::Breve));
        } else if horn {
            plan[0] = o.or(u).map(|i| (i, Mark::Horn));
        }
        if plan.iter().all(|p| p.is_none()) { return false; }
        if plan.iter().flatten().all(|&(i, m)| self.word[i].mark == m) {
            if !self.valid(false) { return false; }
            for &(i, _) in plan.iter().flatten() { self.word[i].mark = Mark::None; }
            return self.undo(k, upper);
        }
        for &(i, m) in plan.iter().flatten() { self.word[i].mark = m; }
        if self.valid(false) { return true; }
        self.word = saved;
        false
    }

    fn telex(&mut self, k: char, upper: bool) -> bool {
        match k {
            's' => self.set_tone(1, k, upper),
            'f' => self.set_tone(2, k, upper),
            'r' => self.set_tone(3, k, upper),
            'x' => self.set_tone(4, k, upper),
            'j' => self.set_tone(5, k, upper),
            'z' => self.clear_tone(),
            'd' => self.stroke(k, upper),
            'a' => self.circ("a", k, upper),
            'e' => self.circ("e", k, upper),
            'o' => self.circ("o", k, upper),
            'w' => self.hook(true, true, k, upper) || self.lone_w(upper),
            _ => false,
        }
    }

    /// "w" đứng riêng thành "ư" (tw -> tư).
    fn lone_w(&mut self, upper: bool) -> bool {
        if self.has_vowel() { return false; }
        self.word.push(Letter { base: 'u', mark: Mark::Horn, upper });
        if self.valid(false) { return true; }
        self.word.pop();
        false
    }

    fn vni(&mut self, k: char) -> bool {
        match k {
            '1'..='5' => self.set_tone(k as u8 - b'0', k, false),
            '0' => self.clear_tone(),
            '6' => self.circ("aeo", k, false),
            '7' => self.hook(true, false, k, false),
            '8' => self.hook(false, true, k, false),
            '9' => self.stroke(k, false),
            _ => false,
        }
    }
}

/// So sánh chữ cũ và mới. `typed`: phím vừa gõ, để biết có thể cho phím đi qua.
fn diff(old: &str, new: &str, typed: Option<char>) -> Action {
    let same = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    let del = old.chars().count() - same;
    let ins: String = new.chars().skip(same).collect();
    if let Some(c) = typed {
        if del == 0 && ins.chars().eq(core::iter::once(c)) { return Action::Pass; }
    } else if del == 0 && ins.is_empty() { return Action::Pass; }
    Action::Replace { del, ins }
}
