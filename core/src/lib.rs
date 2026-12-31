//! Lõi gõ tiếng Việt. Không gọi API hệ điều hành.
//!
//! Host gửi từng phím vào `Engine`, nhận lại `Action`: để phím đi qua,
//! hoặc xóa `del` ký tự rồi chèn `ins`.
#![no_std]
extern crate alloc;
pub mod charset;
pub mod hotkeys;
pub mod lists;
mod macros;
mod method;
pub mod release;
pub mod rtf;
mod tables;
use alloc::{string::{String, ToString}, vec::Vec};
pub use charset::Charset;
pub use macros::MacroTable;
pub use method::{Func, Keymap, Method, FUNCS};
use tables::*;

#[derive(Clone, Debug)]
pub struct Options {
    pub keymap: Keymap,
    pub charset: Charset,
    pub vietnamese: bool,
    /// true: "hoà", false: "hòa"
    pub modern_tone: bool,
    /// Chỉ bỏ dấu khi từ là âm tiết tiếng Việt.
    pub spell: bool,
    /// Trả lại chữ gốc khi từ không phải âm tiết tiếng Việt.
    pub restore_invalid: bool,
    /// Bỏ dấu ở vị trí bất kỳ trong từ. false: dấu phụ phải gõ ngay sau chữ.
    pub free_marking: bool,
    /// Chấp nhận f, j, w, z và cụm phụ âm trong tên riêng (kr, pl...).
    pub loose_initials: bool,
    /// Phím [ ] thành ơ ư.
    pub brackets: bool,
    pub macros: bool,
    pub macros_always: bool,
    pub macros_case: bool,
    /// cc -> ch, gg -> gi, kk -> kh, nn -> ng, pp -> ph, qq -> qu, tt -> th
    pub quick_consonants: bool,
    /// f -> ph, j -> gi, w -> qu
    pub quick_start: bool,
    /// g -> ng, h -> nh, k -> ch ở cuối từ
    pub quick_end: bool,
    /// viêt -> viết: từ kết thúc bằng c, ch, p, t mà chưa có dấu
    pub auto_sac: bool,
    /// Tốc ký: rút gọn phụ âm đầu, phụ âm cuối và vần ghép.
    pub shorthand: bool,
    pub auto_cap: bool,
    /// Hai dấu cách thành ". "
    pub double_space: bool,
    /// Đổi hỏi thành ngã và ngược lại khi âm tiết đã gõ không có thật.
    pub fix_tone: bool,
    /// Giữ nguyên từ trong `Engine::keep`.
    pub keep_words: bool,
    /// Trả lại phím đã gõ khi từ có trong `Engine::english` và chữ đang hiện không phải âm tiết tiếng Việt.
    pub english: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { keymap: Method::Telex.keymap(), charset: Charset::Unicode, vietnamese: true, modern_tone: true,
                  spell: true, restore_invalid: true, free_marking: true, loose_initials: false, brackets: false,
                  macros: true, macros_always: true, macros_case: true, quick_consonants: false, quick_start: false,
                  quick_end: false, auto_sac: false, shorthand: false, auto_cap: false, double_space: false, fix_tone: false, keep_words: true, english: true }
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

/// Từ vừa gõ xong, để gõ tiếp khi người dùng xóa dấu cách ngay sau nó.
struct Closed { word: Vec<Letter>, tone: u8, raw: String, raw_ok: bool, literal: bool }

struct Expanded { len: usize, short: String }

pub struct Engine {
    pub opt: Options,
    pub table: MacroTable,
    /// Bảng có sẵn (viết tắt khi nhắn tin, ký hiệu), dùng sau bảng của người dùng.
    pub extra: MacroTable,
    closed: Option<Closed>,
    /// Từ vừa kết thúc có dấu nhưng sai chính tả.
    pub misspelt: bool,
    /// Từ người dùng muốn giữ nguyên như phím đã gõ, chữ thường, đã sắp xếp.
    pub keep: Vec<String>,
    /// Từ tiếng Anh hay bị kiểu gõ làm sai, chữ thường, đã sắp xếp, mỗi dòng một từ.
    pub english: &'static str,
    /// Phần đứng trước từ hiện tại, khi có chữ viết tắt chứa dấu câu ("n/c").
    prefix: String,
    /// 1: vừa hết câu; 2: đã có dấu cách hoặc xuống dòng, chữ sau sẽ viết hoa.
    sentence: u8,
    spaced: bool,
    /// Phím sau giữ nguyên (VIQR "\\").
    escaped: bool,
    /// Chữ cuối do một phím gõ thẳng ra (w -> ư): gõ lại phím đó thì trả về phím gốc.
    direct: Option<char>,
    word: Vec<Letter>,
    tone: u8,
    raw: String,
    /// Phím gốc còn khớp với `word` (sai sau khi Backspace).
    raw_ok: bool,
    /// Phần còn lại của từ gõ nguyên văn (sau khi người dùng hủy dấu).
    literal: bool,
    /// Từ quá dài: không xử lý khi ngắt từ.
    skip_break: bool,
    /// Vừa hoàn tác gõ tắt: giữ chữ viết tắt cho tới khi người dùng sửa nó.
    undone: bool,
    expanded: Option<Expanded>,
}

const MAX_WORD: usize = 64;

impl Engine {
    pub fn new(opt: Options) -> Self {
        Engine { opt, table: MacroTable::default(), extra: MacroTable::default(), closed: None, misspelt: false, keep: Vec::new(), english: "", prefix: String::new(), sentence: 0, spaced: false,
                 escaped: false, direct: None, word: Vec::new(), tone: 0, raw: String::new(),
                 raw_ok: true, literal: false, skip_break: false, undone: false, expanded: None }
    }

