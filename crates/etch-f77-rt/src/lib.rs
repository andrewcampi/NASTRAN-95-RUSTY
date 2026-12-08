//! `etch-f77-rt` — Deterministic Fortran 77 parity runtime for Rusty ports.
//!
//! Provides exact Fortran 77 semantics with zero `unsafe`:
//! - Little-endian 4-byte Hollerith (`A4`) packing/unpacking
//! - 1-based Fortran array indexing helpers (1D and 2D column-major)
//! - `WordBuf` for unified `COMMON` blocks, `EQUIVALENCE`, and open-core views
//! - Deterministic Fortran `FORMAT` engine matching `gfortran` output formatting
//! - Exact Fortran 77 math/intrinsic helpers

/// Pack four ASCII bytes into a Fortran 77 `INTEGER` (`A4`) word using
/// little-endian memory order (matching `gfortran` on x86_64/aarch64).
#[inline]
pub const fn a4(bytes: &[u8; 4]) -> i32 {
    (bytes[0] as i32)
        | ((bytes[1] as i32) << 8)
        | ((bytes[2] as i32) << 16)
        | ((bytes[3] as i32) << 24)
}

/// Unpack an `A4` `i32` word back into its four ASCII bytes.
#[inline]
pub const fn un_a4(word: i32) -> [u8; 4] {
    [
        (word & 0xFF) as u8,
        ((word >> 8) & 0xFF) as u8,
        ((word >> 16) & 0xFF) as u8,
        ((word >> 24) & 0xFF) as u8,
    ]
}

/// Render an `A4` `i32` word as a 4-character `String`.
pub fn a4_string(word: i32) -> String {
    un_a4(word).iter().map(|&b| b as char).collect()
}

/// Convert a 1-based Fortran subscript into a 0-based Rust slice index.
#[inline]
pub fn f_idx(i: i32) -> usize {
    // Fortran never bounds-checks: a degenerate index must read/write *something* rather than panic.
    (i - 1).max(0) as usize
}

/// Convert a 1-based 2D Fortran subscript `(i, j)` with leading dimension `lda`
/// (column-major order) into a 0-based Rust slice index.
#[inline]
pub fn f_idx2(i: i32, j: i32, lda: i32) -> usize {
    ((i - 1) + (j - 1) * lda).max(0) as usize
}

/// Format an integer into a fixed width `w` like Fortran `Iw`, emitting
/// `w` asterisks (`*`) on overflow.
pub fn fmt_i(val: i32, width: usize) -> String {
    let s = format!("{}", val);
    if s.len() <= width {
        format!("{:>width$}", s, width = width)
    } else {
        "*".repeat(width)
    }
}

/// Format an integer with minimum digits `Iw.m`.
pub fn fmt_im(val: i32, width: usize, min_digits: usize) -> String {
    let neg = val < 0;
    let mag = (val as i64).abs().to_string();
    let padded = if mag.len() < min_digits {
        format!("{}{}", "0".repeat(min_digits - mag.len()), mag)
    } else {
        mag
    };
    let s = if neg { format!("-{}", padded) } else { padded };
    if s.len() <= width {
        format!("{:>width$}", s, width = width)
    } else {
        "*".repeat(width)
    }
}

/// Format a 32-bit value in uppercase hex like Fortran `Zw` or `Zw.m`.
pub fn fmt_z(val: i32, width: usize, min_digits: usize) -> String {
    let raw = format!("{:X}", val as u32);
    let padded = if raw.len() < min_digits {
        format!("{}{}", "0".repeat(min_digits - raw.len()), raw)
    } else {
        raw
    };
    if padded.len() <= width {
        format!("{:>width$}", padded, width = width)
    } else {
        "*".repeat(width)
    }
}

/// Format a floating-point value like Fortran `Fw.d` (matching gfortran).
pub fn fmt_f(val: f64, width: usize, prec: usize) -> String {
    let mut s = format!("{:.prec$}", val, prec = prec);
    // Fortran omits leading 0 only if needed to fit width; gfortran keeps leading 0 when it fits.
    if s.len() > width && s.starts_with("0.") {
        s = s[1..].to_string();
    } else if s.len() > width && s.starts_with("-0.") {
        s = format!("-{}", &s[2..]);
    }
    if s.len() <= width {
        format!("{:>width$}", s, width = width)
    } else {
        "*".repeat(width)
    }
}

/// Format a floating-point value like Fortran `Ew.d` / `Dw.d` (0.xxxxE+yy, matching gfortran).
pub fn fmt_e(val: f64, width: usize, prec: usize, exp_char: char) -> String {
    if val == 0.0 {
        let sign = if val.is_sign_negative() { "-" } else { "" };
        let body = format!("{}0.{}{} +00", sign, "0".repeat(prec), exp_char).replace(" ", "");
        return if body.len() <= width {
            format!("{:>width$}", body, width = width)
        } else {
            "*".repeat(width)
        };
    }
    let neg = val < 0.0;
    let abs = val.abs();
    let exp10 = abs.log10().floor() as i32 + 1;
    let mant = abs / 10f64.powi(exp10);
    // Format mantissa in [0.1, 1.0) with `prec` decimal digits
    let mut m_str = format!("{:.prec$}", mant, prec = prec);
    let mut e = exp10;
    if m_str.starts_with("1.") {
        m_str = format!("0.{}", "0".repeat(prec));
        e += 1;
    }
    let sign = if neg { "-" } else { "" };
    let e_sign = if e < 0 { "-" } else { "+" };
    let e_abs = e.abs();
    let e_part = if e_abs < 100 {
        format!("{}{}{:02}", exp_char, e_sign, e_abs)
    } else {
        format!("{}{:03}", e_sign, e_abs)
    };
    let mut out = format!("{}{}{}", sign, m_str, e_part);
    if out.len() > width && out.starts_with("0.") {
        out = out[1..].to_string();
    } else if out.len() > width && out.starts_with("-0.") {
        out = format!("-{}", &out[2..]);
    }
    if out.len() <= width {
        format!("{:>width$}", out, width = width)
    } else {
        "*".repeat(width)
    }
}

/// Argument value passed to `format_record` for Fortran `WRITE(..., fmt)`.
#[derive(Clone, Debug)]
pub enum FmtArg {
    Int(i32),
    Float(f32),
    Double(f64),
    Bool(bool),
    Str(String),
}

impl From<i32> for FmtArg {
    fn from(v: i32) -> Self {
        FmtArg::Int(v)
    }
}
impl From<f32> for FmtArg {
    fn from(v: f32) -> Self {
        FmtArg::Float(v)
    }
}
impl From<f64> for FmtArg {
    fn from(v: f64) -> Self {
        FmtArg::Double(v)
    }
}
impl From<bool> for FmtArg {
    fn from(v: bool) -> Self {
        FmtArg::Bool(v)
    }
}
impl From<&str> for FmtArg {
    fn from(v: &str) -> Self {
        FmtArg::Str(v.to_string())
    }
}
impl From<String> for FmtArg {
    fn from(v: String) -> Self {
        FmtArg::Str(v)
    }
}
impl From<&FStr> for FmtArg {
    fn from(v: &FStr) -> Self {
        FmtArg::Str(v.as_str().to_string())
    }
}
impl From<FStr> for FmtArg {
    fn from(v: FStr) -> Self {
        FmtArg::Str(v.as_str().to_string())
    }
}
impl From<Complex32> for FmtArg {
    fn from(v: Complex32) -> Self {
        FmtArg::Str(format!("({},{})", v.re, v.im))
    }
}
impl From<Complex64> for FmtArg {
    fn from(v: Complex64) -> Self {
        FmtArg::Str(format!("({},{})", v.re, v.im))
    }
}

