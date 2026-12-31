//! Phím tắt cấu hình được. Hai chức năng không bao giờ dùng chung một phím tắt.
use alloc::{format, string::{String, ToString}};

pub const CTRL: u8 = 1;
pub const SHIFT: u8 = 2;
pub const ALT: u8 = 4;
pub const WIN: u8 = 8;

/// `key` = 0: tổ hợp chỉ gồm phím bổ trợ, ví dụ Ctrl+Shift. Mã phím theo mã ảo của Windows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey { pub mods: u8, pub key: u8 }

const MODS: [(u8, &str); 4] = [(CTRL, "Ctrl"), (SHIFT, "Shift"), (ALT, "Alt"), (WIN, "Win")];
const NAMED: &[(u8, &str)] = &[(0x20, "Space"), (0xBA, ";"), (0xBC, ","), (0xBD, "-"), (0xBE, "."),
    (0xBF, "/"), (0xC0, "`"), (0xDB, "["), (0xDC, "\\"), (0xDD, "]"), (0xDE, "'")];

impl Hotkey {
    /// Từ chối tổ hợp sẽ chặn việc gõ bình thường.
    pub fn usable(self) -> bool {
        if self.key == 0 { return self.mods.count_ones() >= 2; }
        let named = self.name().is_some();
        named && (self.mods & (CTRL | ALT | WIN) != 0 || (0x70..=0x7B).contains(&self.key))
    }
    fn name(self) -> Option<String> {
        match self.key {
            b'A'..=b'Z' | b'0'..=b'9' => Some((self.key as char).to_string()),
            0x70..=0x7B => Some(format!("F{}", self.key - 0x6F)),
            k => NAMED.iter().find(|n| n.0 == k).map(|n| n.1.to_string()),
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        let mut h = Hotkey { mods: 0, key: 0 };
        for part in s.split('+').map(str::trim) {
            if let Some(m) = MODS.iter().find(|m| m.1.eq_ignore_ascii_case(part)) { h.mods |= m.0; continue; }
            if h.key != 0 { return None; }
            h.key = (1..=255).find(|&k| Hotkey { mods: 0, key: k }.name().is_some_and(|n| n.eq_ignore_ascii_case(part)))?;
        }
        h.usable().then_some(h)
    }
}
impl core::fmt::Display for Hotkey {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        let mut first = true;
        for (m, n) in MODS {
            if self.mods & m != 0 { if !first { f.write_str("+")?; } f.write_str(n)?; first = false; }
        }
        if let Some(n) = self.name() { if !first { f.write_str("+")?; } f.write_str(&n)?; }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SetError { Unusable, UsedBy(usize) }

/// Bảng phím tắt cho N chức năng.
#[derive(Clone, Copy, Debug)]
pub struct Hotkeys<const N: usize>([Option<Hotkey>; N]);

impl<const N: usize> Default for Hotkeys<N> { fn default() -> Self { Hotkeys([None; N]) } }
impl<const N: usize> Hotkeys<N> {
    pub fn get(&self, i: usize) -> Option<Hotkey> { self.0[i] }
    pub fn find(&self, h: Hotkey) -> Option<usize> { self.0.iter().position(|x| *x == Some(h)) }
    pub fn set(&mut self, i: usize, h: Option<Hotkey>) -> Result<(), SetError> {
        if let Some(h) = h {
            if !h.usable() { return Err(SetError::Unusable); }
            if let Some(j) = self.find(h) { if j != i { return Err(SetError::UsedBy(j)); } }
        }
        self.0[i] = h;
        Ok(())
    }
}