    /// Quên từ đang gõ: con trỏ di chuyển, đổi cửa sổ, bấm chuột.
    pub fn reset(&mut self) {
        self.clear_word();
        self.closed = None;
        self.prefix.clear();
        self.sentence = 0;
        self.spaced = false;
    }
    fn clear_word(&mut self) {
        self.word.clear();
        self.raw.clear();
        self.tone = 0;
        self.raw_ok = true;
        self.literal = false;
        self.skip_break = false;
        self.undone = false;
        self.escaped = false;
        self.direct = None;
        self.expanded = None;
    }

    /// Chữ và số.
    pub fn key(&mut self, typed: char) -> Action {
        self.expanded = None;
        self.closed = None;
        self.spaced = false;
        let before = self.shown();
        self.undone = false;
        let mut c = typed;
        if self.opt.auto_cap && self.sentence == 2 && self.word.is_empty() { c = c.to_ascii_uppercase(); }
        self.sentence = 0;
        self.input(c);
        diff(&before, &self.shown(), Some(typed))
    }

    /// Dấu câu có thể là phím bỏ dấu của kiểu gõ. None: hãy gọi `word_break`.
    pub fn punct(&mut self, c: char) -> Option<Action> {
        if !self.opt.vietnamese || self.literal { return None; }
        let f = self.func(c)?;
        if !self.escaped && !matches!(f, Func::Escape | Func::Ins(_)) && !self.has_vowel() { return None; }
        let before = self.shown();
        let raw = self.raw.len();
        if self.escaped { self.escaped = false; return None; }
        self.raw.push(c);
        if !self.apply(f, c, false) { self.raw.truncate(raw); return None; }
        self.expanded = None;
        self.closed = None;
        self.sentence = 0;
        Some(diff(&before, &self.shown(), Some(c)))
    }

    fn func(&self, c: char) -> Option<Func> {
        self.opt.keymap.get(c).or(match c { '[' if self.opt.brackets => Some(Func::Ins('ơ')), ']' if self.opt.brackets => Some(Func::Ins('ư')), _ => None })
    }

    fn input(&mut self, c: char) {
        if self.word.len() >= MAX_WORD { self.literal = true; self.skip_break = true; }
        if self.raw.len() < MAX_WORD * 2 { self.raw.push(c); }
        let upper = c.is_uppercase();
        let k = c.to_ascii_lowercase();
        let escaped = core::mem::take(&mut self.escaped);
        let done = self.opt.vietnamese && !self.literal && !escaped
            && self.func(k).is_some_and(|f| self.apply(f, k, upper));
        if !done { self.push(k, upper); }
    }