#[derive(Clone, Debug)]
enum FmtTok {
    Lit(String),
    Spaces(usize),
    Tab(usize),
    Scale(i32),
    Newline,
    Int(usize, Option<usize>),
    Hex(usize, Option<usize>),
    Fixed(usize, usize),
    Exp(usize, usize, char),
    Alpha(Option<usize>),
    Logical(usize),
    Group(usize, Vec<FmtTok>),
}

fn parse_fmt_tokens(spec: &str) -> Vec<FmtTok> {
    let bytes = spec.as_bytes();
    let mut i = 0;
    let n = bytes.len();
    let mut toks = Vec::new();

    while i < n {
        while i < n && (bytes[i] == b' ' || bytes[i] == b'\t' || bytes[i] == b',') {
            i += 1;
        }
        if i >= n {
            break;
        }
        // Quoted string literal
        if bytes[i] == b'\'' || bytes[i] == b'"' {
            let q = bytes[i];
            i += 1;
            let mut s = String::new();
            while i < n {
                if bytes[i] == q {
                    if i + 1 < n && bytes[i + 1] == q {
                        s.push(q as char);
                        i += 2;
                        continue;
                    }
                    i += 1;
                    break;
                }
                s.push(bytes[i] as char);
                i += 1;
            }
            toks.push(FmtTok::Lit(s));
            continue;
        }
        if bytes[i] == b'/' {
            toks.push(FmtTok::Newline);
            i += 1;
            continue;
        }
        // Optional repeat count or signed scale factor (e.g. -1P, 1P)
        let mut neg_prefix = false;
        if bytes[i] == b'-' || bytes[i] == b'+' {
            neg_prefix = bytes[i] == b'-';
            i += 1;
        }
        let num_start = i;
        while i < n && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let repeat: Option<usize> = if i > num_start {
            spec[num_start..i].parse().ok()
        } else {
            None
        };
        if i >= n {
            break;
        }
        let ch = (bytes[i] as char).to_ascii_uppercase();
        // Scale factor kP (e.g. 1P, 0P, -1P)
        if ch == 'P' {
            let k = repeat.unwrap_or(0) as i32;
            toks.push(FmtTok::Scale(if neg_prefix { -k } else { k }));
            i += 1;
            continue;
        }
        // Hollerith nH...
        if ch == 'H' {
            let hlen = repeat.unwrap_or(0);
            i += 1;
            let end = (i + hlen).min(n);
            toks.push(FmtTok::Lit(spec[i..end].to_string()));
            i = end;
            continue;
        }
        // nX spaces
        if ch == 'X' {
            toks.push(FmtTok::Spaces(repeat.unwrap_or(1)));
            i += 1;
            continue;
        }
        // Tabbing Tn / TLn / TRn
        if ch == 'T' {
            i += 1;
            if i < n && (bytes[i] == b'L' || bytes[i] == b'l' || bytes[i] == b'R' || bytes[i] == b'r') {
                i += 1;
            }
            let t_start = i;
            while i < n && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Ok(col) = spec[t_start..i].parse::<usize>() {
                toks.push(FmtTok::Tab(col));
            }
            continue;
        }
        // Parenthesized group
        if ch == '(' {
            let mut depth = 1;
            let start = i + 1;
            i += 1;
            let mut in_q: Option<u8> = None;
            while i < n && depth > 0 {
                let b = bytes[i];
                if let Some(q) = in_q {
                    if b == q {
                        in_q = None;
                    }
                } else if b == b'\'' || b == b'"' {
                    in_q = Some(b);
                } else if b == b'(' {
                    depth += 1;
                } else if b == b')' {
                    depth -= 1;
                }
                i += 1;
            }
            let inner = &spec[start..i.saturating_sub(1)];
            toks.push(FmtTok::Group(repeat.unwrap_or(1), parse_fmt_tokens(inner)));
            continue;
        }
        // Edit descriptors: I, Z, F, E, D, A, L
        i += 1;
        let w_start = i;
        while i < n && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let w: Option<usize> = if i > w_start {
            spec[w_start..i].parse().ok()
        } else {
            None
        };
        let mut d: Option<usize> = None;
        if i < n && bytes[i] == b'.' {
            i += 1;
            let d_start = i;
            while i < n && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i > d_start {
                d = spec[d_start..i].parse().ok();
            }
        }
        let rep = repeat.unwrap_or(1);
        let tok = match ch {
            'I' => Some(FmtTok::Int(w.unwrap_or(6), d)),
            'Z' | 'O' => Some(FmtTok::Hex(w.unwrap_or(8), d)),
            'F' => Some(FmtTok::Fixed(w.unwrap_or(10), d.unwrap_or(3))),
            'E' | 'D' | 'G' => Some(FmtTok::Exp(w.unwrap_or(12), d.unwrap_or(4), if ch == 'D' { 'D' } else { 'E' })),
            'A' => Some(FmtTok::Alpha(w)),
            'L' => Some(FmtTok::Logical(w.unwrap_or(1))),
            _ => None,
        };
        if let Some(t) = tok {
            for _ in 0..rep {
                toks.push(t.clone());
            }
        }
    }
    toks
}

fn fmt_e_scaled(val: f64, width: usize, prec: usize, exp_char: char, scale: i32) -> String {
    if scale == 0 {
        return fmt_e(val, width, prec, exp_char);
    }
    if val == 0.0 {
        let sign = if val.is_sign_negative() { "-" } else { "" };
        let body = format!("{}0.{}{}+00", sign, "0".repeat(prec), exp_char);
        return if body.len() <= width {
            format!("{:>width$}", body, width = width)
        } else {
            "*".repeat(width)
        };
    }
    let neg = val < 0.0;
    let abs = val.abs();
    let exp10 = abs.log10().floor() as i32 + 1 - scale;
    let mant = abs / 10f64.powi(exp10);
    let eff_prec = if scale > 0 { prec.saturating_sub(scale as usize - 1) } else { prec };
    let m_str = format!("{:.p$}", mant, p = eff_prec);
    let sign = if neg { "-" } else { "" };
    let e_sign = if exp10 < 0 { "-" } else { "+" };
    let e_abs = exp10.abs();
    let e_part = if e_abs < 100 {
        format!("{}{}{:02}", exp_char, e_sign, e_abs)
    } else {
        format!("{}{:03}", e_sign, e_abs)
    };
    let out = format!("{}{}{}", sign, m_str, e_part);
    if out.len() <= width {
        format!("{:>width$}", out, width = width)
    } else {
        "*".repeat(width)
    }
}

fn flush_pending_spaces(pending: &mut usize, out: &mut String) {
    if *pending > 0 {
        for _ in 0..*pending {
            out.push(' ');
        }
        *pending = 0;
    }
}

