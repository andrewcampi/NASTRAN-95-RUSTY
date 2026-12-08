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
    (i - 1) as usize
}

/// Convert a 1-based 2D Fortran subscript `(i, j)` with leading dimension `lda`
/// (column-major order) into a 0-based Rust slice index.
#[inline]
pub fn f_idx2(i: i32, j: i32, lda: i32) -> usize {
    ((i - 1) + (j - 1) * lda) as usize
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

#[derive(Clone, Debug)]
enum FmtTok {
    Lit(String),
    Spaces(usize),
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
        // Optional repeat count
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
            'Z' => Some(FmtTok::Hex(w.unwrap_or(8), d)),
            'F' => Some(FmtTok::Fixed(w.unwrap_or(10), d.unwrap_or(3))),
            'E' | 'D' => Some(FmtTok::Exp(w.unwrap_or(12), d.unwrap_or(4), ch)),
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

fn eval_fmt_tokens(toks: &[FmtTok], args: &[FmtArg], arg_idx: &mut usize, out: &mut String) {
    for t in toks {
        match t {
            FmtTok::Lit(s) => out.push_str(s),
            FmtTok::Spaces(n) => {
                for _ in 0..*n {
                    out.push(' ');
                }
            }
            FmtTok::Newline => out.push('\n'),
            FmtTok::Group(rep, inner) => {
                for _ in 0..*rep {
                    eval_fmt_tokens(inner, args, arg_idx, out);
                }
            }
            FmtTok::Int(w, m) => {
                if *arg_idx >= args.len() {
                    return;
                }
                let val = match &args[*arg_idx] {
                    FmtArg::Int(v) => *v,
                    FmtArg::Float(v) => *v as i32,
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
                    return;
                }
                let val = match &args[*arg_idx] {
                    FmtArg::Int(v) => *v,
                    _ => 0,
                };
                *arg_idx += 1;
                out.push_str(&fmt_z(val, *w, m.unwrap_or(1)));
            }
            FmtTok::Fixed(w, d) => {
                if *arg_idx >= args.len() {
                    return;
                }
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
                    return;
                }
                let val = match &args[*arg_idx] {
                    FmtArg::Float(v) => *v as f64,
                    FmtArg::Double(v) => *v,
                    FmtArg::Int(v) => *v as f64,
                    _ => 0.0,
                };
                *arg_idx += 1;
                out.push_str(&fmt_e(val, *w, *d, *ch));
            }
            FmtTok::Alpha(w) => {
                if *arg_idx >= args.len() {
                    return;
                }
                let s = match &args[*arg_idx] {
                    FmtArg::Str(s) => s.clone(),
                    FmtArg::Int(v) => a4_string(*v),
                    _ => String::new(),
                };
                *arg_idx += 1;
                match w {
                    Some(width) => {
                        if s.len() >= *width {
                            out.push_str(&s[..*width]);
                        } else {
                            out.push_str(&" ".repeat(*width - s.len()));
                            out.push_str(&s);
                        }
                    }
                    None => out.push_str(&s),
                }
            }
            FmtTok::Logical(w) => {
                if *arg_idx >= args.len() {
                    return;
                }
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
}

/// Format a Fortran `WRITE(unit, fmt) args...` record into a `String` (without trailing newline).
pub fn format_record(spec: &str, args: &[FmtArg]) -> String {
    let toks = parse_fmt_tokens(spec);
    let mut out = String::new();
    let mut idx = 0;
    loop {
        let before = idx;
        eval_fmt_tokens(&toks, args, &mut idx, &mut out);
        if idx >= args.len() || idx == before {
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
    if n <= 0 { a } else if n >= 32 { 0 } else { ((a as u32) << (n as u32)) as i32 }
}

#[inline]
pub fn rshift(a: i32, n: i32) -> i32 {
    if n <= 0 { a } else if n >= 32 { 0 } else { ((a as u32) >> (n as u32)) as i32 }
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
}