    /// Dấu cách, Enter, Tab, dấu câu: kết thúc từ. Host gửi `c` sau khi áp dụng kết quả.
    pub fn word_break(&mut self, c: char) -> Action {
        let cs = self.opt.charset;
        let shown = self.text();
        let full = self.prefix.clone() + &shown;
        let more = full.clone() + &c.to_string();
        let hold = !c.is_whitespace() && (self.table.has_prefix(&more) || self.opt.vietnamese && self.extra.has_prefix(&more));
        let macros = self.opt.macros && (self.opt.vietnamese || self.opt.macros_always);
        let mut act = Action::Pass;
        let mut expanded = None;
        let mut after = shown.clone();
        self.misspelt = self.opt.vietnamese && !self.literal && self.has_vowel() && shown != self.raw && !self.complete()
            && self.word.iter().any(|l| l.mark != Mark::None) | (self.tone > 0);
        if !full.is_empty() && !self.skip_break && !self.undone {
            let look = |t: &str| if macros { self.table.expand(t, self.opt.macros_case) } else { None }
                .or_else(|| if self.opt.vietnamese { self.extra.expand(t, self.opt.macros_case) } else { None });
            let mut hit = None;
            let mut used = None;
            if !hold {
                for (pre, word) in [(self.prefix.as_str(), full.as_str()), ("", shown.as_str())] {
                    hit = if self.raw_ok { look(&(String::from(pre) + &self.raw)) } else { None }.or_else(|| look(word));
                    if hit.is_some() { used = Some(String::from(word)); break; }
                }
            }
            let mut sac = None;
            if let (Some(ins), Some(short)) = (hit, used) {
                let ins = charset::encode(&ins, cs);
                // Enter và Tab không xóa được bằng một Backspace nên không cho hoàn tác.
                expanded = (!matches!(c, '\n' | '\t')).then(|| Expanded { len: ins.chars().count(), short: short.clone() });
                act = Action::Replace { del: charset::encode(&short, cs).chars().count(), ins };
                after.clear();
                self.prefix.clear();
            } else if self.opt.vietnamese && self.opt.english && self.raw_ok && shown != self.raw
                && (!self.complete() || split_tones(&self.raw)) && has_line(self.english, &self.raw.to_lowercase()) {
                // Cả khi phím gõ đôi đã hủy dấu và làm mất một chữ: "different" -> "diferent".
                sac = Some(self.raw.clone());
            } else if self.opt.vietnamese && !self.literal && !shown.is_empty() {
                let keep = self.opt.keep_words && self.raw_ok && shown != self.raw
                    && self.keep.binary_search(&self.raw.to_lowercase()).is_ok();
                if keep || self.opt.spell && self.opt.restore_invalid && self.raw_ok && shown != self.raw
                    && self.has_vowel() && !self.complete() { sac = Some(self.raw.clone()); }
                else if self.opt.fix_tone && matches!(self.tone, 3 | 4) && lists::WRONG_TONE.contains(&shown.to_lowercase().as_str()) {
                    self.tone = 7 - self.tone;
                    sac = Some(self.text());
                }
                else if (self.opt.auto_sac || self.opt.shorthand) && self.tone == 0 && self.ends_stop() && self.complete() {
                    self.tone = 1;
                    sac = Some(self.text());
                }
            }
            if let Some(new) = sac {
                act = diff(&charset::encode(&shown, cs), &charset::encode(&new, cs), None);
                after = new;
            }
        }
        let had_word = !shown.is_empty() || expanded.is_some();
        if self.opt.double_space && c == ' ' && self.spaced && !had_word {
            act = Action::Replace { del: 1, ins: ".".into() };
            self.sentence = 1;
        }
        self.spaced = c == ' ' && had_word;
        self.sentence = match c {
            '.' | '?' | '!' => 1,
            '\n' => 2,
            ' ' | '"' | '\'' | ')' if self.sentence > 0 => if c == ' ' { 2 } else { self.sentence },
            _ => 0,
        };
        self.prefix = if hold { core::mem::take(&mut self.prefix) + &after + &c.to_string() } else { String::new() };
        // Còn đúng chữ của lõi trong ứng dụng thì nhớ lại, để xóa dấu cách rồi bỏ dấu tiếp.
        let keep = !matches!(c, '\n' | '\t') && !self.word.is_empty() && !self.skip_break && !self.undone && after == self.text();
        let closed = keep.then(|| Closed { word: core::mem::take(&mut self.word), tone: self.tone, raw: core::mem::take(&mut self.raw),
            raw_ok: self.raw_ok, literal: self.literal });
        self.clear_word();
        self.closed = closed;
        self.expanded = expanded;
        act
    }