/// Returns `true` if format control terminated early because `args` was exhausted at a data descriptor.
fn eval_fmt_tokens(
    toks: &[FmtTok],
    args: &[FmtArg],
    arg_idx: &mut usize,
    scale: &mut i32,
    pending_spaces: &mut usize,
    out: &mut String,
) -> bool {
    for t in toks {
        match t {
            FmtTok::Lit(s) => {
                flush_pending_spaces(pending_spaces, out);
                out.push_str(s);
            }
            FmtTok::Spaces(n) => {
                *pending_spaces += *n;
            }
            FmtTok::Tab(col) => {
                flush_pending_spaces(pending_spaces, out);
                let line_start = out.rfind('\n').map(|p| p + 1).unwrap_or(0);
                let cur_col = out.len() - line_start;
                let target = col.saturating_sub(1);
                if target > cur_col {
                    *pending_spaces += target - cur_col;
                }
            }
            FmtTok::Scale(k) => {
                *scale = *k;
            }
            FmtTok::Newline => {
                *pending_spaces = 0;
                out.push('\n');
            }
            FmtTok::Group(rep, inner) => {
                for _ in 0..*rep {
                    if eval_fmt_tokens(inner, args, arg_idx, scale, pending_spaces, out) {
                        return true;
                    }
                }
            }
            FmtTok::Int(w, m) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let val = match &args[*arg_idx] {
                    FmtArg::Int(v) => *v,
                    FmtArg::Float(v) => v.to_bits() as i32,
                    FmtArg::Double(v) => *v as i32,
                    _ => 0,
                };
                *arg_idx += 1;
                match m {
                    Some(min_d) => out.push_str(&fmt_im(val, *w, *min_d)),
                    None => out.push_str(&fmt_i(val, *w)),
                }
            }
            FmtTok::Hex(w, m) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let val = match &args[*arg_idx] {
                    FmtArg::Int(v) => *v,
                    FmtArg::Float(v) => v.to_bits() as i32,
                    _ => 0,
                };
                *arg_idx += 1;
                out.push_str(&fmt_z(val, *w, m.unwrap_or(1)));
            }
            FmtTok::Fixed(w, d) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let val = match &args[*arg_idx] {
                    FmtArg::Float(v) => *v as f64,
                    FmtArg::Double(v) => *v,
                    FmtArg::Int(v) => *v as f64,
                    _ => 0.0,
                };
                *arg_idx += 1;
                out.push_str(&fmt_f(val, *w, *d));
            }
            FmtTok::Exp(w, d, ch) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let val = match &args[*arg_idx] {
                    FmtArg::Float(v) => *v as f64,
                    FmtArg::Double(v) => *v,
                    FmtArg::Int(v) => *v as f64,
                    _ => 0.0,
                };
                *arg_idx += 1;
                out.push_str(&fmt_e_scaled(val, *w, *d, *ch, *scale));
            }
            FmtTok::Alpha(w) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let s = match &args[*arg_idx] {
                    FmtArg::Str(s) => s.clone(),
                    FmtArg::Int(v) => a4_string(*v),
                    FmtArg::Float(v) => a4_string(v.to_bits() as i32),
                    _ => String::new(),
                };
                *arg_idx += 1;
                match w {
                    Some(width) => {
                        let ch_len = s.chars().count();
                        if ch_len >= *width {
                            out.extend(s.chars().take(*width));
                        } else {
                            out.push_str(&" ".repeat(*width - ch_len));
                            out.push_str(&s);
                        }
                    }
                    None => out.push_str(&s),
                }
            }
            FmtTok::Logical(w) => {
                if *arg_idx >= args.len() {
                    return true;
                }
                flush_pending_spaces(pending_spaces, out);
                let b = match &args[*arg_idx] {
                    FmtArg::Bool(v) => *v,
                    FmtArg::Int(v) => *v != 0,
                    _ => false,
                };
                *arg_idx += 1;
                let ch = if b { "T" } else { "F" };
                out.push_str(&format!("{:>width$}", ch, width = *w));
            }
        }
    }
    false
}

/// Format a Fortran `WRITE(unit, fmt) args...` record into a `String` (without trailing newline).
pub fn format_record(spec: &str, args: &[FmtArg]) -> String {
    let toks = parse_fmt_tokens(spec);
    let mut out = String::new();
    let mut idx = 0;
    let mut scale = 0;
    loop {
        let before = idx;
        let mut pending_spaces = 0usize;
        let done = eval_fmt_tokens(&toks, args, &mut idx, &mut scale, &mut pending_spaces, &mut out);
        if done || idx >= args.len() || idx == before {
            break;
        }
        out.push('\n');
    }
    out
}

/// Safe 32-bit word buffer for `COMMON` blocks, `EQUIVALENCE`, and open core.
///
/// Allows reinterpreting the same 32-bit words as `i32`, `f32`, or `f64`
/// (2 words) using `to_bits`/`from_bits` with zero `unsafe`.
#[derive(Clone, Debug, Default)]
pub struct WordBuf {
    words: Vec<u32>,
}

impl WordBuf {
    pub fn new(len_words: usize) -> Self {
        Self {
            words: vec![0u32; len_words],
        }
    }

    /// Allocate with every word preset to `fill` (used by parity drivers to keep divisors non-zero).
    pub fn new_filled(len_words: usize, fill: i32) -> Self {
        Self {
            words: vec![fill as u32; len_words],
        }
    }