    pub fn backspace(&mut self) -> Action {
        self.sentence = 0;
        self.spaced = false;
        if let Some(e) = self.expanded.take() {
            self.reset();
            for c in e.short.chars() { self.push_shown(c); }
            self.literal = true;
            self.undone = true;
            return Action::Replace { del: e.len + 1, ins: charset::encode(&e.short, self.opt.charset) };
        }
        if let (true, Some(c)) = (self.word.is_empty(), self.closed.take()) {
            self.clear_word();
            (self.word, self.tone, self.raw, self.raw_ok, self.literal) = (c.word, c.tone, c.raw, c.raw_ok, c.literal);
            return Action::Pass;
        }
        if self.word.is_empty() { self.reset(); return Action::Pass; }
        let before = self.shown();
        let tone_deleted = self.tone_pos() == Some(self.word.len() - 1);
        // Sửa chữ viết tắt vừa hoàn tác: từ đó lại được bung và bỏ dấu như thường.
        if core::mem::take(&mut self.undone) { self.literal = false; }
        self.word.pop();
        self.raw_ok = false;
        self.direct = None;
        if tone_deleted || !self.has_vowel() { self.tone = 0; }
        let after = self.shown();
        if self.word.is_empty() { self.clear_word(); }
        match diff(&before, &after, None) {
            Action::Replace { del: 1, ins } if ins.is_empty() => Action::Pass,
            a => a,
        }
    }

    /// Trả từ đang gõ về đúng các phím đã gõ.
    pub fn restore_raw(&mut self) -> Action {
        if !self.raw_ok || self.word.is_empty() { return Action::Pass; }
        let before = self.shown();
        let raw = self.raw.clone();
        self.word.clear();
        self.tone = 0;
        for c in raw.chars() { self.push_shown(c); }
        self.literal = true;
        diff(&before, &self.shown(), None)
    }

    /// Chữ đang hiển thị của từ hiện tại, dạng Unicode.
    pub fn text(&self) -> String {
        let at = if self.tone > 0 { self.tone_pos() } else { None };
        self.word.iter().enumerate()
            .map(|(i, l)| compose(l.base, l.mark, if Some(i) == at { self.tone } else { 0 }, l.upper))
            .collect()
    }
    /// Chữ thật sự nằm trong ứng dụng, theo bảng mã đang chọn.
    pub fn shown(&self) -> String { charset::encode(&self.text(), self.opt.charset) }

    fn ends_stop(&self) -> bool {
        let n = self.word.len();
        let b = |i: usize| self.word[n - i].base;
        n > 1 && (matches!(b(1), 'c' | 'p' | 't') || b(1) == 'h' && b(2) == 'c')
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
        let loose = self.opt.loose_initials;
        if init.iter().any(|l| l.mark == Mark::Stroke) && init.len() > 1 && !loose { return false; }
        if !INITIALS.iter().any(|t| eq(init, t)) && !(loose && LOOSE_INITIALS.iter().any(|t| eq(init, t))) { return false; }
        let fin = &w[e..];
        if fin.iter().any(|l| l.mark != Mark::None) { return false; }
        // "k" cuối chỉ có trong tên riêng như Đắk Lắk.
        let k_end = eq(fin, "k") && e == s + 1 && w[s].base == 'a' && (!exact || w[s].mark == Mark::Breve);
        if !fin.is_empty() && !k_end && !FINALS.iter().any(|t| eq(fin, t)) { return false; }
        if exact && self.tone != 0 && self.tone != 1 && self.tone != 5
            && ["c", "ch", "p", "t", "k"].iter().any(|t| eq(fin, t)) { return false; }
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
    /// Có được bỏ dấu cho từ này không.
    fn ok(&self) -> bool { if self.opt.spell { self.valid(false) } else { self.has_vowel() } }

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
        self.direct = None;
        let vi = self.opt.vietnamese && !self.literal;
        if vi && self.opt.quick_consonants {
            if let Some(last) = self.word.last() {
                let first = self.word.len() == 1;
                let fin = !self.opt.shorthand; // tốc ký dùng "cc", "nn" cuối từ cho vần ghép
                let to = match (last.base, k) {
                    ('c', 'c') if first || fin => 'h', ('n', 'n') if first || fin => 'g',
                    ('g', 'g') if first => 'i', ('k', 'k') if first => 'h',
                    ('p', 'p') if first => 'h', ('q', 'q') if first => 'u',
                    ('t', 't') if first => 'h', _ => k,
                };
                if to != k { self.word.push(Letter { base: to, mark: Mark::None, upper }); return; }
            }
        }
        self.word.push(Letter { base: k, mark: Mark::None, upper });
        if vi { self.short_start(); if !self.short_end() { self.fix_uo(); } }
    }

    /// Phụ âm đầu viết gọn, bung ra khi gõ nguyên âm đầu tiên.
    fn short_start(&mut self) {
        let n = self.word.len();
        let (o, full) = (&self.opt, self.opt.shorthand);
        if !(o.quick_start || full) || n < 2 || !is_vowel(self.word[n - 1].base) { return; }
        let v = self.word[n - 1].base;
        let front = matches!(v, 'e' | 'i');
        let head: String = self.word[..n - 1].iter().map(|l| l.base).collect();
        let to = match head.as_str() {
            "f" => "ph", "j" if v == 'i' => "g", "j" => "gi", "w" => "qu",
            "z" if full => "d", "q" if full && v != 'u' => "qu", "k" if full && matches!(v, 'a' | 'o' | 'u') => "kh",
            "c" if full && front => "k", "g" if full && v == 'e' => "gh", "ng" if full && front => "ngh",
            _ => return,
        };
        self.swap(0, n - 1, to, Mark::None);
    }

    /// Phụ âm cuối viết gọn và vần tốc ký, bung ra ngay khi gõ chữ cuối. true: đã bung vần ghép.
    fn short_end(&mut self) -> bool {
        let full = self.opt.shorthand;
        if !(self.opt.quick_end || full) { return false; }
        let n = self.word.len();
        let Some((s, _)) = self.nucleus() else { return false };
        if n < 2 || n - 1 <= s { return false; }
        let saved = self.word.clone();
        let k = self.word[n - 1].base;
        let body: String = self.word[s..n - 1].iter().map(|l| l.base).collect();
        let single = body.chars().count() == 1;
        // Vần ghép: chữ cuối riêng (d l v, và f s z j w nếu kiểu gõ không dùng), hoặc gõ đôi chữ cuối.
        let fin = if !full { None } else if single {
            match (k, body.as_str()) {
                ('d', _) => Some("t"), ('l', _) => Some("n"), ('v', _) => Some("m"), ('f', _) => Some("p"), ('s', _) => Some("c"),
                ('z', _) => Some("ng"), ('j', "a") => Some("y"), ('j', _) => Some(if self.word[s].mark == Mark::Circ && body == "a" { "y" } else { "i" }),
                ('w', "e" | "o") => Some("o"), ('w', _) => Some("u"), _ => None,
            }
        } else {
            let tail = &body[1..];
            let v = body.as_bytes()[0];
            match (tail, k) {
                ("c", 'c') => Some("c"), ("p", 'p') => Some("p"), ("t", 't') => Some("t"), ("n", 'n') => Some("n"), ("m", 'm') => Some("m"),
                ("ng", 'g') => Some("ng"), ("i", 'i') if matches!(v, b'o' | b'u') => Some("i"), ("y", 'y') if v == b'a' => Some("y"),
                ("u", 'u') if matches!(v, b'i' | b'u') => Some("u"), ("o", 'o') if matches!(v, b'a' | b'e') => Some("o"), _ => None,
            }
        };
        if let Some(fin) = fin {
            let Letter { base, mark, upper } = self.word[s];
            let nuc: &[(char, Mark)] = match (base, mark) {
                ('a', Mark::Breve) => &[('o', Mark::None), ('a', Mark::Breve)], ('a', Mark::Circ) => &[('u', Mark::None), ('a', Mark::Circ)],
                ('a', _) if matches!(fin, "y" | "o") => &[('o', Mark::None), ('a', Mark::None)],
                ('e', Mark::None) => &[('o', Mark::None), ('e', Mark::None)], ('i', _) => &[('i', Mark::None), ('e', Mark::Circ)],
                ('o', Mark::None) => &[('o', Mark::None), ('a', Mark::None)], ('o', Mark::Horn) => &[('u', Mark::None), ('o', Mark::Horn)],
                ('u', Mark::None) => &[('u', Mark::None), ('o', Mark::Circ)], ('u', Mark::Horn) => &[('u', Mark::Horn), ('o', Mark::Horn)],
                ('y', _) => &[('u', Mark::None), ('y', Mark::None), ('e', Mark::Circ)], _ => &[],
            };
            if !nuc.is_empty() {
                let last_up = self.word[n - 1].upper;
                let mut w: Vec<Letter> = self.word[..s].to_vec();
                // Nguyên âm đổi từ e, i, y sang o, u thì phụ âm đầu cũng đổi: kyl -> khuyên, ngew -> ngoeo.
                // Trong tốc ký, k luôn là kh, còn c trước e, i là k: kid -> khiết, cid -> kiết.
                if w.len() == 1 && w[0].base == 'k' && !self.raw.starts_with(['c', 'C']) {
                    let up = w[0].upper && last_up;
                    w.push(Letter { base: 'h', mark: Mark::None, upper: up });
                } else if matches!(nuc[0].0, 'o' | 'u') {
                    if w.len() > 1 && w[w.len() - 2].base == 'g' && w[w.len() - 1].base == 'h' { w.pop(); }
                }
                let y = base == 'i' && (s == 0 || w[s - 1].base == 'u'); // yên, quyên
                for (i, &(b, m)) in nuc.iter().enumerate() {
                    w.push(Letter { base: if y && i == 0 { 'y' } else { b }, mark: m, upper: if i == 0 { upper } else { last_up } });
                }
                w.extend(fin.chars().map(|b| Letter { base: b, mark: Mark::None, upper: last_up }));
                self.word = w;
                if self.valid(true) || self.valid(false) && self.tone > 1 { return true; }
                self.word = saved.clone();
            }
        }
        if single || self.word[s..n - 1].iter().all(|l| is_vowel(l.base)) {
            let to = match k { 'g' => "ng", 'h' => "nh", 'k' => "ch", _ => return false };
            // "Đắk Lắk" giữ chữ k.
            if k == 'k' && self.word[s].mark == Mark::Breve { return false; }
            self.swap(n - 1, n, to, Mark::None);
            if !self.valid(false) { self.word = saved; }
        }
        false
    }
    fn swap(&mut self, a: usize, b: usize, to: &str, mark: Mark) {
        let (first, rest) = (self.word[a].upper, self.word.last().is_some_and(|l| l.upper));
        let new: Vec<Letter> = to.chars().enumerate()
            .map(|(i, base)| Letter { base, mark, upper: if i == 0 { first } else { first && rest } }).collect();
        self.word.splice(a..b, new);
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
        if !self.ok() { return false; }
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
            if self.word.len() > 1 && self.has_vowel() && (!self.ok() || self.opt.shorthand) { return false; }
            self.word[0].mark = Mark::None;
            return self.undo(k, upper);
        }
        if self.word.len() > 1 && !self.ok() { return false; }
        self.word[0].mark = Mark::Stroke;
        true
    }