    pub fn ensure_len(&mut self, len_words: usize) {
        if self.words.len() < len_words {
            self.words.resize(len_words, 0);
        }
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    #[inline]
    pub fn get_i32(&self, word_1based: i32) -> i32 {
        let idx = f_idx(word_1based);
        self.words.get(idx).copied().unwrap_or(0) as i32
    }

    #[inline]
    pub fn set_i32(&mut self, word_1based: i32, val: i32) {
        let idx = f_idx(word_1based);
        if idx >= self.words.len() {
            self.words.resize(idx + 1, 0);
        }
        self.words[idx] = val as u32;
    }

    #[inline]
    pub fn get_f32(&self, word_1based: i32) -> f32 {
        let idx = f_idx(word_1based);
        f32::from_bits(self.words.get(idx).copied().unwrap_or(0))
    }

    #[inline]
    pub fn set_f32(&mut self, word_1based: i32, val: f32) {
        let idx = f_idx(word_1based);
        if idx >= self.words.len() {
            self.words.resize(idx + 1, 0);
        }
        self.words[idx] = val.to_bits();
    }

    #[inline]
    pub fn get_f64(&self, word_1based: i32) -> f64 {
        let idx = f_idx(word_1based);
        let lo = self.words.get(idx).copied().unwrap_or(0) as u64;
        let hi = self.words.get(idx + 1).copied().unwrap_or(0) as u64;
        f64::from_bits(lo | (hi << 32))
    }

    #[inline]
    pub fn set_f64(&mut self, word_1based: i32, val: f64) {
        let idx = f_idx(word_1based);
        if idx + 1 >= self.words.len() {
            self.words.resize(idx + 2, 0);
        }
        let bits = val.to_bits();
        self.words[idx] = bits as u32;
        self.words[idx + 1] = (bits >> 32) as u32;
    }

    #[inline]
    pub fn get_bool(&self, word_1based: i32) -> bool {
        self.get_i32(word_1based) != 0
    }

    #[inline]
    pub fn set_bool(&mut self, word_1based: i32, val: bool) {
        self.set_i32(word_1based, if val { 1 } else { 0 });
    }

    #[inline]
    pub fn get_c32(&self, word_1based: i32) -> Complex32 {
        Complex32::new(self.get_f32(word_1based), self.get_f32(word_1based + 1))
    }

    #[inline]
    pub fn set_c32(&mut self, word_1based: i32, val: Complex32) {
        self.set_f32(word_1based, val.re);
        self.set_f32(word_1based + 1, val.im);
    }

    #[inline]
    pub fn get_c64(&self, word_1based: i32) -> Complex64 {
        Complex64::new(self.get_f64(word_1based), self.get_f64(word_1based + 2))
    }

    #[inline]
    pub fn set_c64(&mut self, word_1based: i32, val: Complex64) {
        self.set_f64(word_1based, val.re);
        self.set_f64(word_1based + 2, val.im);
    }

    /// Read a fixed-length Fortran `CHARACTER*byte_len` at 0-based byte offset inside this `WordBuf`.
    pub fn get_str_bytes(&self, byte_0based: i32, byte_len: usize) -> FStr {
        let mut bytes = vec![b' '; byte_len];
        let base = byte_0based.max(0) as usize;
        for pos in 0..byte_len {
            let abs = base + pos;
            let wi = (abs / 4) as i32 + 1;
            let bi = abs % 4;
            let b = un_a4(self.get_i32(wi))[bi];
            bytes[pos] = b;
        }
        FStr { bytes }
    }

    /// Write a fixed-length Fortran `CHARACTER*byte_len` at 0-based byte offset, preserving surrounding bytes!
    pub fn set_str_bytes(&mut self, byte_0based: i32, byte_len: usize, val: impl AsRef<FStr>) {
        let src = &val.as_ref().bytes;
        let base = byte_0based.max(0) as usize;
        let mut pos = 0;
        while pos < byte_len {
            let abs = base + pos;
            let wi = (abs / 4) as i32 + 1;
            let bi = abs % 4;
            let mut chunk = un_a4(self.get_i32(wi));
            let take = (4 - bi).min(byte_len - pos);
            for k in 0..take {
                chunk[bi + k] = src.get(pos + k).copied().unwrap_or(b' ');
            }
            self.set_i32(wi, a4(&chunk));
            pos += take;
        }
    }

    /// Read a fixed-length Fortran `CHARACTER*byte_len` packed little-endian into 32-bit words.
    pub fn get_str(&self, word_1based: i32, byte_len: usize) -> FStr {
        self.get_str_bytes((word_1based - 1) * 4, byte_len)
    }

    /// Write a fixed-length Fortran `CHARACTER*N` packed little-endian into 32-bit words, preserving trailing bytes.
    pub fn set_str(&mut self, word_1based: i32, val: impl AsRef<FStr>) {
        let r = val.as_ref();
        self.set_str_bytes((word_1based - 1) * 4, r.bytes.len(), r);
    }
}

/// NASTRAN / Fortran bitwise helpers matching gfortran 32-bit `INTEGER` semantics.
#[inline]
pub fn andf(a: i32, b: i32) -> i32 {
    a & b
}

#[inline]
pub fn orf(a: i32, b: i32) -> i32 {
    a | b
}

#[inline]
pub fn ieor(a: i32, b: i32) -> i32 {
    a ^ b
}

#[inline]
pub fn complf(a: i32) -> i32 {
    !a
}

#[inline]
pub fn lshift(a: i32, n: i32) -> i32 {
    if n < 0 {
        rshift(a, -n)
    } else if n >= 32 {
        0
    } else {
        ((a as u32) << (n as u32)) as i32
    }
}

#[inline]
pub fn rshift(a: i32, n: i32) -> i32 {
    if n < 0 {
        lshift(a, -n)
    } else if n >= 32 {
        if a < 0 { -1 } else { 0 }
    } else {
        a >> (n as u32)
    }
}

#[inline]
pub fn ishft(a: i32, n: i32) -> i32 {
    if n >= 0 { lshift(a, n) } else { rshift(a, -n) }
}

#[inline]
pub fn f_amod(a: f32, p: f32) -> f32 {
    a % p
}

#[inline]
pub fn f_dmod(a: f64, p: f64) -> f64 {
    a % p
}

#[inline]
pub fn f_dim(a: f32, b: f32) -> f32 {
    if a > b { a - b } else { 0.0 }
}

#[inline]
pub fn f_ddim(a: f64, b: f64) -> f64 {
    if a > b { a - b } else { 0.0 }
}

#[inline]
pub fn f_idim(a: i32, b: i32) -> i32 {
    if a > b { a - b } else { 0 }
}

/// Fortran integer exponentiation (`base ** exp`) with exact i32 semantics.
#[inline]
pub fn pow_i32(base: i32, exp: i32) -> i32 {
    if exp < 0 {
        if base == 1 {
            1
        } else if base == -1 {
            if exp % 2 == 0 { 1 } else { -1 }
        } else {
            0
        }
    } else {
        base.wrapping_pow(exp as u32)
    }
}

/// Fortran `MOD(a, p)` — remainder with sign of `a` (matches Rust `%`).
#[inline]
pub fn f_mod_i32(a: i32, p: i32) -> i32 {
    a % p
}

/// Fortran `SIGN(a, b)` for `f64`.
#[inline]
pub fn f_dsign(a: f64, b: f64) -> f64 {
    if b >= 0.0 { a.abs() } else { -a.abs() }
}

/// Fortran `SIGN(a, b)` for `f32`.
#[inline]
pub fn f_sign(a: f32, b: f32) -> f32 {
    if b >= 0.0 { a.abs() } else { -a.abs() }
}

/// Fortran `ISIGN(a, b)` for `i32`.
#[inline]
pub fn f_isign(a: i32, b: i32) -> i32 {
    if b >= 0 { a.abs() } else { -a.abs() }
}

/// Three-way comparison against zero for Fortran arithmetic `IF (expr) l1, l2, l3`.
pub trait ArithSign: Copy {
    fn arith_cmp(self) -> i8;
}

impl ArithSign for i32 {
    #[inline]
    fn arith_cmp(self) -> i8 {
        if self < 0 { -1 } else if self == 0 { 0 } else { 1 }
    }
}

impl ArithSign for f32 {
    #[inline]
    fn arith_cmp(self) -> i8 {
        if self < 0.0 { -1 } else if self == 0.0 { 0 } else { 1 }
    }
}

impl ArithSign for f64 {
    #[inline]
    fn arith_cmp(self) -> i8 {
        if self < 0.0 { -1 } else if self == 0.0 { 0 } else { 1 }
    }
}

/// Return `-1`, `0`, or `1` according to the sign of `val` (for Fortran arithmetic `IF`).
#[inline]
pub fn arith_cmp<T: ArithSign>(val: T) -> i8 {
    val.arith_cmp()
}

// =========================================================================
// IEEE-754 Complex32 (COMPLEX) and Complex64 (COMPLEX*16 / DOUBLE COMPLEX)
// =========================================================================

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex32 {
    pub re: f32,
    pub im: f32,
}

impl Complex32 {
    #[inline]
    pub const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }
    #[inline]
    pub fn from_f32(re: f32) -> Self {
        Self { re, im: 0.0f32 }
    }
    #[inline]
    pub fn conj(self) -> Self {
        Self { re: self.re, im: -self.im }
    }
    #[inline]
    pub fn abs(self) -> f32 {
        self.re.hypot(self.im)
    }
    #[inline]
    pub fn powi(self, n: i32) -> Self {
        if n == 0 {
            return Self::new(1.0, 0.0);
        }
        let mut exp = if n < 0 { -(n as i64) } else { n as i64 };
        let mut base = if n < 0 { Self::new(1.0, 0.0) / self } else { self };
        let mut acc = Self::new(1.0, 0.0);
        while exp > 0 {
            if (exp & 1) != 0 {
                acc = acc * base;
            }
            exp >>= 1;
            if exp > 0 {
                base = base * base;
            }
        }
        acc
    }
}

impl std::ops::Add for Complex32 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self { re: self.re + rhs.re, im: self.im + rhs.im }
    }
}
impl std::ops::Add<f32> for Complex32 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: f32) -> Self {
        Self { re: self.re + rhs, im: self.im }
    }
}
impl std::ops::Add<Complex32> for f32 {
    type Output = Complex32;
    #[inline]
    fn add(self, rhs: Complex32) -> Complex32 {
        Complex32 { re: self + rhs.re, im: rhs.im }
    }
}
impl std::ops::Sub for Complex32 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self { re: self.re - rhs.re, im: self.im - rhs.im }
    }
}
impl std::ops::Sub<f32> for Complex32 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: f32) -> Self {
        Self { re: self.re - rhs, im: self.im }
    }
}
impl std::ops::Sub<Complex32> for f32 {
    type Output = Complex32;
    #[inline]
    fn sub(self, rhs: Complex32) -> Complex32 {
        Complex32 { re: self - rhs.re, im: -rhs.im }
    }
}
impl std::ops::Mul for Complex32 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}
impl std::ops::Mul<f32> for Complex32 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self { re: self.re * rhs, im: self.im * rhs }
    }
}
impl std::ops::Mul<Complex32> for f32 {
    type Output = Complex32;
    #[inline]
    fn mul(self, rhs: Complex32) -> Complex32 {
        Complex32 { re: self * rhs.re, im: self * rhs.im }
    }
}
impl std::ops::Div for Complex32 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        // Smith's algorithm matching GCC libgcc __divsc3 precision
        if rhs.im.abs() <= rhs.re.abs() {
            let r = rhs.im / rhs.re;
            let d = rhs.re + rhs.im * r;
            Self { re: (self.re + self.im * r) / d, im: (self.im - self.re * r) / d }
        } else {
            let r = rhs.re / rhs.im;
            let d = rhs.im + rhs.re * r;
            Self { re: (self.re * r + self.im) / d, im: (self.im * r - self.re) / d }
        }
    }
}
impl std::ops::Div<f32> for Complex32 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f32) -> Self {
        Self { re: self.re / rhs, im: self.im / rhs }
    }
}
impl std::ops::Div<Complex32> for f32 {
    type Output = Complex32;
    #[inline]
    fn div(self, rhs: Complex32) -> Complex32 {
        Complex32::from_f32(self) / rhs
    }
}
impl std::ops::Neg for Complex32 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self { re: -self.re, im: -self.im }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex64 {
    pub re: f64,
    pub im: f64,
}