    /// Dấu mũ cho nguyên âm trong `set` ("a", "e", "o").
    fn circ(&mut self, set: &str, k: char, upper: bool) -> bool {
        let Some((s, e)) = self.nucleus() else { return false };
        let Some(i) = (s..e).rev().find(|&i| set.contains(self.word[i].base)) else { return false };
        let old = self.word[i].mark;
        if old == Mark::Circ {
            if !self.ok() { return false; }
            self.word[i].mark = Mark::None; return self.undo(k, upper); }
        let saved = self.word.clone();
        if i > s && self.word[i].base == 'o' && self.word[i - 1].base == 'u' {
            self.word[i - 1].mark = Mark::None; // ươ -> uô
        }
        self.word[i].mark = Mark::Circ;
        if self.ok() { return true; }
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
            if !self.ok() { return false; }
            for &(i, _) in plan.iter().flatten() { self.word[i].mark = Mark::None; }
            return self.undo(k, upper);
        }
        for &(i, m) in plan.iter().flatten() { self.word[i].mark = m; }
        if self.ok() { return true; }
        self.word = saved;
        false
    }

    fn apply(&mut self, f: Func, k: char, upper: bool) -> bool {
        // Gõ lại phím vừa cho ra cả chữ: trả về đúng phím đó (ww -> w).
        if self.direct == Some(k) {
            self.word.pop();
            return self.undo(k, upper);
        }
        if !self.opt.free_marking && !self.adjacent(f) { return false; }
        match f {
            Func::Tone(0) => self.clear_tone(),
            Func::Tone(t) => self.set_tone(t, k, upper),
            Func::CircA => self.circ("a", k, upper),
            Func::CircE => self.circ("e", k, upper),
            Func::CircO => self.circ("o", k, upper),
            Func::Circ => self.circ("aeo", k, upper),
            Func::Horn => self.hook(true, false, k, upper),
            Func::Breve => self.hook(false, true, k, upper),
            Func::HornBreve => self.hook(true, true, k, upper),
            Func::W => self.hook(true, true, k, upper)
                || !self.has_vowel() && !((self.opt.quick_start || self.opt.shorthand) && self.word.is_empty()) && self.insert('ư', k, upper),
            Func::Stroke => self.stroke(k, upper),
            Func::Ins(c) => self.insert(c, k, upper),
            Func::Escape => { self.escaped = true; true }
        }
    }

    /// Dấu phụ gõ ngay sau chữ của nó (khi tắt gõ tự do).
    fn adjacent(&self, f: Func) -> bool {
        let last = self.word.last().map_or(' ', |l| l.base);
        match f {
            Func::CircA | Func::CircE | Func::CircO | Func::Circ | Func::Horn | Func::Breve | Func::HornBreve => is_vowel(last),
            Func::Stroke => last == 'd',
            _ => true,
        }
    }

    /// Gõ thẳng ra một chữ có dấu ("w" -> "ư", "[" -> "ơ").
    fn insert(&mut self, c: char, k: char, upper: bool) -> bool {
        let (base, mark) = split_mark(c);
        self.word.push(Letter { base, mark, upper });
        if self.valid(false) || self.word.len() == 1 { self.short_start(); self.fix_uo(); self.direct = Some(k); return true; }
        self.word.pop();
        false
    }
}

/// Có hai phím dấu thanh Telex khác nhau và cách nhau ("refer", "virus"). Gõ tiếng Việt chỉ sửa dấu bằng
/// phím liền sau ("cars" -> "cá") hoặc ở cuối từ, và khi đó cũng hiếm khi trùng một từ tiếng Anh.
pub fn split_tones(raw: &str) -> bool {
    let mut last = (0, ' ');
    raw.to_ascii_lowercase().chars().enumerate().skip(1).filter(|x| matches!(x.1, 's' | 'f' | 'r' | 'x' | 'j')).any(|(i, c)| {
        let old = core::mem::replace(&mut last, (i, c));
        old.0 > 0 && old.1 != c && i > old.0 + 1
    })
}

/// Tìm nhị phân một dòng trong văn bản đã sắp xếp theo byte.
fn has_line(text: &str, w: &str) -> bool {
    let (mut lo, mut hi) = (0, text.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        let start = text.as_bytes()[..mid].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        let end = text.as_bytes()[mid..].iter().position(|&b| b == b'\n').map_or(text.len(), |i| mid + i);
        match text[start..end].cmp(w) {
            core::cmp::Ordering::Equal => return true,
            core::cmp::Ordering::Less => lo = end + 1,
            core::cmp::Ordering::Greater => hi = start,
        }
    }
    false
}

/// Từ này có phải một âm tiết tiếng Việt trọn vẹn không.
pub fn is_syllable(w: &str) -> bool {
    let mut e = Engine::new(Options::default());
    for c in w.chars() {
        let (base, mark, tone, upper) = decompose(c);
        e.word.push(Letter { base, mark, upper });
        if tone > 0 { if e.tone > 0 { return false; } e.tone = tone; }
    }
    e.valid(true)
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