impl Complex64 {
    #[inline]
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    #[inline]
    pub fn from_f64(re: f64) -> Self {
        Self { re, im: 0.0f64 }
    }
    #[inline]
    pub fn conj(self) -> Self {
        Self { re: self.re, im: -self.im }
    }
    #[inline]
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    #[inline]
    pub fn powi(self, n: i32) -> Self {
        if n == 0 {
            return Self::new(1.0, 0.0);
        }
        let mut exp = if n < 0 { -(n as i64) } else { n as i64 };
        let mut base = if n < 0 { Self::new(1.0, 0.0) / self } else { self };
        let mut acc = Self::new(1.0, 0.0);
        while exp > 0 {
            if (exp & 1) != 0 {
                acc = acc * base;
            }
            exp >>= 1;
            if exp > 0 {
                base = base * base;
            }
        }
        acc
    }
}

impl std::ops::Add for Complex64 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self { re: self.re + rhs.re, im: self.im + rhs.im }
    }
}
impl std::ops::Add<f64> for Complex64 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: f64) -> Self {
        Self { re: self.re + rhs, im: self.im }
    }
}
impl std::ops::Add<Complex64> for f64 {
    type Output = Complex64;
    #[inline]
    fn add(self, rhs: Complex64) -> Complex64 {
        Complex64 { re: self + rhs.re, im: rhs.im }
    }
}
impl std::ops::Sub for Complex64 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self { re: self.re - rhs.re, im: self.im - rhs.im }
    }
}
impl std::ops::Sub<f64> for Complex64 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: f64) -> Self {
        Self { re: self.re - rhs, im: self.im }
    }
}
impl std::ops::Sub<Complex64> for f64 {
    type Output = Complex64;
    #[inline]
    fn sub(self, rhs: Complex64) -> Complex64 {
        Complex64 { re: self - rhs.re, im: -rhs.im }
    }
}
impl std::ops::Mul for Complex64 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}
impl std::ops::Mul<f64> for Complex64 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Self { re: self.re * rhs, im: self.im * rhs }
    }
}
impl std::ops::Mul<Complex64> for f64 {
    type Output = Complex64;
    #[inline]
    fn mul(self, rhs: Complex64) -> Complex64 {
        Complex64 { re: self * rhs.re, im: self * rhs.im }
    }
}
impl std::ops::Div for Complex64 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        if rhs.im.abs() <= rhs.re.abs() {
            let r = rhs.im / rhs.re;
            let d = rhs.re + rhs.im * r;
            Self { re: (self.re + self.im * r) / d, im: (self.im - self.re * r) / d }
        } else {
            let r = rhs.re / rhs.im;
            let d = rhs.im + rhs.re * r;
            Self { re: (self.re * r + self.im) / d, im: (self.im * r - self.re) / d }
        }
    }
}
impl std::ops::Div<f64> for Complex64 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: f64) -> Self {
        Self { re: self.re / rhs, im: self.im / rhs }
    }
}
impl std::ops::Div<Complex64> for f64 {
    type Output = Complex64;
    #[inline]
    fn div(self, rhs: Complex64) -> Complex64 {
        Complex64::from_f64(self) / rhs
    }
}
impl std::ops::Neg for Complex64 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self { re: -self.re, im: -self.im }
    }
}

#[inline] pub fn f_cmplx(re: f32, im: f32) -> Complex32 { Complex32::new(re, im) }
#[inline] pub fn f_dcmplx(re: f64, im: f64) -> Complex64 { Complex64::new(re, im) }
#[inline] pub fn f_aimag(z: Complex32) -> f32 { z.im }
#[inline] pub fn f_dimag(z: Complex64) -> f64 { z.im }
#[inline] pub fn f_conjg(z: Complex32) -> Complex32 { z.conj() }
#[inline] pub fn f_dconjg(z: Complex64) -> Complex64 { z.conj() }
#[inline] pub fn f_cabs(z: Complex32) -> f32 { z.abs() }
#[inline] pub fn f_cdabs(z: Complex64) -> f64 { z.abs() }

#[inline]
pub fn f_csqrt(z: Complex32) -> Complex32 {
    let r = z.abs();
    if r == 0.0 {
        return Complex32::new(0.0, 0.0);
    }
    if z.re >= 0.0 {
        let u = ((r + z.re) * 0.5).sqrt();
        Complex32::new(u, z.im / (2.0 * u))
    } else {
        let v = ((r - z.re) * 0.5).sqrt();
        let v_signed = if z.im < 0.0 { -v } else { v };
        Complex32::new(z.im / (2.0 * v_signed), v_signed)
    }
}

#[inline]
pub fn f_cdsqrt(z: Complex64) -> Complex64 {
    let r = z.abs();
    if r == 0.0 {
        return Complex64::new(0.0, 0.0);
    }
    if z.re >= 0.0 {
        let u = ((r + z.re) * 0.5).sqrt();
        Complex64::new(u, z.im / (2.0 * u))
    } else {
        let v = ((r - z.re) * 0.5).sqrt();
        let v_signed = if z.im < 0.0 { -v } else { v };
        Complex64::new(z.im / (2.0 * v_signed), v_signed)
    }
}

#[inline]
pub fn f_cexp(z: Complex32) -> Complex32 {
    let e = z.re.exp();
    Complex32::new(e * z.im.cos(), e * z.im.sin())
}

#[inline]
pub fn f_cdexp(z: Complex64) -> Complex64 {
    let e = z.re.exp();
    Complex64::new(e * z.im.cos(), e * z.im.sin())
}

#[inline]
pub fn f_clog(z: Complex32) -> Complex32 {
    Complex32::new(z.abs().ln(), z.im.atan2(z.re))
}

#[inline]
pub fn f_cdlog(z: Complex64) -> Complex64 {
    Complex64::new(z.abs().ln(), z.im.atan2(z.re))
}

#[inline]
pub fn f_csin(z: Complex32) -> Complex32 {
    Complex32::new(z.re.sin() * z.im.cosh(), z.re.cos() * z.im.sinh())
}

#[inline]
pub fn f_ccos(z: Complex32) -> Complex32 {
    Complex32::new(z.re.cos() * z.im.cosh(), -z.re.sin() * z.im.sinh())
}

// =========================================================================
// Fixed-length blank-padded Fortran CHARACTER*N (`FStr`) + Unit `IoRuntime`
// =========================================================================

#[derive(Clone, Debug)]
pub struct FStr {
    bytes: Vec<u8>,
}

impl Default for FStr {
    fn default() -> Self {
        Self::new(1)
    }
}

impl FStr {
    pub fn new(len: usize) -> Self {
        Self { bytes: vec![b' '; len] }
    }

    pub fn from_literal(s: &str) -> Self {
        Self { bytes: s.as_bytes().to_vec() }
    }

    pub fn from_str(len: usize, s: &str) -> Self {
        let mut f = Self::new(len);
        f.assign_str(s);
        f
    }

    pub fn assign_str(&mut self, s: &str) {
        let n = self.bytes.len();
        let mut i = 0;
        for ch in s.chars() {
            if i >= n {
                break;
            }
            self.bytes[i] = (ch as u32 & 0xFF) as u8;
            i += 1;
        }
        for b in &mut self.bytes[i..] {
            *b = b' ';
        }
    }

    /// Lossless byte-for-byte Latin-1 `String` view (used for internal `A4` binary roundtrips).
    pub fn as_latin1_string(&self) -> String {
        self.bytes.iter().map(|&b| b as char).collect()
    }

    pub fn assign(&mut self, other: impl AsRef<FStr>) {
        let other = other.as_ref();
        let src = &other.bytes;
        let n = self.bytes.len();
        let copy_n = src.len().min(n);
        self.bytes[..copy_n].copy_from_slice(&src[..copy_n]);
        for b in &mut self.bytes[copy_n..] {
            *b = b' ';
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes).unwrap_or("")
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn len_i32(&self) -> i32 {
        self.bytes.len() as i32
    }

    pub fn ichar(&self) -> i32 {
        self.bytes.first().copied().unwrap_or(b' ') as i32
    }

    /// 1-based inclusive substring `S(start:end)` (pass `end = 0` for open upper bound `S(start:)`).
    pub fn substr(&self, start_1based: i32, end_1based: i32) -> FStr {
        let s0 = (start_1based.max(1) - 1) as usize;
        let e0 = if end_1based <= 0 {
            self.bytes.len()
        } else {
            (end_1based as usize).min(self.bytes.len())
        };
        if s0 >= e0 || s0 >= self.bytes.len() {
            return FStr::new(0);
        }
        FStr { bytes: self.bytes[s0..e0].to_vec() }
    }

    /// 1-based inclusive substring assignment `S(start:end) = val`.
    pub fn set_substr(&mut self, start_1based: i32, end_1based: i32, val: impl AsRef<FStr>) {
        let val = val.as_ref();
        let s0 = (start_1based.max(1) - 1) as usize;
        let e0 = if end_1based <= 0 {
            self.bytes.len()
        } else {
            (end_1based as usize).min(self.bytes.len())
        };
        if s0 >= e0 || s0 >= self.bytes.len() {
            return;
        }
        let width = e0 - s0;
        let copy_n = val.bytes.len().min(width);
        self.bytes[s0..s0 + copy_n].copy_from_slice(&val.bytes[..copy_n]);
        for b in &mut self.bytes[s0 + copy_n..e0] {
            *b = b' ';
        }
    }

    pub fn concat(&self, other: impl AsRef<FStr>) -> FStr {
        let other = other.as_ref();
        let mut bytes = Vec::with_capacity(self.bytes.len() + other.bytes.len());
        bytes.extend_from_slice(&self.bytes);
        bytes.extend_from_slice(&other.bytes);
        FStr { bytes }
    }

    fn trimmed_bytes(&self) -> &[u8] {
        let mut end = self.bytes.len();
        while end > 0 && self.bytes[end - 1] == b' ' {
            end -= 1;
        }
        &self.bytes[..end]
    }
}

impl PartialEq for FStr {
    fn eq(&self, other: &Self) -> bool {
        self.trimmed_bytes() == other.trimmed_bytes()
    }
}
impl Eq for FStr {}
impl PartialOrd for FStr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for FStr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Fortran 77 compares shorter string as if blank-padded on the right
        let n = self.bytes.len().max(other.bytes.len());
        for i in 0..n {
            let a = self.bytes.get(i).copied().unwrap_or(b' ');
            let b = other.bytes.get(i).copied().unwrap_or(b' ');
            if a != b {
                return a.cmp(&b);
            }
        }
        std::cmp::Ordering::Equal
    }
}

impl AsRef<FStr> for FStr {
    fn as_ref(&self) -> &FStr {
        self
    }
}

impl PartialEq<FStr> for &FStr {
    fn eq(&self, other: &FStr) -> bool {
        (*self).eq(other)
    }
}
impl PartialEq<&FStr> for FStr {
    fn eq(&self, other: &&FStr) -> bool {
        self.eq(*other)
    }
}
impl PartialEq<FStr> for &mut FStr {
    fn eq(&self, other: &FStr) -> bool {
        (**self).eq(other)
    }
}
impl PartialEq<&mut FStr> for FStr {
    fn eq(&self, other: &&mut FStr) -> bool {
        self.eq(&**other)
    }
}
impl PartialOrd<FStr> for &FStr {
    fn partial_cmp(&self, other: &FStr) -> Option<std::cmp::Ordering> {
        Some((*self).cmp(other))
    }
}
impl PartialOrd<&FStr> for FStr {
    fn partial_cmp(&self, other: &&FStr) -> Option<std::cmp::Ordering> {
        Some(self.cmp(*other))
    }
}
impl PartialOrd<FStr> for &mut FStr {
    fn partial_cmp(&self, other: &FStr) -> Option<std::cmp::Ordering> {
        Some((**self).cmp(other))
    }
}
impl PartialOrd<&mut FStr> for FStr {
    fn partial_cmp(&self, other: &&mut FStr) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&**other))
    }
}

#[inline]
pub fn f_char(code: i32) -> FStr {
    FStr { bytes: vec![(code & 0xFF) as u8] }
}

#[inline]
pub fn f_ichar(s: impl AsRef<FStr>) -> i32 {
    s.as_ref().ichar()
}

#[inline]
pub fn f_len(s: impl AsRef<FStr>) -> i32 {
    s.as_ref().len_i32()
}

#[inline]
pub fn f_index(hay: impl AsRef<FStr>, needle: impl AsRef<FStr>) -> i32 {
    let hay = hay.as_ref();
    let needle = needle.as_ref();
    if needle.bytes.is_empty() {
        return 1;
    }
    if needle.bytes.len() > hay.bytes.len() {
        return 0;
    }
    for i in 0..=(hay.bytes.len() - needle.bytes.len()) {
        if &hay.bytes[i..i + needle.bytes.len()] == needle.bytes.as_slice() {
            return (i + 1) as i32;
        }
    }
    0
}

pub trait PushFmtArgs {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>);
}
impl PushFmtArgs for i32 {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Int(*self)); }
}
impl PushFmtArgs for f32 {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Float(*self)); }
}
impl PushFmtArgs for f64 {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Double(*self)); }
}
impl PushFmtArgs for bool {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Bool(*self)); }
}
impl PushFmtArgs for Complex32 {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) {
        out.push(FmtArg::Float(self.re));
        out.push(FmtArg::Float(self.im));
    }
}
impl PushFmtArgs for Complex64 {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) {
        out.push(FmtArg::Double(self.re));
        out.push(FmtArg::Double(self.im));
    }
}
impl PushFmtArgs for FStr {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Str(self.as_str().to_string())); }
}
impl PushFmtArgs for &FStr {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Str(self.as_str().to_string())); }
}
impl PushFmtArgs for &mut FStr {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Str(self.as_str().to_string())); }
}
impl PushFmtArgs for &str {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Str((*self).to_string())); }
}
impl PushFmtArgs for String {
    fn push_fmt_args(&self, out: &mut Vec<FmtArg>) { out.push(FmtArg::Str(self.clone())); }
}

#[inline]
pub fn push_fmt_arg<T: PushFmtArgs + ?Sized>(out: &mut Vec<FmtArg>, val: &T) {
    val.push_fmt_args(out);
}

/// Convert a Hollerith-packed `INTEGER` format array (e.g. `IFMT`) into a Fortran format spec string.
pub fn words_to_fmt(words: &[i32]) -> String {
    let mut s = String::with_capacity(words.len() * 4);
    for &w in words {
        s.push_str(&a4_string(w));
    }
    let t = s.trim();
    if let (Some(open), Some(close)) = (t.find('('), t.rfind(')')) {
        if open < close {
            return t[open + 1..close].to_string();
        }
    }
    t.to_string()
}

/// Strip outer parentheses from a runtime `CHARACTER` format spec if present.
pub fn strip_fmt_parens(spec: &str) -> &str {
    let t = spec.trim();
    if let (Some(open), Some(close)) = (t.find('('), t.rfind(')')) {
        if open < close {
            return &t[open + 1..close];
        }
    }
    t
}

/// Virtual Fortran logical-unit I/O runtime (zero `unsafe`, deterministic parity).
#[derive(Clone, Debug, Default)]
struct UnitState {
    file_name: Option<String>,
    records: Vec<String>,
    cursor: usize,
    is_open: bool,
    is_scratch: bool,
}

#[derive(Clone, Debug, Default)]
pub struct IoRuntime {
    units: std::collections::BTreeMap<i32, Vec<String>>,
    inputs: std::collections::BTreeMap<i32, std::collections::VecDeque<String>>,
    unit_states: std::collections::BTreeMap<i32, UnitState>,
    virtual_files: std::collections::BTreeMap<String, Vec<String>>,
}

impl IoRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    fn push_record(&mut self, unit: i32, rec: String) {
        self.units.entry(unit).or_default().push(rec.clone());
        let st = self.unit_states.entry(unit).or_default();
        if st.cursor < st.records.len() {
            st.records[st.cursor] = rec;
        } else {
            st.records.push(rec);
        }
        st.cursor += 1;
        if let Some(ref fname) = st.file_name {
            self.virtual_files.insert(fname.clone(), st.records.clone());
        }
    }

    pub fn write_formatted(&mut self, unit: i32, spec: &str, args: &[FmtArg]) {
        let rec = format_record(spec, args);
        self.push_record(unit, rec);
    }

    pub fn write_list(&mut self, unit: i32, args: &[FmtArg]) {
        // Matches gfortran list-directed output: leading space + adjacent CHARACTER items without extra delimiter.
        let mut line = String::from(" ");
        let mut prev_is_str = true;
        for a in args {
            match a {
                FmtArg::Str(s) => {
                    line.push_str(s);
                    prev_is_str = true;
                }
                FmtArg::Int(v) => {
                    if !prev_is_str {
                        line.push(' ');
                    }
                    line.push_str(&format!("{:>12}", v));
                    prev_is_str = false;
                }
                FmtArg::Float(v) => {
                    if !prev_is_str {
                        line.push(' ');
                    }
                    line.push_str(&format!(" {:>15.7E}", v));
                    prev_is_str = false;
                }
                FmtArg::Double(v) => {
                    if !prev_is_str {
                        line.push(' ');
                    }
                    line.push_str(&format!(" {:>23.15E}", v));
                    prev_is_str = false;
                }
                FmtArg::Bool(v) => {
                    if !prev_is_str {
                        line.push(' ');
                    }
                    line.push_str(if *v { " T" } else { " F" });
                    prev_is_str = false;
                }
            }
        }
        self.push_record(unit, line);
    }

    pub fn write_unformatted(&mut self, unit: i32, args: &[FmtArg]) {
        self.write_list(unit, args);
    }

    pub fn push_input(&mut self, unit: i32, line: String) {
        self.inputs.entry(unit).or_default().push_back(line);
    }

    pub fn read_line(&mut self, unit: i32) -> Option<String> {
        if let Some(q) = self.inputs.get_mut(&unit) {
            if let Some(line) = q.pop_front() {
                return Some(line);
            }
        }
        if let Some(st) = self.unit_states.get_mut(&unit) {
            if st.cursor < st.records.len() {
                let rec = st.records[st.cursor].clone();
                st.cursor += 1;
                return Some(rec);
            }
        }
        None
    }

    pub fn open_unit(&mut self, unit: i32, file: Option<&str>, status: Option<&str>) -> i32 {
        let fname = file.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let st_up = status.unwrap_or("UNKNOWN").trim().to_ascii_uppercase();
        let is_scratch = st_up == "SCRATCH";
        if st_up == "OLD" {
            if let Some(ref f) = fname {
                if !self.virtual_files.contains_key(f) && !std::path::Path::new(f).exists() {
                    return 2; // ENOENT-equivalent non-zero IOSTAT
                }
            } else {
                return 2;
            }
        }
        let mut records = Vec::new();
        if let Some(ref f) = fname {
            if let Some(v) = self.virtual_files.get(f) {
                records = v.clone();
            } else if st_up != "NEW" && st_up != "REPLACE" {
                if let Ok(content) = std::fs::read_to_string(f) {
                    records = content.lines().map(|l| l.to_string()).collect();
                }
            }
            if !is_scratch {
                self.virtual_files.entry(f.clone()).or_insert_with(|| records.clone());
            }
        }
        self.unit_states.insert(
            unit,
            UnitState {
                file_name: if is_scratch { None } else { fname },
                records,
                cursor: 0,
                is_open: true,
                is_scratch,
            },
        );
        0
    }

    pub fn close_unit(&mut self, unit: i32, delete: bool) -> i32 {
        if let Some(st) = self.unit_states.remove(&unit) {
            if delete || st.is_scratch {
                if let Some(ref fname) = st.file_name {
                    self.virtual_files.remove(fname);
                }
            } else if let Some(ref fname) = st.file_name {
                self.virtual_files.insert(fname.clone(), st.records);
            }
        }
        0
    }

    pub fn rewind_unit(&mut self, unit: i32) -> i32 {
        if let Some(st) = self.unit_states.get_mut(&unit) {
            st.cursor = 0;
        }
        0
    }

    pub fn backspace_unit(&mut self, unit: i32) -> i32 {
        if let Some(st) = self.unit_states.get_mut(&unit) {
            st.cursor = st.cursor.saturating_sub(1);
        }
        0
    }

    pub fn endfile_unit(&mut self, unit: i32) -> i32 {
        if let Some(st) = self.unit_states.get_mut(&unit) {
            st.records.truncate(st.cursor);
            if let Some(ref fname) = st.file_name {
                self.virtual_files.insert(fname.clone(), st.records.clone());
            }
        }
        0
    }

    pub fn inquire_file(&self, file: Option<&str>, unit: Option<i32>) -> (bool, i32) {
        if let Some(f) = file.map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let exists = self.virtual_files.contains_key(f) || std::path::Path::new(f).exists();
            let nextrec = if exists {
                self.virtual_files
                    .get(f)
                    .map(|v| (v.len() + 1) as i32)
                    .unwrap_or(1)
            } else {
                0
            };
            return (exists, nextrec);
        }
        if let Some(u) = unit {
            if let Some(st) = self.unit_states.get(&u) {
                return (st.is_open, (st.cursor + 1) as i32);
            }
            return (false, 0);
        }
        (false, 0)
    }

    /// Drain all records written to logical unit 6 (`stdout`) as a newline-terminated String.
    pub fn take_stdout(&mut self) -> String {
        let mut out = String::new();
        if let Some(lines) = self.units.remove(&6) {
            for ln in lines {
                out.push_str(&ln);
                out.push('\n');
            }
        }
        out
    }

    pub fn take_unit(&mut self, unit: i32) -> Vec<String> {
        self.units.remove(&unit).unwrap_or_default()
    }
}

/// GNU Fortran `ETIME` intrinsic (`SUBROUTINE ETIME(TARRAY, RESULT)` or `CALL ETIME(TARRAY)`).
pub fn f_etime(tarray: &mut [f32]) -> f32 {
    if !tarray.is_empty() {
        tarray[0] = 0.0_f32;
    }
    if tarray.len() > 1 {
        tarray[1] = 0.0_f32;
    }
    0.0_f32
}

/// GNU Fortran `IDATE(VALUES)` intrinsic: fills `[day, month, year]`.
///
/// Deterministic by default (1970-01-01) so ports stay bit-comparable against the pinned oracle;
/// set `RUSTY_REAL_CLOCK=1` to use the host's UTC civil date instead.
pub fn f_idate(values: &mut [i32]) {
    if std::env::var_os("RUSTY_REAL_CLOCK").is_some() {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        // Howard Hinnant's civil-from-days algorithm (zero external deps, zero unsafe).
        let z = secs.div_euclid(86_400) + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = (yoe as i64) + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let yr = y + if m <= 2 { 1 } else { 0 };
        if !values.is_empty() {
            values[0] = d as i32;
        }
        if values.len() > 1 {
            values[1] = m as i32;
        }
        if values.len() > 2 {
            values[2] = yr as i32;
        }
        return;
    }
    if !values.is_empty() {
        values[0] = 1;
    }
    if values.len() > 1 {
        values[1] = 1;
    }
    if values.len() > 2 {
        values[2] = 1970;
    }
}

/// GNU Fortran `ITIME(VALUES)` intrinsic: fills `[hour, minute, second]`.
///
/// Deterministic by default (00:00:00) for reproducible parity; `RUSTY_REAL_CLOCK=1` uses the host clock.
pub fn f_itime(values: &mut [i32]) {
    let sod = if std::env::var_os("RUSTY_REAL_CLOCK").is_some() {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        (secs % 86_400) as i32
    } else {
        0
    };
    if !values.is_empty() {
        values[0] = sod / 3600;
    }
    if values.len() > 1 {
        values[1] = (sod % 3600) / 60;
    }
    if values.len() > 2 {
        values[2] = sod % 60;
    }
}

/// GNU Fortran `GETENV(NAME, VALUE)` intrinsic.
pub fn f_getenv(name: &str, value: &mut FStr) {
    let key = name.trim();
    match std::env::var(key) {
        Ok(v) => value.assign_str(&v),
        Err(_) => value.assign_str(""),
    }
}

/// GNU Fortran `EXIT([STATUS])` intrinsic.
pub fn f_exit(status: i32) {
    std::process::exit(status);
}

/// Tokenize a Fortran formatted/list-directed input line into whitespace/comma-separated fields.
pub fn split_read_fields(line: &str) -> Vec<String> {
    line.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect()
}

fn collect_read_fields(toks: &[FmtTok], chars: &[char], pos: &mut usize, out: &mut Vec<String>) {
    for t in toks {
        match t {
            FmtTok::Spaces(n) => {
                *pos = (*pos + *n).min(chars.len());
            }
            FmtTok::Tab(col) => {
                *pos = col.saturating_sub(1).min(chars.len());
            }
            FmtTok::Lit(s) => {
                *pos = (*pos + s.chars().count()).min(chars.len());
            }
            FmtTok::Group(rep, inner) => {
                for _ in 0..*rep {
                    collect_read_fields(inner, chars, pos, out);
                }
            }
            FmtTok::Int(w, _) | FmtTok::Hex(w, _) | FmtTok::Fixed(w, _) | FmtTok::Exp(w, _, _) | FmtTok::Logical(w) => {
                let end = (*pos + *w).min(chars.len());
                let slice: String = if *pos < end { chars[*pos..end].iter().collect() } else { String::new() };
                out.push(slice);
                *pos = end;
            }
            FmtTok::Alpha(w_opt) => {
                let w = w_opt.unwrap_or_else(|| chars.len().saturating_sub(*pos));
                let end = (*pos + w).min(chars.len());
                let slice: String = if *pos < end { chars[*pos..end].iter().collect() } else { String::new() };
                out.push(slice);
                *pos = end;
            }
            FmtTok::Scale(_) | FmtTok::Newline => {}
        }
    }
}

/// Extract fixed-width fields from `line` according to Fortran `FORMAT` spec `spec`.
pub fn split_formatted_fields(spec: &str, line: &str) -> Vec<String> {
    let toks = parse_fmt_tokens(strip_fmt_parens(spec));
    let chars: Vec<char> = line.chars().collect();
    let mut fields = Vec::new();
    let mut pos = 0usize;
    collect_read_fields(&toks, &chars, &mut pos, &mut fields);
    if fields.is_empty() {
        return split_read_fields(line);
    }
    fields
}

pub fn parse_f_a4_i32(tok: &str) -> i32 {
    let mut buf = [b' '; 4];
    for (i, ch) in tok.chars().take(4).enumerate() {
        buf[i] = (ch as u32 & 0xFF) as u8;
    }
    i32::from_le_bytes(buf)
}

pub fn parse_f_a4_f32(tok: &str) -> f32 {
    f32::from_bits(parse_f_a4_i32(tok) as u32)
}

pub fn parse_f_i32(tok: &str) -> i32 {
    tok.trim().parse::<i32>().unwrap_or(0)
}

pub fn parse_f_f32(tok: &str) -> f32 {
    tok.trim().replace(['D', 'd'], "e").parse::<f32>().unwrap_or(0.0)
}

pub fn parse_f_f64(tok: &str) -> f64 {
    tok.trim().replace(['D', 'd'], "e").parse::<f64>().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hollerith_roundtrip() {
        assert_eq!(a4(b"    "), 0x2020_2020);
        assert_eq!(a4(b" (NO"), 0x4F4E_2820);
        assert_eq!(a4(b"NE) "), 0x2029_454E);
        assert_eq!(a4_string(a4(b"XCHK")), "XCHK");
    }

    #[test]
    fn wordbuf_type_pun() {
        let mut buf = WordBuf::new(4);
        buf.set_f64(1, std::f64::consts::PI);
        assert_eq!(buf.get_f64(1).to_bits(), std::f64::consts::PI.to_bits());
        buf.set_i32(3, 42);
        assert_eq!(buf.get_i32(3), 42);
    }

    #[test]
    fn format_matches_gfortran() {
        let s = format_record(
            "'CASE ', I1, ' FILE=', I4, ' NAME=', Z8.8, 1X, Z8.8",
            &[
                FmtArg::Int(1),
                FmtArg::Int(101),
                FmtArg::Int(0x4341_5345),
                FmtArg::Int(0x2020_2020),
            ],
        );
        assert_eq!(s, "CASE 1 FILE= 101 NAME=43415345 20202020");

        let f = format_record("'SUM=', F10.4, ' ERR=', D12.4", &[FmtArg::Double(12.5), FmtArg::Double(0.0025)]);
        assert_eq!(f, "SUM=   12.5000 ERR=  0.2500D-02");
    }

    #[test]
    fn io_runtime_file_ops() {
        let mut io = IoRuntime::new();
        assert_eq!(io.open_unit(10, Some("no_such_file.dat"), Some("OLD")), 2);
        assert_eq!(io.open_unit(10, Some("test.dat"), Some("UNKNOWN")), 0);
        io.write_formatted(10, "I4", &[FmtArg::Int(42)]);
        io.write_formatted(10, "I4", &[FmtArg::Int(99)]);
        assert_eq!(io.inquire_file(Some("test.dat"), None), (true, 3));
        assert_eq!(io.rewind_unit(10), 0);
        assert_eq!(io.read_line(10).as_deref(), Some("  42"));
        assert_eq!(io.backspace_unit(10), 0);
        assert_eq!(io.read_line(10).as_deref(), Some("  42"));
        assert_eq!(io.endfile_unit(10), 0);
        assert_eq!(io.read_line(10), None);
        assert_eq!(io.close_unit(10, true), 0);
        assert_eq!(io.inquire_file(Some("test.dat"), None).0, false);
    }
}
