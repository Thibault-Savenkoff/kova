// Code used both by `kova run` (src/interp.rs) and by the runtime of `kova build` (runtime/),
// so that the two print and compute the same thing from one copy. Only `core` and `alloc`
// here: the runtime has no `std`.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

/// The capital (`upper`) or small letter of `c`, for the Latin, Greek and Cyrillic alphabets;
/// any other character stays. Rust's own `to_uppercase` knows all of Unicode, but its tables
/// are in `std`, which the runtime does not have.
pub const PACKINGS: [&str; 3] = ["deflate", "inflate", "crc32"];
/// The most `data.inflate` gives without `at_most(…)`, 256 MB: DEFLATE packs up to 1000 times, so a
/// small file from someone else could fill the memory. `src/library/{compress,zip}.kova` say the same.
pub const INFLATED: i64 = 1 << 28;

/// `c.is_letter` and the others: the number of each is what `char_test` receives.
pub const CHAR_TESTS: [&str; 7] = ["is_letter", "is_digit", "is_space", "is_upper", "is_lower", "to_upper", "to_lower"];

pub fn char_test(c: i64, test: i64) -> i64 {
    let Some(c) = u32::try_from(c).ok().and_then(char::from_u32) else { return 0 };
    match test {
        0 => c.is_alphabetic() as i64,
        1 => c.is_ascii_digit() as i64,
        2 => c.is_whitespace() as i64,
        3 => c.is_uppercase() as i64,
        4 => c.is_lowercase() as i64,
        5 => case_of(c, true) as i64,
        _ => case_of(c, false) as i64,
    }
}

pub fn case_of(c: char, upper: bool) -> char {
    let c = c as u32;
    let pairs = |c: u32, even_upper: bool| {
        let ranges: &[(u32, u32)] = if even_upper { &[(0x100, 0x12F), (0x132, 0x137), (0x14A, 0x177)] } else { &[(0x139, 0x148), (0x179, 0x17E)] };
        ranges.iter().any(|&(a, b)| (a..=b).contains(&c))
    };
    let code = if upper {
        match c {
            0x61..=0x7A | 0x3B1..=0x3C9 | 0x430..=0x44F if c != 0x3C2 => c - 32,
            0xE0..=0xFE if c != 0xF7 => c - 32,
            0xFF => 0x178,
            0x3C2 => 0x3A3,
            0x450..=0x45F => c - 80,
            _ if pairs(c, true) && c % 2 == 1 => c - 1,
            _ if pairs(c, false) && c % 2 == 0 => c - 1,
            _ => c,
        }
    } else {
        match c {
            0x41..=0x5A | 0x391..=0x3A9 | 0x410..=0x42F if c != 0x3A2 => c + 32,
            0xC0..=0xDE if c != 0xD7 => c + 32,
            0x178 => 0xFF,
            0x400..=0x40F => c + 80,
            _ if pairs(c, true) && c % 2 == 0 => c + 1,
            _ if pairs(c, false) && c % 2 == 1 => c + 1,
            _ => c,
        }
    };
    char::from_u32(code).expect("a letter of the table")
}

/// `s.to_float`: an optional `-`, digits, then maybe `.` and digits, then maybe `e`, a sign and
/// digits; `None` if infinite.
pub fn parse_float(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let mut i = 0;
    let digits = |i: &mut usize| {
        let d = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i > d
    };
    if b.first() == Some(&b'-') {
        i += 1;
    }
    if !digits(&mut i) {
        return None;
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        if !digits(&mut i) {
            return None;
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        if !digits(&mut i) {
            return None;
        }
    }
    let v: f64 = if i == b.len() { s.parse().ok()? } else { return None };
    v.is_finite().then_some(v)
}

/// The maths Rust's `core` doesn't have (`kir::Math`, in its order), from `libm`: musl's, in Rust,
/// with no instruction of the processor, so the same digits in `kova run` and `kova build` on
/// every system (PLAN Part 4 "Maths").
pub fn math(op: i64, x: f64, y: f64) -> f64 {
    match op {
        0 => libm::sin(x),
        1 => libm::cos(x),
        2 => libm::tan(x),
        3 => libm::asin(x),
        4 => libm::acos(x),
        5 => libm::atan(x),
        6 => ln(x),
        7 => log10(x),
        8 => exp(x),
        _ => pow(x, y),
    }
}

// `exp`, `ln`, `log10` and `pow` exactly rounded (the Float nearest to the true value, like
// Python's on Linux), where `libm`'s may be one last digit off (`1.0.exp` = 2.7182818284590455):
// computed with about 32 digits ("double-double": a Float plus the small Float it misses), then
// rounded. The rare cases (NaN, infinities, results near the limits or tiny) go to `libm`.

/// `hi + lo`, with `|lo|` under half a last digit of `hi`.
#[derive(Clone, Copy)]
struct Dd(f64, f64);

/// `a + b` exactly (Knuth).
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let v = s - a;
    Dd(s, (a - (s - v)) + (b - v))
}

/// `a * b` exactly (Dekker: each cut into two halves of 26 bits).
fn two_prod(a: f64, b: f64) -> Dd {
    let p = a * b;
    let split = |x: f64| {
        let t = 134217729.0 * x;
        let hi = t - (t - x);
        (hi, x - hi)
    };
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    Dd(p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}

impl Dd {
    fn add(self, o: Dd) -> Dd {
        let s = two_sum(self.0, o.0);
        let t = two_sum(self.1, o.1);
        let s = two_sum(s.0, s.1 + t.0);
        two_sum(s.0, s.1 + t.1)
    }
    fn neg(self) -> Dd {
        Dd(-self.0, -self.1)
    }
    fn mul(self, o: Dd) -> Dd {
        let p = two_prod(self.0, o.0);
        two_sum(p.0, p.1 + (self.0 * o.1 + self.1 * o.0))
    }
    fn div(self, o: Dd) -> Dd {
        let q = self.0 / o.0;
        let r = self.add(o.mul(Dd(q, 0.0)).neg());
        let q2 = r.0 / o.0;
        let r = r.add(o.mul(Dd(q2, 0.0)).neg());
        two_sum(q, q2).add(Dd(r.0 / o.0, 0.0))
    }
    fn round(self) -> f64 {
        self.0 + self.1
    }
}

// Written from Python's `decimal` with 80 digits.
/// `e^(j/32)` for j from -12 to 12.
const EXP_TABLE: [Dd; 25] = [
    Dd(0.6872892787909722, -3.7088003061371396e-17),
    Dd(0.7091061824373984, -1.2868055655346304e-17),
    Dd(0.7316156289466418, 8.35576468031604e-18),
    Dd(0.7548396019890073, -9.844076038651084e-18),
    Dd(0.7788007830714049, -1.0231869534531498e-17),
    Dd(0.8035225736890608, -3.661886830920417e-17),
    Dd(0.8290291181804004, -2.7604408719539223e-17),
    Dd(0.8553453273074225, 1.7204900005057594e-17),
    Dd(0.8824969025845955, -5.224526916735663e-17),
    Dd(0.9105103613800342, -3.325048324577564e-17),
    Dd(0.9394130628134758, -2.152447043447057e-17),
    Dd(0.9692332344763441, -4.801151707083219e-17),
    Dd(1.0, 0.0),
    Dd(1.0317434074991028, -8.944417741043132e-17),
    Dd(1.0644944589178593, 1.0872888143211957e-16),
    Dd(1.0982851403078258, 9.070644949793751e-17),
    Dd(1.1331484530668263, -5.370737708558031e-18),
    Dd(1.1691184461695043, 6.945488167320411e-17),
    Dd(1.2062302494209807, 3.9295715071105525e-17),
    Dd(1.2445201077660952, -7.440512295261056e-17),
    Dd(1.2840254166877414, 8.968972781793724e-17),
    Dd(1.3247847587288655, 9.422682377542367e-17),
    Dd(1.3668379411737963, 5.1449446596411544e-17),
    Dd(1.4102260349257107, -4.1758810273684196e-17),
    Dd(1.4549914146182013, 8.517923078996071e-17),
];
/// `ln(1 + j/64)` for j from -19 to 27.
const LN_TABLE: [Dd; 47] = [
    Dd(-0.3522205935893521, -5.7233316949182485e-18),
    Dd(-0.33024168687057687, 1.0828321637483858e-17),
    Dd(-0.3087354816496133, 1.6199186085148102e-17),
    Dd(-0.2876820724517809, -2.607160616442564e-17),
    Dd(-0.26706278524904525, 7.32891532732017e-18),
    Dd(-0.24686007793152578, -1.361743371748368e-17),
    Dd(-0.22705745063534608, -9.551415762738488e-18),
    Dd(-0.2076393647782445, -1.2053243216686129e-17),
    Dd(-0.18859116980755003, 7.432164219196925e-18),
    Dd(-0.16989903679539747, 4.868008764439071e-19),
    Dd(-0.15154989812720093, -5.1669593684615594e-18),
    Dd(-0.13353139262452263, 3.664457663660085e-18),
    Dd(-0.1158318155251217, -4.338484369808096e-18),
    Dd(-0.09844007281325252, 4.439009633675136e-18),
    Dd(-0.0813456394539524, -5.07707635593117e-18),
    Dd(-0.06453852113757118, 6.470486661692933e-18),
    Dd(-0.048009219186360606, -1.4390903347292205e-18),
    Dd(-0.0317486983145803, -3.0382263084680858e-18),
    Dd(-0.015748356968139168, -1.0021578630528974e-18),
    Dd(0.0, 0.0),
    Dd(0.015504186535965254, -3.278321022892429e-19),
    Dd(0.030771658666753687, 1.0431732029005968e-18),
    Dd(0.0458095360312942, 1.902959866474257e-18),
    Dd(0.06062462181643484, 2.6424025938726934e-18),
    Dd(0.07522342123758753, -5.930604196293241e-18),
    Dd(0.08961215868968714, -5.4268129336647135e-18),
    Dd(0.10379679368164356, 5.47772415726659e-18),
    Dd(0.11778303565638346, -1.1971685747593677e-18),
    Dd(0.13157635778871926, 1.1123000879729588e-17),
    Dd(0.1451820098444979, 8.242418783022475e-18),
    Dd(0.15860503017663857, 1.1257003872182592e-17),
    Dd(0.17185025692665923, -6.0224538210113705e-18),
    Dd(0.184922338494012, 3.0236614153574064e-18),
    Dd(0.19782574332991987, 1.2821194372980142e-17),
    Dd(0.21056476910734964, -4.249405314729895e-18),
    Dd(0.22314355131420976, -9.091270597324799e-18),
    Dd(0.2355660713127669, -2.3943371495187355e-18),
    Dd(0.24783616390458127, -1.2432209578702523e-17),
    Dd(0.25995752443692605, 2.069806938978935e-17),
    Dd(0.27193371548364176, 7.83319637697442e-19),
    Dd(0.2837681731306446, -2.032665581126656e-17),
    Dd(0.2954642128938359, -2.16461086040599e-17),
    Dd(0.3070250352949119, -1.2319916200101964e-17),
    Dd(0.3184537311185346, 2.7114779367326236e-17),
    Dd(0.329753286372468, 2.122020616196946e-18),
    Dd(0.3409265869705932, 1.7467136443544747e-17),
    Dd(0.3519764231571782, -1.2953893030191963e-17),
];
/// `1/n!` for n from 0 to 13.
const INVERSE_FACTORIALS: [Dd; 14] = [
    Dd(1.0, 0.0),
    Dd(1.0, 0.0),
    Dd(0.5, 0.0),
    Dd(0.16666666666666666, 9.25185853854297e-18),
    Dd(0.041666666666666664, 2.3129646346357427e-18),
    Dd(0.008333333333333333, 1.1564823173178714e-19),
    Dd(0.001388888888888889, -5.300543954373577e-20),
    Dd(0.0001984126984126984, 1.7209558293420705e-22),
    Dd(2.48015873015873e-05, 2.1511947866775882e-23),
    Dd(2.7557319223985893e-06, -1.858393274046472e-22),
    Dd(2.755731922398589e-07, 2.3767714622250297e-23),
    Dd(2.505210838544172e-08, -1.448814070935912e-24),
    Dd(2.08767569878681e-09, -1.20734505911326e-25),
    Dd(1.6059043836821613e-10, 1.2585294588752098e-26),
];
/// `1/(2n+1)` for n from 0 to 7.
const INVERSE_ODDS: [Dd; 8] = [
    Dd(1.0, 0.0),
    Dd(0.3333333333333333, 1.850371707708594e-17),
    Dd(0.2, -1.1102230246251566e-17),
    Dd(0.14285714285714285, 7.93016446160826e-18),
    Dd(0.1111111111111111, 6.1679056923619804e-18),
    Dd(0.09090909090909091, -2.523234146875356e-18),
    Dd(0.07692307692307693, -4.270088556250602e-18),
    Dd(0.06666666666666667, 9.251858538542971e-19),
];
const LN2: Dd = Dd(0.6931471805599453, 2.3190468138462996e-17);
const LN10: Dd = Dd(2.302585092994046, -2.1707562233822494e-16);

/// `2^k` times a Float whose result stays a normal Float (exact); `k` up to 1024.
fn times_power_of_2(x: f64, k: i64) -> f64 {
    if k > 1023 {
        return times_power_of_2(x * 2.0, k - 1);
    }
    x * f64::from_bits(((k + 1023) as u64) << 52)
}

/// Where `e^x` is a normal Float: from about 2.2e-308 to 1.8e308.
const EXP_RANGE: core::ops::Range<f64> = -708.39..709.78;

/// `e^x` for a double-double `x` in `EXP_RANGE`: `x = k·ln 2 + j/32 + r` with `|r| ≤ 1/64`,
/// `e^r` by 14 terms of its series; rounded, then moved by `2^k`, exact while the result is a
/// normal Float.
fn exp_dd(x: Dd) -> f64 {
    let k = libm::round(x.0 / LN2.0);
    let r = x.add(LN2.mul(Dd(k, 0.0)).neg());
    let j = libm::round(r.0 * 32.0);
    let r = r.add(Dd(-j / 32.0, 0.0));
    let mut t = INVERSE_FACTORIALS[13];
    for c in INVERSE_FACTORIALS[..13].iter().rev() {
        t = t.mul(r).add(*c);
    }
    times_power_of_2(EXP_TABLE[(j + 12.0) as usize].mul(t).round(), k as i64)
}

/// `ln x` for a normal `x > 0`: `x = m·2^e` with `m` in [√½, √2), `m` near `c = 1 + j/64`,
/// `ln m = ln c + 2·atanh((m-c)/(m+c))`, the last by 8 terms of its series.
fn ln_dd(x: f64) -> Dd {
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7FF) as i64 - 1023;
    let mut m = f64::from_bits(bits & 0x000F_FFFF_FFFF_FFFF | 0x3FF0_0000_0000_0000);
    if m > core::f64::consts::SQRT_2 {
        m /= 2.0;
        e += 1;
    }
    let j = libm::round((m - 1.0) * 64.0);
    let c = 1.0 + j / 64.0;
    let s = Dd(m - c, 0.0).div(two_sum(m, c));
    let s2 = s.mul(s);
    let mut t = INVERSE_ODDS[7];
    for c in INVERSE_ODDS[..7].iter().rev() {
        t = t.mul(s2).add(*c);
    }
    let atanh = Dd(2.0, 0.0).mul(s).mul(t);
    LN2.mul(Dd(e as f64, 0.0)).add(LN_TABLE[(j + 19.0) as usize]).add(atanh)
}

fn is_normal(x: f64) -> bool {
    x.is_finite() && x.abs() >= f64::MIN_POSITIVE
}

fn exp(x: f64) -> f64 {
    if !EXP_RANGE.contains(&x) {
        return libm::exp(x);
    }
    exp_dd(Dd(x, 0.0))
}

fn ln(x: f64) -> f64 {
    if !(is_normal(x) && x > 0.0) {
        return libm::log(x);
    }
    ln_dd(x).round()
}

fn log10(x: f64) -> f64 {
    if !(is_normal(x) && x > 0.0) {
        return libm::log10(x);
    }
    ln_dd(x).div(LN10).round()
}

/// `x^y = e^(y·ln x)`; a negative `x` with a whole `y` gives its sign.
fn pow(x: f64, y: f64) -> f64 {
    let whole = y == libm::trunc(y);
    if !(is_normal(x) && y.is_finite() && x != 1.0 && y != 0.0) || (x < 0.0 && !whole) {
        return libm::pow(x, y);
    }
    let t = ln_dd(x.abs()).mul(Dd(y, 0.0));
    if !EXP_RANGE.contains(&t.0) {
        return libm::pow(x, y);
    }
    let r = exp_dd(t);
    // An odd whole `y`: `(-2)^3 = -8`; `|y| ≥ 2^53` is even.
    if x < 0.0 && y.abs() < 9007199254740992.0 && libm::fmod(y, 2.0) != 0.0 { -r } else { r }
}

/// `s.to_int`: an optional `-` then digits only, within the range of an `Int`
/// (`kova run` and `kova build` alike).
pub fn parse_int(s: &str) -> Option<i64> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// A Float the way Kova shows it: `3.0`, `0.30000000000000004`, `1e16`, `NaN`, `-inf`.
///
/// The shortest digits that give back exactly the number (on a tie, the even digit,
/// like Python). Scientific notation below 0.0001 and from 10^16 on.
pub fn float_text(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf" } else { "-inf" }.into();
    }
    let a = x.abs();
    let (digits, exp) = shortest(a);
    let digits: String = digits.iter().map(|d| (b'0' + d) as char).collect();
    let n = digits.len() as i32;
    let body = if a == 0.0 || (1e-4..1e16).contains(&a) {
        if exp >= 0 {
            let int_part: String =
                (0..=exp).map(|i| digits.as_bytes().get(i as usize).map_or('0', |&c| c as char)).collect();
            let decimals = if n > exp + 1 { &digits[exp as usize + 1..] } else { "0" };
            format!("{int_part}.{decimals}")
        } else {
            format!("0.{}{digits}", "0".repeat((-exp - 1) as usize))
        }
    } else if n > 1 {
        format!("{}.{}e{exp}", &digits[..1], &digits[1..])
    } else {
        format!("{digits}e{exp}")
    };
    format!("{}{body}", if x.is_sign_negative() { "-" } else { "" })
}

/// The shortest digits of `a` (≥ 0) that give back `a`, and the exponent of the first one.
/// Rust's `{:e}` finds how many are needed; on a tie between two of that many, it may take the
/// higher one, so the number rounded to that many (the even digit on a tie) is taken when it
/// also gives back `a`. Checked against the exact digits on 8.6 million Floats (2026-10-22).
fn shortest(a: f64) -> (Vec<u8>, i32) {
    let digits = |s: &str| {
        let (m, e) = s.split_once('e').unwrap();
        (m.bytes().filter(|&c| c != b'.').map(|c| c - b'0').collect::<Vec<u8>>(), e.parse::<i32>().unwrap())
    };
    let (d, e) = digits(&format!("{a:e}"));
    let rounded = format!("{a:.*e}", d.len() - 1);
    if rounded.parse::<f64>() == Ok(a) {
        let (mut r, e) = digits(&rounded);
        while r.len() > 1 && r.last() == Some(&0) {
            r.pop();
        }
        return (r, e);
    }
    (d, e)
}

/// Element `i` of a Map or a Set goes out of its index (`s`, its slots: `s[0]` = the number of
/// elements in it, then (key's number, position + 1) pairs): its place is emptied, the next keys
/// moved back towards their own place, as linear probing needs, and the positions after it move
/// back by one (index made by `find_in_index` in src/kir.rs).
pub fn unindex(s: &mut [i64], i: i64) {
    let cap = s.len() as i64 / 2 - 1;
    if i >= s[0] {
        return; // not in the index yet
    }
    let mut j = 0;
    for k in 1..=cap as usize {
        if s[2 * k + 1] == i + 1 {
            j = k as i64;
        }
        if s[2 * k + 1] > i + 1 {
            s[2 * k + 1] -= 1;
        }
    }
    s[0] -= 1;
    let mut k = j % cap + 1;
    while s[2 * k as usize + 1] != 0 {
        let home = s[2 * k as usize] % cap + 1;
        // `k` stays if its own place lies after `j` (cyclically, up to `k`).
        let stays = if j < k { j < home && home <= k } else { j < home || home <= k };
        if !stays {
            s[2 * j as usize] = s[2 * k as usize];
            s[2 * j as usize + 1] = s[2 * k as usize + 1];
            j = k;
        }
        k = k % cap + 1;
    }
    s[2 * j as usize] = 0;
    s[2 * j as usize + 1] = 0;
}

/// A number for a text (FNV-1a), for the index of a Map or a Set (`StrOp::Hash`).
pub fn hash(text: &str) -> i64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) as i64
}

/// `random(from..to)`, `to` excluded, `from < to` checked before by src/kir.rs; `state` =
/// splitmix64's, started from `KOVA_SEED` (so that a run can be made again) or from the clock.
/// Draws again above the last whole multiple of the range's size, so that each number is as likely.
pub fn random(state: &mut u64, from: i64, to: i64) -> i64 {
    let mut next = || {
        *state = state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = *state;
        z = (z ^ z >> 30).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ z >> 27).wrapping_mul(0x94D049BB133111EB);
        z ^ z >> 31
    };
    let n = (to as u64).wrapping_sub(from as u64);
    let limit = u64::MAX - u64::MAX % n;
    let x = loop {
        let x = next();
        if x < limit {
            break x;
        }
    };
    (from as u64).wrapping_add(x % n) as i64
}

/// `secure.random(from..to)` (PLAN Part 4 "The library after Python, step 3"): like `random`, but
/// from the system's unguessable chance (`fill` puts 8 such bytes in its array).
pub fn secure_random(fill: &mut dyn FnMut(&mut [u8; 8]), from: i64, to: i64) -> i64 {
    let n = (to as u64).wrapping_sub(from as u64);
    let limit = u64::MAX - u64::MAX % n;
    let x = loop {
        let mut b = [0; 8];
        fill(&mut b);
        let x = u64::from_le_bytes(b);
        if x < limit {
            break x;
        }
    };
    (from as u64).wrapping_add(x % n) as i64
}

/// How bytes are written as a text: a number passed to `bytes_text` and `text_bytes`.
pub const BYTE_FORMS: [&str; 5] = ["text", "hex", "base64", "base64url", "sha256"];

/// `data.to_hex` and the others: `none` only for `to_text` of bytes that are not UTF-8.
pub fn bytes_text(form: i64, bytes: &[u8]) -> Option<String> {
    match form {
        0 => String::from_utf8(bytes.to_vec()).ok(),
        1 => Some(hex(bytes)),
        2 | 3 => Some(crate::crypto::base64(bytes, form == 3)),
        _ => Some(hex(&crate::crypto::sha256(bytes))),
    }
}

/// `s.to_bytes` and `List<Int>.from_hex`, `from_base64`: `None` if the text is not such a code.
pub fn text_bytes(form: i64, text: &str) -> Option<Vec<u8>> {
    match form {
        0 => Some(text.as_bytes().to_vec()),
        1 => text
            .as_bytes()
            .chunks(2)
            .map(|c| Some(((*c.first()? as char).to_digit(16)? * 16 + (*c.get(1)? as char).to_digit(16)?) as u8))
            .collect(),
        _ => crate::crypto::from_base64(text, form == 3),
    }
}

/// `secure.token(n)`: `n` bytes of chance, written in hexadecimal (2 digits each).
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `secure.uuid` from 16 bytes of chance: version 4 (RFC 9562), `3f2b8c1e-9d4a-4f6b-8e21-5c7d0a9b1e34`.
pub fn uuid(mut b: [u8; 16]) -> String {
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h = hex(&b);
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

/// `l.mean` of a List that is not empty (src/kir.rs checks it): its slots, Floats as their bits
/// if `float`. Floats are added with Neumaier's correction, so that `[1e16, 1.0, -1e16]` gives
/// `1.0 / 3`, not 0.
pub fn mean(values: &[i64], float: bool) -> f64 {
    let n = values.len() as f64;
    if !float {
        return wide(values.iter().map(|&v| v as i128).sum()) / n;
    }
    let (mut sum, mut lost) = (0.0f64, 0.0f64);
    for &v in values {
        let x = f64::from_bits(v as u64);
        let t = sum + x;
        lost += if sum.abs() >= x.abs() { (sum - t) + x } else { (x - t) + sum };
        sum = t;
    }
    (sum + lost) / n
}

/// An `i128` as a Float, by its two halves: `as f64` would call `__floattidf`, which the Windows
/// runtime does not have.
fn wide(x: i128) -> f64 {
    (x >> 64) as i64 as f64 * 18446744073709551616.0 + x as u64 as f64
}

/// `x.fixed(digits)`: always that many decimals.
pub fn fixed(x: f64, digits: i64) -> String {
    format!("{:.*}", digits.clamp(0, 30) as usize, x)
}

/// `x.round(digits)`.
pub fn round_to(x: f64, digits: i64) -> f64 {
    fixed(x, digits).parse().unwrap_or(x)
}

/// `l.median` of a List that is not empty: the middle value once sorted, or halfway between the
/// two middle ones.
pub fn median(values: &[i64], float: bool) -> f64 {
    let mut v = values.to_vec();
    let m = v.len() / 2;
    if !float {
        v.sort_unstable();
        return if v.len() % 2 == 1 { v[m] as f64 } else { wide(v[m - 1] as i128 + v[m] as i128) / 2.0 };
    }
    let mut x: Vec<f64> = v.iter().map(|&b| f64::from_bits(b as u64)).collect();
    x.sort_unstable_by(f64::total_cmp);
    if x.len() % 2 == 1 { x[m] } else { x[m - 1] + (x[m] - x[m - 1]) / 2.0 }
}

/// `KOVA_SEED`'s value, if it is a number (it must start with a digit).
pub fn seed(value: Option<&str>) -> Option<u64> {
    value.filter(|s| s.starts_with(|c: char| c.is_ascii_digit())).and_then(|s| s.parse().ok())
}

/// `s.to_date` (`time` false: `2026-10-23`) and `s.to_datetime` (`2026-10-23 14:05:30`): exactly
/// what Kova shows, giving the days (or seconds) since 1970-01-01; `None` if the day does not exist.
pub fn parse_date(s: &str, time: bool) -> Option<i64> {
    let b = s.as_bytes();
    let shape: &[u8] = if time { b"dddd-dd-dd dd:dd:dd" } else { b"dddd-dd-dd" };
    if b.len() != shape.len() || !b.iter().zip(shape).all(|(c, k)| if *k == b'd' { c.is_ascii_digit() } else { c == k }) {
        return None;
    }
    let n = |at: usize, len: usize| b[at..at + len].iter().fold(0, |n, c| n * 10 + (c - b'0') as i64);
    let (y, m, d) = (n(0, 4), n(5, 2), n(8, 2));
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let length = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if y < 1 || !(1..=12).contains(&m) || d < 1 || d > length[m as usize - 1] {
        return None;
    }
    let days = days_from_civil(y, m, d);
    if !time {
        return Some(days);
    }
    let (h, min, sec) = (n(11, 2), n(14, 2), n(17, 2));
    (h <= 23 && min <= 59 && sec <= 59).then(|| days * 86400 + h * 3600 + min * 60 + sec)
}

/// The days since 1970-01-01 of a day (Howard Hinnant's `days_from_civil`, as src/kir.rs emits it).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468
}

/// A `Date` (days since 1970-01-01) or a `DateTime` (seconds) as `print` shows it:
/// `2026-10-25`, `2026-10-25 14:30:00` (src/kir.rs `date_pieces`).
pub fn date_text(v: i64, time: bool) -> String {
    let days = if time { v.div_euclid(86400) } else { v };
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    let day = format!("{y:04}-{m:02}-{d:02}");
    if !time {
        return day;
    }
    let s = v.rem_euclid(86400);
    format!("{day} {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// The year of a number of days since 1970-01-01.
#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its local time
fn year_of(days: i64) -> i64 {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    yoe + era * 400 + if (5 * doy + 2) / 153 >= 10 { 1 } else { 0 }
}

/// The seconds to add to `utc` (seconds since 1970) to get the local time, on Linux and macOS:
/// `tz` is `$TZ`, `read` reads a file. A time zone file (`/etc/localtime`) ends with the rule of
/// its present and future years, `CET-1CEST,M3.5.0,M10.5.0/3`, which is all `Date.today` needs;
/// `$TZ` may also be such a rule itself. UTC when nothing is found.
#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its local time
pub fn local_offset(utc: i64, tz: Option<&str>, read: &dyn Fn(&str) -> Option<Vec<u8>>) -> i64 {
    // The last line of a file of version 2 or later.
    let rule_of = |f: Vec<u8>| -> Option<String> {
        let ok = f.starts_with(b"TZif") && f.len() > 5 && f[4] >= b'2' && f.ends_with(b"\n");
        let line = f[..f.len() - 1].rsplit(|&b| b == b'\n').next()?;
        ok.then(|| String::from_utf8_lossy(line).into())
    };
    let rule = match tz.map(|t| t.strip_prefix(':').unwrap_or(t)).filter(|t| !t.is_empty()) {
        None => read("/etc/localtime").and_then(rule_of),
        Some(t) if t.starts_with('/') => read(t).and_then(rule_of),
        Some(t) => read(&format!("/usr/share/zoneinfo/{t}")).and_then(rule_of).or_else(|| Some(t.into())),
    };
    rule.and_then(|r| offset_by_rule(r.as_bytes(), utc)).unwrap_or(0)
}

/// A POSIX time zone rule read from its start: `CET-1CEST,M3.5.0,M10.5.0/3` = "CET" one hour
/// east of UTC (the sign is the other way round), "CEST" one more hour from March's last Sunday
/// at 2:00 to October's last Sunday at 3:00.
#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its local time
struct Rule<'a>(&'a [u8]);

#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its local time
impl Rule<'_> {
    fn peek(&self) -> Option<u8> {
        self.0.first().copied()
    }

    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == Some(c);
        if found {
            self.0 = &self.0[1..];
        }
        found
    }

    /// `CET`, or `<+0330>` for a name with signs and digits.
    fn name(&mut self) -> Option<()> {
        let n = if self.eat(b'<') { self.0.iter().position(|&c| c == b'>')? + 1 } else { self.0.iter().take_while(|c| c.is_ascii_alphabetic()).count() };
        (n >= 3).then(|| self.0 = &self.0[n..])
    }

    fn number(&mut self) -> Option<i64> {
        let n = self.0.iter().take_while(|c| c.is_ascii_digit()).count();
        let v = core::str::from_utf8(&self.0[..n]).ok()?.parse().ok()?;
        self.0 = &self.0[n..];
        Some(v)
    }

    /// `-1`, `+5:30`, `2:00:00`: seconds.
    fn time(&mut self) -> Option<i64> {
        let sign = if self.eat(b'-') { -1 } else { self.eat(b'+'); 1 };
        let mut t = self.number()? * 3600;
        for k in [60, 1] {
            if !self.eat(b':') {
                break;
            }
            t += self.number()? * k;
        }
        Some(sign * t)
    }

    /// `,M3.5.0/3` (month, week 1 to 5 = the last, day 0 = Sunday), `,J60` (1 to 365, never
    /// February 29), `,59` (0 to 365): that day of `year` at its time, in local seconds.
    fn change(&mut self, year: i64) -> Option<i64> {
        if !self.eat(b',') {
            return None;
        }
        let jan1 = days_from_civil(year, 1, 1);
        let leap = days_from_civil(year, 3, 1) - days_from_civil(year, 2, 1) == 29;
        let day = if self.eat(b'M') {
            let m = self.number()?;
            self.eat(b'.').then_some(())?;
            let w = self.number()?;
            self.eat(b'.').then_some(())?;
            let d = self.number()?;
            let first = days_from_civil(year, m, 1);
            let length = days_from_civil(year + m / 12, m % 12 + 1, 1) - first;
            // 1970-01-01 was a Thursday (4).
            let mut day = first + (d - (first + 4).rem_euclid(7)).rem_euclid(7) + 7 * (w - 1);
            while day >= first + length {
                day -= 7;
            }
            day
        } else if self.eat(b'J') {
            let n = self.number()?;
            jan1 + n - 1 + if leap && n >= 60 { 1 } else { 0 }
        } else {
            jan1 + self.number()?
        };
        let time = if self.eat(b'/') { self.time()? } else { 2 * 3600 };
        Some(day * 86400 + time)
    }
}

/// The offset `rule` gives at `utc` (see `Rule`); `None` if it cannot be read.
#[cfg_attr(windows, allow(dead_code))] // Windows asks the system for its local time
fn offset_by_rule(rule: &[u8], utc: i64) -> Option<i64> {
    let mut r = Rule(rule);
    r.name()?;
    let standard = -r.time()?;
    if r.peek().is_none() {
        return Some(standard);
    }
    r.name()?;
    let summer = if matches!(r.peek(), Some(b'+' | b'-' | b'0'..=b'9')) { -r.time()? } else { standard + 3600 };
    // Without dates: the United States' (second Sunday of March, first of November).
    let dates = if r.peek().is_none() { ",M3.2.0,M11.1.0".as_bytes() } else { r.0 };
    let year = year_of((utc + standard).div_euclid(86400));
    let mut d = Rule(dates);
    // The start is written in standard time, the end in summer time.
    let start = d.change(year)? - standard;
    let end = d.change(year)? - summer;
    let inside = if start < end { start <= utc && utc < end } else { !(end <= utc && utc < start) };
    Some(if inside { summer } else { standard })
}

/// `s.wrapped(width)` (PLAN Part 4 "The library after Python, step 2"): each line of `s` cut
/// between words so that it holds at most `width` characters, words joined by one space. The
/// line ends already there stay; a word longer than `width` stays whole on its own line.
pub fn wrapped(s: &str, width: i64) -> String {
    let mut out = String::new();
    for (k, line) in s.split('\n').enumerate() {
        if k > 0 {
            out.push('\n');
        }
        let mut length = 0;
        for word in line.split_ascii_whitespace() {
            let n = word.chars().count() as i64;
            if length > 0 && length + 1 + n > width {
                out.push('\n');
                length = 0;
            } else if length > 0 {
                out.push(' ');
                length += 1;
            }
            out.push_str(word);
            length += n;
        }
    }
    out
}

/// `"x".red`, `"x".bold`… (PLAN Part 4 "The library after Python, step 5"): each style's ANSI code.
pub const PAINTS: &[(&str, i64)] =
    &[("red", 31), ("green", 32), ("yellow", 33), ("blue", 34), ("magenta", 35), ("cyan", 36), ("gray", 90), ("bold", 1), ("underline", 4)];

/// `s` in the style `code`, when `on`. Each reset inside `s` takes the style back, so that
/// `"a {b.green} c".red` is red again after `b`.
pub fn painted(s: &str, code: i64, on: bool) -> String {
    if !on {
        return s.into();
    }
    let style = format!("\x1b[{code}m");
    format!("{style}{}\x1b[0m", s.replace("\x1b[0m", &format!("\x1b[0m{style}")))
}

/// Whether texts are painted: only for a terminal (not a file or a pipe), unless `NO_COLOR` is set
/// (no-color.org) or `TERM=dumb`; `FORCE_COLOR` (not `0`) paints anyway.
pub fn colors(terminal: bool, var: impl Fn(&str) -> Option<String>) -> bool {
    if var("FORCE_COLOR").is_some_and(|v| v != "0") {
        return true;
    }
    terminal && var("NO_COLOR").is_none_or(|v| v.is_empty()) && var("TERM").as_deref() != Some("dumb")
}

/// The cases of `log.Level`, numbered from 0, as `KOVA_LOG` names them.
pub const LEVELS: [&str; 4] = ["debug", "info", "warning", "error"];

/// The level `KOVA_LOG` asks for: `Ok(None)` when it is not set, `Err` when it names no level.
pub fn level_named(v: Option<&str>) -> Result<Option<i64>, ()> {
    match v.map(|v| v.trim().to_ascii_lowercase()) {
        None => Ok(None),
        Some(v) if v.is_empty() => Ok(None),
        Some(v) => LEVELS.iter().position(|l| *l == v).map(|l| Some(l as i64)).ok_or(()),
    }
}

/// The line `log.info(text)` writes on stderr, like the server's lines: local time (seconds since
/// 1970, wall clock), level, text.
pub fn log_line(now: i64, level: i64, text: &str) -> String {
    let t = now.rem_euclid(86400);
    format!("{:02}:{:02}:{:02}  {:<7}  {text}\n", t / 3600, t / 60 % 60, t % 60, LEVELS[level as usize])
}

/// The files `extern sqlite from "sqlite3"` tries, in order, on `system` (`linux`, `macos`,
/// `windows`; PLAN Part 4 "`extern`, step 1"). On Linux the plain `.so` comes only with a -dev
/// package; on macOS the system's libraries are in the dyld cache, not on the disk.
#[allow(dead_code)] // the runtime's only: `kova run` runs such a program as native code
pub fn library_files(name: &str, system: &str) -> Vec<String> {
    let written = name.contains(['/', '\\']) || [".so", ".dll", ".dylib"].iter().any(|e| name.ends_with(e) || name.contains(".so."));
    if written {
        return alloc::vec![name.into()];
    }
    match (system, name) {
        ("linux", "c" | "m") => alloc::vec![format!("lib{name}.so.6")],
        ("macos", "c" | "m") => alloc::vec!["/usr/lib/libSystem.B.dylib".into()],
        ("windows", "c" | "m") => alloc::vec!["ucrtbase.dll".into()],
        ("linux", _) => core::iter::once(format!("lib{name}.so")).chain((0..10).map(|v| format!("lib{name}.so.{v}"))).collect(),
        ("macos", _) => alloc::vec![
            format!("lib{name}.dylib"),
            format!("/usr/lib/lib{name}.dylib"),
            format!("/opt/homebrew/lib/lib{name}.dylib"),
            format!("/usr/local/lib/lib{name}.dylib"),
            format!("/System/Library/Frameworks/{name}.framework/{name}"),
        ],
        _ => alloc::vec![format!("{name}.dll"), format!("lib{name}.dll")],
    }
}

/// A view of `import ui` (src/ui.rs), read back from its text: `T5:hello` a text, `B2:Go` a
/// button, `I3:Ada` a text field holding `Ada`, `CL2:` a column placing its parts on the left, then its 2 parts, `RT…` a row (`Align`'s first letter).
/// Buttons are numbered in the order they come, fields too, apart. The lengths count
/// characters, as Kova's `length` does.
#[allow(dead_code)] // a button's number: the runtime's
pub enum UiNode {
    Text(String),
    Button(String, usize),
    Input(String, usize),
    Column(Vec<UiNode>, UiAlign),
    Row(Vec<UiNode>, UiAlign),
    /// An image file and its width (0: the file's own).
    Image(String, i32),
    /// A text, button or field with a style of its own (a button keeps the system's text color).
    Styled(UiStyle, alloc::boxed::Box<UiNode>),
    /// Empty pixels around a view.
    Spaced(i32, alloc::boxed::Box<UiNode>),
    /// A color behind a view and its room, with rounded corners (iPhone only for now; a color past 0xFFFFFF is the system's panel).
    #[cfg(mobile)]
    Boxed(u32, i32, alloc::boxed::Box<UiNode>),
    /// The title of the page this view is (`.title("Stats")`): the navigation bar shows it (iPhone only for now).
    #[cfg(mobile)]
    Titled(String, alloc::boxed::Box<UiNode>),
    /// A page shown over a view, as a new screen with a back button, and the number of the event the back button sends.
    #[cfg(mobile)]
    Pushed(alloc::boxed::Box<UiNode>, alloc::boxed::Box<UiNode>, usize),
    /// Buttons in the navigation bar of the page this view is (their label and event number), last one first.
    #[cfg(mobile)]
    Barred(alloc::boxed::Box<UiNode>, Vec<(String, usize)>),
    /// A search field in the navigation bar: the page, what the field holds, its number.
    #[cfg(mobile)]
    Searched(alloc::boxed::Box<UiNode>, String, usize),
    /// A drawing area.
    Canvas(UiCanvas),
    /// A view and a clock: every so many milliseconds, the button number's event.
    Every(i32, usize, alloc::boxed::Box<UiNode>),
    /// A check box: its label, whether it is ticked, its number among the fields.
    Check(String, bool, usize),
    /// A slider: its value, its limits, its number among the fields.
    Slider(i32, i32, i32, usize),
    /// A drop-down list: its items, the one selected, its number among the fields.
    Choice(Vec<String>, i32, usize),
    /// A list of lines to pick from.
    Table(UiTable),
    /// `ui.tabs` on iOS: a native tab bar. The tab in use is a text, each other a button.
    #[cfg(mobile)]
    /// The tabs and the SF Symbol name of each (empty for none).
    Tabs(Vec<UiNode>, Vec<String>),
    /// `ui.date` on iOS: a date picker (`2026-11-08`) and its number among the fields.
    #[cfg(mobile)]
    Date(String, usize),
    /// `ui.progress` on iOS: a bar, the value and the total.
    #[cfg(mobile)]
    Progress(i32, i32),
    /// `ui.stepper` on iOS: the value, its limits, its number among the fields.
    #[cfg(mobile)]
    Stepper(i32, i32, i32, usize),
    /// `ui.spinner` on iOS: an activity indicator.
    #[cfg(mobile)]
    Spinner,
    /// `ui.search` on iOS: a search field, its text and its number among the fields.
    #[cfg(mobile)]
    Search(String, usize),
    /// `ui.native` on iOS: the address of a view the program made, its width and its height.
    #[cfg(ios)]
    Native(i64, i32, i32),
    /// `view.context(items)` on iOS: a view and the menu that opens when it is pressed and held (label, button number).
    Context(alloc::boxed::Box<UiNode>, Vec<(String, usize)>),
}

/// `ui.list` (no headers, one column) and `ui.table`.
#[derive(Clone, Default)]
pub struct UiTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// -1: none.
    pub selected: i32,
    /// Its number among the fields.
    #[allow(dead_code)]
    pub number: usize,
    /// A swipe on a row asks to delete it (iOS only).
    #[allow(dead_code)]
    pub deletable: bool,
}

/// A menu of the window: its title, and its items with the number of their event (`None` a line
/// between two groups) and their shortcut (`""`, `"o"`, `"shift+s"`).
#[derive(Clone, PartialEq, Debug)]
pub struct UiMenu {
    pub title: String,
    /// The SF Symbol shown instead of the title (iPhone), or empty.
    pub icon: String,
    pub items: Vec<(String, Option<usize>, String)>,
}

/// A view's text gives its menus first: `Y12:File\n\t3/o Open\n`, then the rest of the view.
pub fn ui_menus(text: &str) -> (Vec<UiMenu>, &str) {
    let Some(after) = text.strip_prefix('Y') else { return (Vec::new(), text) };
    let Some((size, rest)) = after.split_once(':') else { return (Vec::new(), text) };
    let end = rest.char_indices().nth(size.parse().unwrap_or(0)).map_or(rest.len(), |(at, _)| at);
    let (body, view) = rest.split_at(end);
    let mut menus: Vec<UiMenu> = Vec::new();
    for line in body.lines() {
        match (line.strip_prefix('\t'), menus.last_mut()) {
            (None, _) => {
                let (title, icon) = line.split_once('\t').unwrap_or((line, ""));
                menus.push(UiMenu { title: title.into(), icon: icon.into(), items: Vec::new() })
            }
            (Some("-"), Some(m)) => m.items.push((String::new(), None, String::new())),
            (Some(item), Some(m)) => {
                let (number, label) = item.split_once(' ').unwrap_or((item, ""));
                let (number, key) = number.split_once('/').unwrap_or((number, ""));
                m.items.push((label.into(), number.parse().ok(), key.into()));
            }
            _ => {}
        }
    }
    (menus, view)
}

/// `ui.canvas`: its size, its drawing, and the numbers (counted with the fields) of what hears the
/// mouse and the keyboard.
#[derive(Clone, Default)]
pub struct UiCanvas {
    /// 0: all the room there is (`ui.fill`).
    pub width: i32,
    pub height: i32,
    /// Its place among the view's canvases: `ui.room` asks by it.
    #[allow(dead_code)]
    pub number: usize,
    pub ops: Vec<UiOp>,
    pub mouse: Option<usize>,
    pub key: Option<usize>,
}

impl UiCanvas {
    /// `ui.gpu`: painted through OpenGL, not by the system's 2D drawing.
    pub fn gpu(&self) -> bool {
        self.ops.first() == Some(&UiOp::Gpu)
    }
}

/// One thing drawn. An outline of 0 fills the shape. Colors are `0xRRGGBB`.
#[derive(Clone, PartialEq, Debug)]
pub enum UiOp {
    Clear(u32),
    Rect { x: i32, y: i32, w: i32, h: i32, color: u32, outline: i32 },
    Circle { x: i32, y: i32, r: i32, color: u32, outline: i32 },
    Line { x: i32, y: i32, x2: i32, y2: i32, color: u32, thickness: i32 },
    Text { x: i32, y: i32, size: i32, color: u32, text: String },
    /// An image file; a size of 0: the file's own.
    Image { x: i32, y: i32, w: i32, h: i32, path: String },
    /// `ui.gpu`: always first.
    Gpu,
    GlClear(u32),
    GlShader(String, String),
    GlUniform(String, Vec<f32>),
    /// The numbers of each attribute, then all the vertices.
    GlTriangles(Vec<i32>, Vec<f32>),
    GlTexture(i32, i32, Vec<u8>),
}

/// What `ui.draw` gathered, one line per thing drawn (src/ui.rs).
fn ui_ops(text: &str) -> Vec<UiOp> {
    let mut chars = text.chars();
    let mut ops = Vec::new();
    let signed = |chars: &mut core::str::Chars| {
        let mut n = 0i32;
        let mut minus = false;
        for c in chars.by_ref() {
            match c {
                '-' => minus = true,
                '0'..='9' => n = n.saturating_mul(10).saturating_add(c as i32 - '0' as i32),
                _ => break, // the space, or the `:` of a text's length
            }
        }
        if minus { -n } else { n }
    };
    while let Some(kind) = chars.next() {
        chars.next();
        // ponytail: vertices travel as text at each frame, a shared buffer if big meshes need it.
        fn line(chars: &mut core::str::Chars) -> String {
            chars.by_ref().take_while(|c| *c != '\n').collect()
        }
        fn floats(text: &str) -> Vec<f32> {
            text.split_ascii_whitespace().map(|v| v.parse().unwrap_or(0.0)).collect()
        }
        let mut n = |count: usize| {
            let mut out = [0; 5];
            out[..count].iter_mut().for_each(|o| *o = signed(&mut chars));
            out
        };
        ops.push(match kind {
            'C' => UiOp::Clear(n(1)[0] as u32),
            'g' => UiOp::Gpu,
            'c' => UiOp::GlClear(n(1)[0] as u32),
            's' => {
                let [vertex, fragment] = [n(1)[0], n(1)[0]];
                let vertex = chars.by_ref().take(vertex as usize).collect();
                let fragment = chars.by_ref().take(fragment as usize).collect();
                chars.next();
                UiOp::GlShader(vertex, fragment)
            }
            'u' => {
                let length = n(1)[0];
                let name = chars.by_ref().take(length as usize).collect();
                UiOp::GlUniform(name, floats(&line(&mut chars)))
            }
            'v' => {
                let count = n(1)[0];
                let sizes = (0..count).map(|_| n(1)[0]).collect();
                UiOp::GlTriangles(sizes, floats(&line(&mut chars)))
            }
            'x' => {
                let [width, height] = [n(1)[0], n(1)[0]];
                let hex = line(&mut chars);
                let digit = |b: u8| (b as char).to_digit(16).unwrap_or(0) as u8;
                UiOp::GlTexture(width, height, hex.as_bytes().chunks_exact(2).map(|p| digit(p[0]) * 16 + digit(p[1])).collect())
            }
            'R' => {
                let [x, y, w, h, color] = n(5);
                UiOp::Rect { x, y, w, h, color: color as u32, outline: n(1)[0] }
            }
            'O' => {
                let [x, y, r, color, outline] = n(5);
                UiOp::Circle { x, y, r, color: color as u32, outline }
            }
            'L' => {
                let [x, y, x2, y2, color] = n(5);
                UiOp::Line { x, y, x2, y2, color: color as u32, thickness: n(1)[0] }
            }
            'I' => {
                let [x, y, w, h, length] = n(5);
                let path = chars.by_ref().take(length as usize).collect();
                chars.next();
                UiOp::Image { x, y, w, h, path }
            }
            _ => {
                let [x, y, size, color, length] = n(5);
                let text = chars.by_ref().take(length as usize).collect();
                chars.next();
                UiOp::Text { x, y, size, color: color as u32, text }
            }
        });
    }
    ops
}

/// What `ui.typed` gives after a gesture on a canvas (src/ui.rs `gesture`). `kind` is `press`,
/// `release` or `move`; `button` 1 left, 2 right, 0 none.
#[allow(dead_code)]
pub fn ui_mouse(kind: &str, x: i32, y: i32, button: i32) -> String {
    format!("{kind} {x} {y} {button}")
}

/// The same, for a key.
#[allow(dead_code)]
pub fn ui_key(name: &str) -> String {
    format!("key {name}")
}

/// What canvases and clocks heard, until the program asks: (`ui.show`'s answer, `ui.typed`'s text).
/// A program slower than the mouse or a clock keeps only the last move and one tick; a press is
/// never lost.
#[allow(dead_code)]
pub struct UiQueue(Vec<(i64, String)>);

#[allow(dead_code)]
impl UiQueue {
    pub const fn new() -> UiQueue {
        UiQueue(Vec::new())
    }
    pub fn hear(&mut self, answer: i64, text: String) {
        if text.is_empty() && self.0.iter().any(|w| w.0 == answer) {
            return;
        }
        match self.0.last_mut() {
            Some(last) if last.0 == answer && last.1.starts_with("move ") && text.starts_with("move ") => last.1 = text,
            _ => self.0.push((answer, text)),
        }
    }
    pub fn next(&mut self) -> Option<(i64, String)> {
        (!self.0.is_empty()).then(|| self.0.remove(0))
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What `ui.act(n)` asks of the window, in words: a test sees it in the output. `0`: no system
/// frame, said before the window opens.
#[allow(dead_code)]
pub fn ui_dialog_name(kind: i64) -> &'static str {
    match kind {
        0 => "open file",
        1 => "save file",
        2 => "open folder",
        3 => "message",
        _ => "confirm",
    }
}

/// An uncompressed WAV: what `sound.play` plays.
#[allow(dead_code)]
pub struct Wav<'a> {
    pub channels: u32,
    pub rate: u32,
    pub bits: u32,
    /// 32-bit floats, not whole numbers.
    pub float: bool,
    pub samples: &'a [u8],
}

#[allow(dead_code)]
pub fn wav(data: &[u8]) -> Option<Wav<'_>> {
    if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"WAVE" {
        return None;
    }
    let (mut at, mut format) = (12, None);
    while at + 8 <= data.len() {
        let size = u32::from_le_bytes(data[at + 4..at + 8].try_into().ok()?) as usize;
        let body = &data[at + 8..data.len().min((at + 8).saturating_add(size))];
        match &data[at..at + 4] {
            b"fmt " if body.len() >= 16 => {
                let small = |k: usize| u16::from_le_bytes([body[k], body[k + 1]]) as u32;
                // WAVE_FORMAT_EXTENSIBLE, which most 24-bit files use, has the real kind further on.
                let kind = if small(0) == 0xFFFE && body.len() >= 26 { small(24) } else { small(0) };
                format = Some((kind, small(2), u32::from_le_bytes(body[4..8].try_into().ok()?), small(14)));
            }
            b"data" => {
                let (kind, channels, rate, bits) = format?;
                let known = (kind == 1 && matches!(bits, 8 | 16 | 24 | 32)) || (kind == 3 && bits == 32);
                return (known && channels > 0).then_some(Wav { channels, rate, bits, float: kind == 3, samples: body });
            }
            _ => {}
        }
        at = (at + 8).saturating_add(size + (size & 1));
    }
    None
}

/// A 16-bit WAV file of `samples` (interleaved), what the decoders hand to the system.
#[allow(dead_code)]
fn wav_file(samples: &[i16], channels: u16, rate: u32) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    // Past two channels, WAVE_FORMAT_EXTENSIBLE says which speaker each one is (FFmpeg's order:
    // FL FR FC LFE BL BR SL SR is the same as Windows' own).
    let mask = speakers(channels as usize).unwrap_or(0);
    let mut out = Vec::with_capacity(68 + size as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(if mask == 0 { 36 } else { 60 } + size).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&(if mask == 0 { 16u32 } else { 40 }).to_le_bytes());
    out.extend_from_slice(&(if mask == 0 { 1u16 } else { 0xFFFE }).to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    // A damaged file may say any rate: the system then refuses the sound.
    out.extend_from_slice(&rate.wrapping_mul(channels as u32 * 2).to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    if mask != 0 {
        // Extension size 22, valid bits 16, the speakers, then the PCM sub-format's GUID.
        out.extend_from_slice(&22u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(&mask.to_le_bytes());
        out.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xAA, 0, 0x38, 0x9B, 0x71]);
    }
    out.extend_from_slice(b"data");
    out.extend_from_slice(&size.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// The speakers of a layout with this many channels, as WAVE_FORMAT_EXTENSIBLE's mask (channel `i` is the
/// `i`th bit set): 3.0, 4.0, 5.0, 5.1, 6.1, 7.1 and 7.1.4. `None` for mono, stereo and what is not standard.
#[allow(dead_code)]
pub fn speakers(channels: usize) -> Option<u32> {
    match channels {
        3 => Some(0x7),
        4 => Some(0x107),
        5 => Some(0x37),
        6 => Some(0x3F),
        7 => Some(0x70F),
        8 => Some(0x63F),
        12 => Some(0x2D63F),
        _ => None,
    }
}

/// A 16-bit WAV with a surround layout as a stereo WAV, for a system that refuses more: every speaker that
/// is not front left or right at 0.707 on its side (the centres on both), the LFE dropped, all scaled not
/// to clip. `None` for anything else.
#[allow(dead_code)]
pub fn stereo_wav(wav: &Wav) -> Option<Vec<u8>> {
    let n = wav.channels as usize;
    let mask = speakers(n)?;
    if wav.bits != 16 || wav.float {
        return None;
    }
    // Per channel: its weight in (left, right). Bits: FL 0, FR 1, LFE 3, BL 4, BR 5, FLC 6, FRC 7, SL 9, SR 10,
    // TFL 12, TFR 14, TBL 15, TBR 17 are on a side; the others are in the middle.
    let weights: Vec<(f32, f32)> = (0..32).filter(|b| mask >> b & 1 == 1).map(|bit| match bit {
        0 => (1.0, 0.0),
        1 => (0.0, 1.0),
        3 => (0.0, 0.0),
        4 | 6 | 9 | 12 | 15 => (0.707, 0.0),
        5 | 7 | 10 | 14 | 17 => (0.0, 0.707),
        _ => (0.707, 0.707),
    }).collect();
    let scale = 1.0 / weights.iter().map(|w| w.0).sum::<f32>().max(weights.iter().map(|w| w.1).sum());
    let mut out: Vec<i16> = Vec::new();
    for frame in wav.samples.chunks_exact(2 * n) {
        let (mut left, mut right) = (0.0, 0.0);
        for (i, (l, r)) in weights.iter().enumerate() {
            let sample = i16::from_le_bytes([frame[2 * i], frame[2 * i + 1]]) as f32;
            left += sample * l;
            right += sample * r;
        }
        out.push((left * scale) as i16);
        out.push((right * scale) as i16);
    }
    Some(wav_file(&out, 2, wav.rate))
}

/// Any sound Kova decodes itself, as a WAV file. `None` for anything else.
#[allow(dead_code)]
pub fn sound_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    flac_as_wav(data).or_else(|| ogg_as_wav(data)).or_else(|| vorbis_as_wav(data)).or_else(|| aac_as_wav(data)).or_else(|| mp3_as_wav(data))
}

/// The boxes of an MP4 file side by side: (kind, content). Stops at a size that does not fit.
#[allow(dead_code)]
fn mp4_boxes(data: &[u8]) -> Vec<(&[u8], &[u8])> {
    let (mut at, mut found) = (0usize, Vec::new());
    while at + 8 <= data.len() {
        let size = u32::from_be_bytes(data[at..at + 4].try_into().unwrap()) as usize;
        let (head, size) = match size {
            0 => (8, data.len() - at),
            1 if at + 16 <= data.len() => (16, u64::from_be_bytes(data[at + 8..at + 16].try_into().unwrap()) as usize),
            _ => (8, size),
        };
        if size < head || size > data.len() - at {
            break;
        }
        found.push((&data[at + 4..at + 8], &data[at + head..at + size]));
        at += size;
    }
    found
}

/// The first box of this kind, inside the content of its parent.
#[allow(dead_code)]
fn mp4_child<'a>(parent: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    mp4_boxes(parent).into_iter().find(|(k, _)| *k == kind).map(|(_, content)| content)
}

/// A descriptor's length: 7 bits per byte, the high bit says another byte follows.
#[allow(dead_code)]
fn mp4_length(data: &[u8], at: &mut usize) -> Option<usize> {
    let mut length = 0usize;
    for _ in 0..4 {
        let byte = *data.get(*at)?;
        *at += 1;
        length = length << 7 | (byte & 127) as usize;
        if byte & 128 == 0 {
            return Some(length);
        }
    }
    None
}

/// The decoder setup bytes (tag 5) hidden in an `esds` box's descriptors.
#[allow(dead_code)]
fn mp4_setup(data: &[u8]) -> Option<&[u8]> {
    let (mut at, mut found) = (0usize, None);
    while at < data.len() && found.is_none() {
        let tag = data[at];
        at += 1;
        let length = mp4_length(data, &mut at)?;
        let inside = data.get(at..(at + length).min(data.len()))?;
        match tag {
            5 => found = Some(inside),
            // ES_Descriptor: id (2), flags (1) and what they announce; then its children.
            3 => {
                let flags = *inside.get(2)?;
                let skip = 3 + if flags & 128 != 0 { 2 } else { 0 } + if flags & 64 != 0 { 1 + *inside.get(3)? as usize } else { 0 } + if flags & 32 != 0 { 2 } else { 0 };
                found = mp4_setup(inside.get(skip..)?);
            }
            // DecoderConfigDescriptor: 13 bytes, then its children.
            4 => found = mp4_setup(inside.get(13..)?),
            _ => {}
        }
        at += length;
    }
    found
}

/// The AAC of an M4A file: its setup bytes and each packet's place in the file. `None` if there is
/// no AAC track.
#[allow(dead_code)]
fn m4a_packets(data: &[u8]) -> Option<(&[u8], Vec<(usize, usize)>)> {
    let moov = mp4_child(data, b"moov")?;
    for (kind, trak) in mp4_boxes(moov) {
        if kind != b"trak" {
            continue;
        }
        let Some(stbl) = mp4_child(trak, b"mdia").and_then(|m| mp4_child(m, b"minf")).and_then(|m| mp4_child(m, b"stbl")) else { continue };
        // stsd: version + flags (4), a count (4), then the sample entries. mp4a: 28 bytes, then boxes.
        let Some(entry) = mp4_child(stbl, b"stsd").and_then(|s| s.get(8..)).map(mp4_boxes).and_then(|e| e.into_iter().find(|(k, _)| *k == b"mp4a")) else { continue };
        let Some(setup) = entry.1.get(28..).and_then(|b| mp4_child(b, b"esds")).and_then(|e| e.get(4..)).and_then(mp4_setup) else { continue };
        let number = |bytes: &[u8], at: usize| bytes.get(at..at + 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()) as usize);
        let sizes = mp4_child(stbl, b"stsz")?;
        let count = number(sizes, 8)?;
        let sample_size = number(sizes, 4)?;
        let size_of = |i: usize| if sample_size != 0 { Some(sample_size) } else { number(sizes, 12 + 4 * i) };
        // Where each chunk starts: stco (32 bits) or co64.
        let mut chunks: Vec<usize> = Vec::new();
        if let Some(c) = mp4_child(stbl, b"stco") {
            for i in 0..number(c, 4)? {
                chunks.push(number(c, 8 + 4 * i)?);
            }
        } else {
            let c = mp4_child(stbl, b"co64")?;
            for i in 0..number(c, 4)? {
                chunks.push(u64::from_be_bytes(c.get(8 + 8 * i..16 + 8 * i)?.try_into().unwrap()) as usize);
            }
        }
        // stsc: from chunk `first` on, `per` samples in each chunk.
        let table = mp4_child(stbl, b"stsc")?;
        let rows: Vec<(usize, usize)> = (0..number(table, 4)?).map(|i| Some((number(table, 8 + 12 * i)?, number(table, 12 + 12 * i)?))).collect::<Option<_>>()?;
        let (mut packets, mut sample) = (Vec::new(), 0);
        for (index, start) in chunks.iter().enumerate() {
            let per = rows.iter().take_while(|(first, _)| *first <= index + 1).last()?.1;
            let mut at = *start;
            for _ in 0..per {
                if sample == count {
                    break;
                }
                let size = size_of(sample)?;
                packets.push((at, size));
                at += size;
                sample += 1;
            }
        }
        return Some((setup, packets));
    }
    None
}

/// An AAC sound (an M4A file, or bare ADTS frames as in `.aac`) as a 16-bit WAV. HE-AAC and 5.1 included.
#[allow(dead_code)]
pub fn aac_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    // An ID3 tag may come first: 10 bytes + a size written 7 bits per byte.
    let data = match data.strip_prefix(b"ID3") {
        Some(rest) if rest.len() >= 7 => data.get(10 + rest[3..7].iter().fold(0usize, |n, b| n << 7 | (*b & 127) as usize)..)?,
        _ => data,
    };
    let (mut samples, mut shape): (Vec<i16>, Option<(u16, u32)>) = (Vec::new(), None);
    let mut take = |sound: rusty_aac::DecodedAudio| {
        // Mono, stereo and the standard layouts keep their speakers; other counts are not told apart.
        if sound.channels > 2 && speakers(sound.channels as usize).is_none() {
            return;
        }
        let mixed = sound.samples;
        shape.get_or_insert((sound.channels, sound.sample_rate));
        samples.extend(mixed.iter().map(|s| (s * 32767.0 + if *s < 0.0 { -0.5 } else { 0.5 }) as i16));
    };
    if data.get(4..8) == Some(b"ftyp") {
        let (setup, packets) = m4a_packets(data)?;
        let mut decoder = rusty_aac::AacDecoder::with_config_bytes(setup).ok()?;
        for (at, size) in packets {
            // ponytail: the start-of-file priming (1024 samples, the edit list) is kept as a blip of silence.
            if let Ok(sound) = decoder.decode(data.get(at..at + size)?, None) {
                take(sound);
            }
        }
    } else {
        if !rusty_aac::is_adts(data) {
            return None;
        }
        let (mut decoder, mut at) = (rusty_aac::AacDecoder::new(), 0);
        while at + 7 <= data.len() {
            let Ok(header) = rusty_aac::parse_adts(&data[at..]) else { at += 1; continue };
            let end = (at + header.frame_length).min(data.len());
            if let Ok(sound) = decoder.decode(&data[at..end], None) {
                take(sound);
            }
            at = end.max(at + 1);
        }
    }
    let (channels, rate) = shape?;
    (!samples.is_empty()).then(|| wav_file(&samples, channels, rate))
}

/// The packets of the first stream of an Ogg file, in order: pages of segments, a packet ends with a
/// segment shorter than 255 bytes. `None` if it is not Ogg.
#[allow(dead_code)]
pub fn ogg_packets(data: &[u8]) -> Option<Vec<Vec<u8>>> {
    let (mut at, mut serial, mut packets, mut open): (usize, Option<[u8; 4]>, Vec<Vec<u8>>, Vec<u8>) = (0, None, Vec::new(), Vec::new());
    while at + 27 <= data.len() {
        if &data[at..at + 4] != b"OggS" {
            return if packets.is_empty() { None } else { Some(packets) };
        }
        let this: [u8; 4] = data[at + 14..at + 18].try_into().ok()?;
        let count = data[at + 26] as usize;
        let table = data.get(at + 27..at + 27 + count)?;
        let mut body = at + 27 + count;
        for &length in table {
            let part = data.get(body..body + length as usize)?;
            body += length as usize;
            if *serial.get_or_insert(this) == this {
                open.extend_from_slice(part);
                if length < 255 {
                    packets.push(core::mem::take(&mut open));
                }
            }
        }
        at = body;
    }
    (!packets.is_empty()).then_some(packets)
}

/// An Ogg Opus file as a 16-bit WAV at 48 kHz (one or two channels).
#[allow(dead_code)]
pub fn ogg_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    let packets = ogg_packets(data)?;
    let head = packets.first()?.strip_prefix(b"OpusHead")?;
    let (channels, skip) = (*head.get(1)? as usize, u16::from_le_bytes([*head.get(2)?, *head.get(3)?]) as usize);
    // Byte 10: the channel mapping, 0 = plain mono or stereo.
    if !(1..=2).contains(&channels) || head.get(10) != Some(&0) {
        return None;
    }
    let layout = if channels == 1 { opuscule::Channels::Mono } else { opuscule::Channels::Stereo };
    let mut decoder = opuscule::Decoder::new(opuscule::SampleRate::Hz48000, layout);
    // 120 ms at most per packet and channel.
    let mut block = alloc::vec![0i16; 5760 * channels];
    let mut samples: Vec<i16> = Vec::new();
    for packet in packets.iter().skip(2) {
        let Ok(count) = decoder.decode(Some(packet), &mut block, false) else { continue };
        samples.extend_from_slice(&block[..count * channels]);
    }
    let samples = samples.get(skip * channels..)?;
    (!samples.is_empty()).then(|| wav_file(samples, channels as u16, 48000))
}

/// An Ogg Vorbis file as a 16-bit WAV. Vorbis numbers its speakers its own way (FL FC FR ...): they are
/// put back in the WAV order, for the layouts `speakers` knows (3.0, 5.0, 5.1, 7.1).
#[allow(dead_code)]
pub fn vorbis_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    let packets = ogg_packets(data)?;
    if packets.len() < 4 || !packets[0].starts_with(b"\x01vorbis") {
        return None;
    }
    let ident = lewton::header::read_header_ident(&packets[0]).ok()?;
    let setup = lewton::header::read_header_setup(&packets[2], ident.audio_channels, (ident.blocksize_0, ident.blocksize_1)).ok()?;
    let n = ident.audio_channels as usize;
    // Where each WAV channel is in Vorbis' order.
    let order: &[usize] = match n {
        1 => &[0],
        2 => &[0, 1],
        3 => &[0, 2, 1],
        5 => &[0, 2, 1, 3, 4],
        6 => &[0, 2, 1, 5, 3, 4],
        8 => &[0, 2, 1, 7, 5, 6, 3, 4],
        _ => return None,
    };
    let (mut state, mut samples) = (lewton::audio::PreviousWindowRight::new(), Vec::new());
    for packet in &packets[3..] {
        let Ok(planes) = lewton::audio::read_audio_packet(&ident, &setup, packet, &mut state) else { continue };
        for i in 0..planes.first().map_or(0, |p| p.len()) {
            samples.extend(order.iter().map(|&c| planes[c][i]));
        }
    }
    (!samples.is_empty()).then(|| wav_file(&samples, n as u16, ident.audio_sample_rate))
}

/// A FLAC (8 to 32 bits, one or two channels) as a 16-bit WAV.
#[allow(dead_code)]
pub fn flac_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    use nanoaudio_core::codec::Decoder;
    if !data.starts_with(b"fLaC") {
        return None;
    }
    let mut decoder = alloc::boxed::Box::new(nanoaudio_flac::FlacDecoder::<i16, 8192, 2>::new());
    let mut block = alloc::vec![0i16; decoder.minimum_output().max(8192 * 2)];
    let (mut samples, mut at, mut finished) = (Vec::new(), 0, false);
    loop {
        let Ok(progress) = decoder.decode(&data[at..], &mut block) else { break };
        if progress.consumed == 0 && progress.produced == 0 {
            if finished {
                break;
            }
            finished = true;
            decoder.finish();
            continue;
        }
        at += progress.consumed;
        samples.extend_from_slice(&block[..progress.produced]);
    }
    let config = decoder.configuration()?;
    (!samples.is_empty()).then(|| wav_file(&samples, config.channels as u16, config.sample_rate))
}

/// An MP3 as the WAV file it decodes to (16 bits), what `sound.play` hands to the system. `None` if
/// it is not an MP3, or holds no sound.
#[allow(dead_code)]
pub fn mp3_as_wav(data: &[u8]) -> Option<Vec<u8>> {
    let sound = nanomp3::decode_all::<i16>(data);
    let channels: u16 = match sound.channels? {
        nanomp3::Channels::Mono => 1,
        _ => 2,
    };
    if sound.samples.is_empty() || sound.sample_rate == 0 {
        return None;
    }
    let out = wav_file(&sound.samples, channels, sound.sample_rate);
    Some(out)
}

pub fn ui_act_name(act: i64) -> &'static str {
    match act {
        0 => "no frame",
        1 => "close",
        2 => "minimize",
        3 => "drag",
        4 => "maximize",
        5 => "full screen",
        _ => "place",
    }
}

/// `ui.window` then `ui.screen` (x, y, width, height) before a window has said, and in test mode.
#[allow(dead_code)]
pub const UI_AREAS_GUESS: [i32; 8] = [0, 0, 320, 200, 0, 0, 1920, 1080];

/// What `ui.show` gives back when a canvas took another size (src/ui.rs `run`): no button has it.
#[allow(dead_code)]
pub const UI_RESIZED: i64 = 1 << 40;

/// Everything that ticks in a view: (milliseconds, button number).
#[allow(dead_code)]
pub fn ui_clocks(node: &UiNode) -> Vec<(i32, usize)> {
    match node {
        UiNode::Column(parts, _) | UiNode::Row(parts, _) => parts.iter().flat_map(ui_clocks).collect(),
        #[cfg(mobile)]
        UiNode::Tabs(..) => Vec::new(),
        UiNode::Context(inner, _) => ui_clocks(inner),
        UiNode::Spaced(_, inner) | UiNode::Styled(_, inner) => ui_clocks(inner),
        #[cfg(mobile)]
        UiNode::Boxed(_, _, inner) | UiNode::Titled(_, inner) | UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_clocks(inner),
        #[cfg(mobile)]
        UiNode::Pushed(main, page, _) => ui_clocks(main).into_iter().chain(ui_clocks(page)).collect(),
        UiNode::Every(ms, n, inner) => [alloc::vec![(*ms, *n)], ui_clocks(inner)].concat(),
        _ => Vec::new(),
    }
}

/// How a text, button or field looks. `size` 0: the system's.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct UiStyle {
    pub color: Option<u32>,
    pub size: i32,
    pub bold: bool,
    /// `.no_wrap`: the text stays on one line, even wider than the window (only iOS cuts texts at the screen's width).
    pub wide: bool,
    /// `.markdown`: `**bold**`, `*stressed*`, `` `code` `` and `[label](address)` in the text show as what they mean (iPhone only for now).
    pub marks: bool,
    /// `.lines(n)`: a text field of `n` lines (Android only).
    pub lines: i32,
}

impl UiStyle {
    /// This style, what it leaves unsaid taken from `around`.
    fn over(self, around: UiStyle) -> UiStyle {
        UiStyle {
            color: self.color.or(around.color),
            size: if self.size > 0 { self.size } else { around.size },
            bold: self.bold || around.bold,
            wide: self.wide || around.wide,
            marks: self.marks || around.marks,
            lines: if self.lines > 0 { self.lines } else { around.lines },
        }
    }
}

/// Where a column places its parts across its width, a row across its height.
#[derive(Clone, Copy, PartialEq)]
pub enum UiAlign {
    Start,
    Center,
    End,
}

#[allow(dead_code)] // the runtime's
impl UiAlign {
    /// How far a part goes from the start, with `free` pixels left around it.
    pub fn offset(self, free: i32) -> i32 {
        match self {
            UiAlign::Start => 0,
            UiAlign::Center => free / 2,
            UiAlign::End => free,
        }
    }
}

/// A column that places its parts takes all the width it is given: there is no other way to
/// have something in the middle of the window.
#[allow(dead_code)]
pub fn ui_fills(node: &UiNode) -> bool {
    match node {
        UiNode::Column(parts, a) => *a != UiAlign::Start || parts.iter().any(ui_fills),
        UiNode::Row(parts, _) => parts.iter().any(ui_fills),
        UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) => ui_fills(inner),
        #[cfg(mobile)]
        UiNode::Boxed(_, _, inner) | UiNode::Titled(_, inner) | UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_fills(inner),
        #[cfg(mobile)]
        UiNode::Pushed(main, _, _) => ui_fills(main),
        UiNode::Context(inner, _) => ui_fills(inner),
        UiNode::Canvas(c) => c.width == 0,
        _ => false,
    }
}

/// The same, down: a `ui.fill` height somewhere inside.
#[allow(dead_code)]
pub fn ui_fills_down(node: &UiNode) -> bool {
    match node {
        UiNode::Column(parts, _) | UiNode::Row(parts, _) => parts.iter().any(ui_fills_down),
        UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) => ui_fills_down(inner),
        #[cfg(mobile)]
        UiNode::Boxed(_, _, inner) | UiNode::Titled(_, inner) | UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_fills_down(inner),
        #[cfg(mobile)]
        UiNode::Pushed(main, _, _) => ui_fills_down(main),
        UiNode::Context(inner, _) => ui_fills_down(inner),
        UiNode::Canvas(c) => c.height == 0,
        _ => false,
    }
}

#[allow(dead_code)] // the interpreter only uses `ui_describe`
pub fn ui_tree(text: &str) -> UiNode {
    let mut chars = text.chars();
    ui_node(&mut chars, &mut [0, 0, 0], UiStyle::default())
}

/// What `ui.show` gives back (src/ui.rs): `-1` the window closed, `n` button `n` clicked,
/// `-2 - k` field `k` changed, its text then given by `ui.typed`.
#[allow(dead_code)]
pub fn ui_changed(field: usize) -> i64 {
    -2 - field as i64
}

/// A view's shape, `C2(T,R2(B,B))`: when it has not changed, a window keeps its widgets and only
/// changes their texts and styles, so a field being typed into keeps its cursor (even one that
/// turns red while it is wrong).
#[allow(dead_code)]
pub fn ui_shape(node: &UiNode) -> String {
    match node {
        UiNode::Text(_) => "T".into(),
        UiNode::Button(..) => "B".into(),
        UiNode::Input(..) => "I".into(),
        UiNode::Check(..) => "X".into(),
        UiNode::Slider(_, min, max, _) => format!("W{min}:{max}"),
        // Their items: a list only changes its selection in place.
        UiNode::Choice(items, ..) => format!("O{items:?}"),
        UiNode::Table(t) => format!("G{:?}{:?}", t.headers, t.rows),
        UiNode::Column(parts, a) | UiNode::Row(parts, a) => {
            let inside: Vec<String> = parts.iter().map(ui_shape).collect();
            let kind = if matches!(node, UiNode::Row(..)) { 'R' } else { 'C' };
            format!("{kind}{}{}({})", *a as u8, parts.len(), inside.join(","))
        }
        UiNode::Image(path, width) => format!("P{width}:{path}"),
        // The names and the tab in use: a tab bar is made again when they change.
        #[cfg(mobile)]
        UiNode::Tabs(parts, icons) => format!("H{icons:?}{:?}", parts.iter().map(|p| match p { UiNode::Text(t) => format!("*{t}"), UiNode::Button(t, n) => format!("{n}{t}"), _ => String::new() }).collect::<Vec<_>>()),
        #[cfg(mobile)]
        UiNode::Date(..) => "N".into(),
        #[cfg(mobile)]
        UiNode::Progress(_, most) => format!("V{most}"),
        #[cfg(mobile)]
        UiNode::Stepper(_, min, max, _) => format!("U{min}:{max}"),
        #[cfg(mobile)]
        UiNode::Spinner => "Z".into(),
        #[cfg(ios)]
        UiNode::Native(id, w, h) => format!("F{id}:{w}:{h}"),
        #[cfg(mobile)]
        UiNode::Search(..) => "Q".into(),
        UiNode::Context(inner, items) => format!("J{items:?}({})", ui_shape(inner)),
        UiNode::Styled(_, inner) => ui_shape(inner),
        UiNode::Spaced(m, inner) => format!("M{m}({})", ui_shape(inner)),
        #[cfg(mobile)]
        UiNode::Boxed(c, r, inner) => format!("X{c}:{r}({})", ui_shape(inner)),
        #[cfg(mobile)]
        UiNode::Titled(_, inner) => ui_shape(inner),
        #[cfg(mobile)]
        UiNode::Searched(inner, ..) => format!("K({})", ui_shape(inner)),
        #[cfg(mobile)]
        UiNode::Barred(inner, buttons) => format!("E{buttons:?}({})", ui_shape(inner)),
        #[cfg(mobile)]
        UiNode::Pushed(main, page, _) => format!("A({})({})", ui_shape(main), ui_shape(page)),
        // Not its drawing, which changes at every frame.
        UiNode::Canvas(c) => format!("D{}x{}:{:?}{:?}{}", c.width, c.height, c.mouse, c.key, c.gpu()),
        // Nor its clocks: each system compares those itself, widgets stay when one starts.
        UiNode::Every(_, _, inner) => ui_shape(inner),
    }
}

/// The texts, buttons and fields of a view, in order, each with its style.
#[allow(dead_code)]
pub fn ui_leaves(node: &UiNode) -> Vec<(&UiNode, UiStyle)> {
    match node {
        UiNode::Column(parts, _) | UiNode::Row(parts, _) => parts.iter().flat_map(ui_leaves).collect(),
        UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) => ui_leaves(inner),
        #[cfg(mobile)]
        UiNode::Boxed(_, _, inner) | UiNode::Titled(_, inner) | UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_leaves(inner),
        #[cfg(mobile)]
        UiNode::Pushed(main, page, _) => ui_leaves(main).into_iter().chain(ui_leaves(page)).collect(),
        UiNode::Context(inner, _) => ui_leaves(inner),
        UiNode::Styled(style, leaf) => alloc::vec![(&**leaf, *style)],
        leaf => alloc::vec![(leaf, UiStyle::default())],
    }
}

/// The leaves of a view and of the page pushed over it, in the order they were built.
#[allow(dead_code)]
pub fn ui_leaves_of<'a>(view: &'a UiNode, page: Option<&'a UiNode>) -> Vec<(&'a UiNode, UiStyle)> {
    let mut all = ui_leaves(view);
    all.extend(page.map(ui_leaves).unwrap_or_default());
    all
}

/// A line of `KOVA_UI_SCRIPT`'s input: `3` clicks button 3, `0=Ada` types `Ada` into field 0;
/// anything else closes the window.
#[allow(dead_code)]
pub fn ui_answer(line: &str) -> (i64, Option<String>) {
    let line = line.trim_end_matches(['\n', '\r']);
    match line.split_once('=') {
        Some((k, text)) => match k.trim().parse() {
            Ok(k) => (ui_changed(k), Some(text.into())),
            Err(_) => (-1, None),
        },
        None => (line.trim().parse().unwrap_or(-1), None),
    }
}

/// The number before the next `:`.
fn ui_number(chars: &mut core::str::Chars) -> usize {
    let mut n = 0usize;
    for c in chars.by_ref() {
        match c.to_digit(10) {
            Some(d) => n = n * 10 + d as usize,
            None => break, // the `:`
        }
    }
    n
}

/// The inline marks of a line of Markdown: the text without them, and the runs they covered as (start, length, kind) in
/// UTF-16 units: 1 bold, 2 stressed, 3 code, 4 link (the address after the label's end is dropped too).
#[allow(dead_code)]
pub fn ui_marks(text: &str) -> (String, Vec<(usize, usize, u8, String)>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut plain, mut runs) = (String::new(), Vec::new());
    let mut width = 0usize;
    let (mut bold, mut stressed, mut code) = (None::<usize>, None::<usize>, None::<usize>);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '`' {
            match code.take() {
                Some(from) => runs.push((from, width - from, 3, String::new())),
                None => code = Some(width),
            }
            i += 1;
        } else if code.is_some() {
            plain.push(c);
            width += c.len_utf16();
            i += 1;
        } else if c == '*' && next == Some('*') {
            match bold.take() {
                Some(from) => runs.push((from, width - from, 1, String::new())),
                None => bold = Some(width),
            }
            i += 2;
        } else if c == '*' {
            match stressed.take() {
                Some(from) => runs.push((from, width - from, 2, String::new())),
                None => stressed = Some(width),
            }
            i += 1;
        } else if c == '[' {
            // `[label](address)`: the label stays, as a link.
            let rest: String = chars[i + 1..].iter().collect();
            match rest.find("](").and_then(|m| rest[m + 2..].find(')').map(|e| (m, e))) {
                Some((m, e)) => {
                    let label = &rest[..m];
                    let len: usize = label.chars().map(char::len_utf16).sum();
                    runs.push((width, len, 4, String::from(&rest[m + 2..m + 2 + e])));
                    plain.push_str(label);
                    width += len;
                    i += 1 + label.chars().count() + 2 + rest[m + 2..m + 2 + e].chars().count() + 1;
                }
                None => {
                    plain.push(c);
                    width += 1;
                    i += 1;
                }
            }
        } else {
            plain.push(c);
            width += c.len_utf16();
            i += 1;
        }
    }
    (plain, runs)
}

/// The buttons a view gives its page's navigation bar, in the order they were written.
#[cfg(mobile)]
pub fn ui_bar_buttons(node: &UiNode) -> Vec<(String, usize)> {
    match node {
        UiNode::Barred(_, buttons) => buttons.iter().rev().cloned().collect(),
        UiNode::Titled(_, inner) | UiNode::Boxed(_, _, inner) | UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) | UiNode::Searched(inner, ..) => ui_bar_buttons(inner),
        _ => Vec::new(),
    }
}

/// The color a view gives the whole window (`.background(ui.page)` on the view `view` returns), if it does.
#[cfg(mobile)]
pub fn ui_backdrop(node: &UiNode) -> Option<u32> {
    match node {
        UiNode::Boxed(c, _, inner) if *c > 0xff_ffff => Some(*c).or_else(|| ui_backdrop(inner)),
        UiNode::Pushed(main, _, _) => ui_backdrop(main),
        UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_backdrop(inner),
        UiNode::Boxed(_, _, inner) | UiNode::Titled(_, inner) | UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) => ui_backdrop(inner),
        _ => None,
    }
}

/// The search field a view gives its page's navigation bar: what it holds and its number.
#[cfg(mobile)]
pub fn ui_search(node: &UiNode) -> Option<(String, usize)> {
    match node {
        UiNode::Searched(_, text, n) => Some((text.clone(), *n)),
        UiNode::Pushed(main, _, _) => ui_search(main),
        UiNode::Barred(inner, _) | UiNode::Titled(_, inner) | UiNode::Boxed(_, _, inner) | UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) => ui_search(inner),
        UiNode::Column(parts, _) | UiNode::Row(parts, _) => parts.iter().find_map(ui_search),
        _ => None,
    }
}

/// The title a view gives its page (`.title("…")`), if it does.
#[cfg(mobile)]
pub fn ui_title(node: &UiNode) -> Option<String> {
    match node {
        UiNode::Titled(t, _) => Some(t.clone()),
        UiNode::Pushed(main, _, _) => ui_title(main),
        UiNode::Barred(inner, _) | UiNode::Searched(inner, ..) => ui_title(inner),
        UiNode::Column(parts, _) | UiNode::Row(parts, _) => parts.iter().find_map(ui_title),
        UiNode::Spaced(_, inner) | UiNode::Every(_, _, inner) | UiNode::Boxed(_, _, inner) => ui_title(inner),
        _ => None,
    }
}

fn ui_node(chars: &mut core::str::Chars, counts: &mut [usize; 3], around: UiStyle) -> UiNode {
    let (mut own, mut margin) = (UiStyle::default(), None);
    #[cfg_attr(not(ios), allow(unused_variables, unused_mut))]
    let (mut back, mut round) = (None, 0);
    #[cfg_attr(not(ios), allow(unused_variables, unused_mut))]
    let (mut icons, mut title): (Option<String>, Option<String>) = (None, None);
    // What listens, the last one written first.
    let mut listening = Vec::new();
    let mut kind = chars.next().unwrap_or('C');
    while kind == 'S' {
        let key = chars.next();
        let n = ui_number(chars);
        match key {
            Some('c') => own.color = own.color.or(Some(n as u32)),
            Some('s') if own.size == 0 => own.size = n as i32,
            Some('b') => own.bold = true,
            Some('w') => own.wide = true,
            Some('k') => own.marks = true,
            Some('l') => own.lines = n as i32,
            Some('m') => margin = margin.or(Some(n as i32)),
            Some('g') => back = back.or(Some(n as u32)),
            Some('r') => round = n as i32,
            // `.icons([…])` and `.title("…")`: a text of `n` characters follows.
            Some(key @ ('i' | 't')) => {
                let text: String = chars.by_ref().take(n).collect();
                if key == 'i' { icons = Some(text) } else { title = title.or(Some(text)) }
            }
            Some(key @ ('M' | 'K' | 'E')) => listening.push((key, n as i32)),
            _ => {}
        }
        kind = chars.next().unwrap_or('C');
    }
    let style = own.over(around);
    let mut node = ui_part(kind, chars, counts, style);
    // Numbered after the view's own, as src/ui.rs adds them to its lists.
    let mut clocks = Vec::new();
    for (key, ms) in listening.into_iter().rev() {
        let count = &mut counts[(key != 'E') as usize];
        *count += 1;
        match (key, &mut node) {
            ('M', UiNode::Canvas(c)) => c.mouse = Some(*count - 1),
            ('K', UiNode::Canvas(c)) => c.key = Some(*count - 1),
            _ => clocks.push((ms, *count - 1)),
        }
    }
    let node = match kind {
        // A size on the image itself: a column's text size is not an image's width.
        'P' => match node {
            UiNode::Image(path, _) => UiNode::Image(path, own.size),
            other => other,
        },
        // A button keeps the system's text color unless it was given its own.
        // (On an iPhone only: the other systems' buttons keep theirs.)
        'B' if style.size > 0 || style.bold || (cfg!(mobile) && own.color.is_some()) => UiNode::Styled(UiStyle { color: if cfg!(mobile) { own.color } else { None }, ..style }, node.into()),
        'T' | 'I' if style != UiStyle::default() => UiNode::Styled(style, node.into()),
        _ => node,
    };
    let node = match margin {
        Some(m) => UiNode::Spaced(m, node.into()),
        None => node,
    };
    #[cfg(mobile)]
    let node = match back {
        Some(c) => UiNode::Boxed(c, round, node.into()),
        None => node,
    };
    #[cfg(mobile)]
    let node = match (node, icons) {
        (UiNode::Tabs(parts, _), Some(names)) => UiNode::Tabs(parts, names.split(',').map(|n| n.trim().into()).collect()),
        (node, _) => node,
    };
    #[cfg(mobile)]
    let node = match title {
        Some(t) => UiNode::Titled(t, node.into()),
        None => node,
    };
    #[cfg(not(mobile))]
    let _ = (&icons, &title);
    let _ = (back, round);
    clocks.into_iter().fold(node, |inner, (ms, n)| UiNode::Every(ms, n, inner.into()))
}

fn ui_part(kind: char, chars: &mut core::str::Chars, counts: &mut [usize; 3], style: UiStyle) -> UiNode {
    let align = if matches!(kind, 'T' | 'B' | 'I' | 'P' | 'D' | 'X' | 'W' | 'O' | 'G' | 'N' | 'V' | 'U' | 'Z' | 'Q' | 'F') {
        UiAlign::Start
    } else {
        match chars.next() {
            Some('C') => UiAlign::Center,
            Some('R' | 'B') => UiAlign::End,
            _ => UiAlign::Start,
        }
    };
    let n = ui_number(chars);
    match kind {
        'D' => {
            let body: String = chars.by_ref().take(n).collect();
            let (size, ops) = body.split_once('\n').unwrap_or((&body, ""));
            let (width, height) = size.split_once(' ').unwrap_or((size, ""));
            counts[2] += 1;
            UiNode::Canvas(UiCanvas { width: width.parse().unwrap_or(1), height: height.parse().unwrap_or(1), number: counts[2] - 1, ops: ui_ops(ops), ..UiCanvas::default() })
        }
        'X' | 'W' | 'O' | 'G' | 'N' | 'U' => {
            let body: String = chars.by_ref().take(n).collect();
            counts[1] += 1;
            let number = counts[1] - 1;
            let (head, rest) = body.split_once('\n').unwrap_or((&body, ""));
            let numbers: Vec<i32> = head.split(' ').map(|w| w.parse().unwrap_or(0)).collect();
            let at = |k: usize| numbers.get(k).copied().unwrap_or(0);
            let lines: Vec<String> = rest.split('\n').map(String::from).collect();
            match kind {
                'X' => UiNode::Check(rest.into(), at(0) == 1, number),
                #[cfg(mobile)]
                'N' => UiNode::Date(body, number),
                'N' => UiNode::Input(body, number),
                #[cfg(mobile)]
                'U' => UiNode::Stepper(at(0), at(1), at(2), number),
                'W' | 'U' => UiNode::Slider(at(0), at(1), at(2), number),
                'O' => UiNode::Choice(if rest.is_empty() { Vec::new() } else { lines }, at(0), number),
                _ => {
                    // The selection, the columns, whether the first line is the headers, the lines.
                    let (columns, headed) = (at(1).max(1) as usize, at(2) == 1);
                    let cells: Vec<String> = if rest.is_empty() { Vec::new() } else { lines };
                    let mut rows: Vec<Vec<String>> = cells.chunks(columns).map(|c| c.to_vec()).collect();
                    let headers = if headed && !rows.is_empty() { rows.remove(0) } else { Vec::new() };
                    UiNode::Table(UiTable { headers, rows, selected: at(0), number, deletable: at(3) == 1 })
                }
            }
        }
        'F' => {
            let body: String = chars.by_ref().take(n).collect();
            #[cfg(ios)]
            {
                let mut numbers = body.split(' ');
                let id = numbers.next().and_then(|w| w.parse().ok()).unwrap_or(0);
                let mut size = || numbers.next().and_then(|w| w.parse().ok()).unwrap_or(1);
                let (width, height) = (size(), size());
                return UiNode::Native(id, width, height);
            }
            #[cfg(not(ios))]
            {
                let _ = body;
                UiNode::Text(String::new())
            }
        }
        'Z' => {
            let _: String = chars.by_ref().take(n).collect();
            #[cfg(mobile)]
            return UiNode::Spinner;
            #[cfg(not(mobile))]
            UiNode::Text("…".into())
        }
        'V' => {
            let body: String = chars.by_ref().take(n).collect();
            let mut numbers = body.split(' ').map(|w| w.parse::<i32>().unwrap_or(0));
            let (value, most) = (numbers.next().unwrap_or(0), numbers.next().unwrap_or(1).max(1));
            #[cfg(mobile)]
            return UiNode::Progress(value, most);
            // No such bar: a line of blocks, as wide as the total up to 20.
            #[cfg(not(mobile))]
            {
                let cells = most.min(20);
                let full = (value as i64 * cells as i64 / most as i64) as usize;
                let bar: String = (0..cells as usize).map(|k| if k < full { '▰' } else { '▱' }).collect();
                UiNode::Text(format!("{bar} {}%", value as i64 * 100 / most as i64))
            }
        }
        'T' | 'B' | 'I' | 'P' | 'Q' => {
            let label: String = chars.by_ref().take(n).collect();
            match kind {
                'T' => return UiNode::Text(label),
                'P' => return UiNode::Image(label, 0),
                _ => {}
            }
            let count = &mut counts[matches!(kind, 'I' | 'Q') as usize];
            *count += 1;
            #[cfg(mobile)]
            if kind == 'Q' {
                return UiNode::Search(label, *count - 1);
            }
            if matches!(kind, 'I' | 'Q') { UiNode::Input(label, *count - 1) } else { UiNode::Button(label, *count - 1) }
        }
        _ => {
            let parts: Vec<UiNode> = (0..n).map(|_| ui_node(chars, counts, style)).collect();
            #[cfg(mobile)]
            if kind == 'H' {
                return UiNode::Tabs(parts.into_iter().map(|p| match p { UiNode::Styled(_, inner) => *inner, other => other }).collect(), Vec::new());
            }
            // A page over a view: [the view, the page, a hidden button for the back event].
            if kind == 'A' && parts.len() == 3 {
                let mut parts = parts.into_iter();
                let (main, page) = (parts.next().unwrap(), parts.next().unwrap());
                #[cfg(mobile)]
                if let Some(UiNode::Button(_, back)) = parts.next() {
                    return UiNode::Pushed(main.into(), page.into(), back);
                }
                // Elsewhere there is no such screen: the page shows below the view.
                return UiNode::Column(alloc::vec![main, page], UiAlign::Start);
            }
            // A button in the navigation bar: [the page, a hidden button for the label and the event].
            if kind == 'E' && parts.len() == 2 {
                let mut parts = parts.into_iter();
                let inner = parts.next().unwrap();
                #[cfg(mobile)]
                if let Some(UiNode::Button(label, n)) = parts.next() {
                    return match inner {
                        UiNode::Barred(more, mut buttons) => {
                            buttons.insert(0, (label, n));
                            UiNode::Barred(more, buttons)
                        }
                        other => UiNode::Barred(other.into(), alloc::vec![(label, n)]),
                    };
                }
                return inner;
            }
            // A search field for the navigation bar: [the field, the page].
            #[cfg(mobile)]
            if kind == 'K' && parts.len() == 2 {
                let mut parts = parts.into_iter();
                if let (Some(UiNode::Search(text, n)), Some(main)) = (parts.next(), parts.next()) {
                    return UiNode::Searched(main.into(), text, n);
                }
                return UiNode::Column(alloc::vec![], align);
            }
            if kind == 'J' {
                let mut parts = parts.into_iter();
                let inner = parts.next().unwrap_or(UiNode::Text(String::new()));
                // The items are hidden buttons, there for their numbers.
                return UiNode::Context(inner.into(), parts.filter_map(|p| match p { UiNode::Button(l, n) => Some((l, n)), _ => None }).collect());
            }
            if matches!(kind, 'R' | 'H') { UiNode::Row(parts, align) } else { UiNode::Column(parts, align) }
        }
    }
}

/// `column(text "0 clics", button "Go")`: what `KOVA_UI_SCRIPT` prints instead of a window.
pub fn ui_describe(text: &str) -> String {
    let (menus, text) = ui_menus(text);
    let named = |m: &UiMenu| format!("{}({})", m.title, m.items.iter().map(|i| if i.2.is_empty() { i.0.clone() } else { format!("{} [{}]", i.0, i.2) }).collect::<Vec<_>>().join(", "));
    let menus: String = menus.iter().map(|m| format!("menu {} ", named(m))).collect();
    fn write(node: &UiNode, out: &mut String) {
        let group = |name: &str, parts: &[UiNode], out: &mut String| {
            out.push_str(name);
            out.push('(');
            for (i, p) in parts.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write(p, out);
            }
            out.push(')');
        };
        match node {
            UiNode::Text(t) => out.push_str(&format!("text {t:?}")),
            UiNode::Button(t, _) => out.push_str(&format!("button {t:?}")),
            UiNode::Input(t, _) => out.push_str(&format!("input {t:?}")),
            UiNode::Check(t, on, _) => out.push_str(&format!("checkbox {t:?} {}", if *on { "on" } else { "off" })),
            UiNode::Slider(v, min, max, _) => out.push_str(&format!("slider {v} of {min} to {max}")),
            UiNode::Choice(items, k, _) => out.push_str(&format!("choice {items:?} at {k}")),
            UiNode::Table(t) if t.headers.is_empty() => out.push_str(&format!("list {:?} at {}", t.rows, t.selected)),
            UiNode::Table(t) => out.push_str(&format!("table {:?} {:?} at {}", t.headers, t.rows, t.selected)),
            UiNode::Column(parts, UiAlign::Start) => group("column", parts, out),
            UiNode::Column(parts, UiAlign::Center) => group("column center", parts, out),
            UiNode::Column(parts, UiAlign::End) => group("column right", parts, out),
            UiNode::Row(parts, UiAlign::Start) => group("row", parts, out),
            UiNode::Row(parts, UiAlign::Center) => group("row center", parts, out),
            UiNode::Row(parts, UiAlign::End) => group("row bottom", parts, out),
            #[cfg(mobile)]
            UiNode::Tabs(parts, icons) => {
                group("row center", parts, out);
                if !icons.is_empty() {
                    out.push_str(&format!(" icons({})", icons.join(", ")));
                }
            }
            #[cfg(mobile)]
            UiNode::Date(t, _) => out.push_str(&format!("input {t:?}")),
            #[cfg(mobile)]
            UiNode::Progress(v, most) => out.push_str(&format!("progress {v} of {most}")),
            #[cfg(mobile)]
            UiNode::Stepper(v, min, max, _) => out.push_str(&format!("slider {v} of {min} to {max}")),
            #[cfg(mobile)]
            UiNode::Spinner => out.push_str("text \"…\""),
            #[cfg(ios)]
            UiNode::Native(id, w, h) => out.push_str(&format!("native {id} {w}x{h}")),
            #[cfg(mobile)]
            UiNode::Search(t, _) => out.push_str(&format!("input {t:?}")),
            UiNode::Context(inner, items) => {
                write(inner, out);
                out.push_str(&format!(" context({})", items.iter().map(|(l, _)| format!("{l:?}")).collect::<Vec<_>>().join(", ")));
            }
            UiNode::Image(path, 0) => out.push_str(&format!("image {path:?}")),
            UiNode::Image(path, width) => out.push_str(&format!("image {path:?} size({width})")),
            UiNode::Styled(style, leaf) => {
                write(leaf, out);
                if let Some(c) = style.color {
                    out.push_str(&format!(" color(#{c:06x})"));
                }
                if style.size > 0 {
                    out.push_str(&format!(" size({})", style.size));
                }
                if style.bold {
                    out.push_str(" bold");
                }
                if style.wide {
                    out.push_str(" no_wrap");
                }
                if style.lines > 0 {
                    out.push_str(&format!(" lines({})", style.lines));
                }
            }
            UiNode::Spaced(m, inner) => {
                write(inner, out);
                out.push_str(&format!(" margin({m})"));
            }
            #[cfg(mobile)]
            UiNode::Pushed(main, page, _) => {
                write(main, out);
                out.push_str(" pushing(");
                write(page, out);
                out.push(')');
            }
            #[cfg(mobile)]
            UiNode::Barred(inner, buttons) => {
                write(inner, out);
                for (label, _) in buttons.iter().rev() {
                    out.push_str(&format!(" nav_button({label})"));
                }
            }
            #[cfg(mobile)]
            UiNode::Searched(inner, ..) => {
                write(inner, out);
                out.push_str(" searchable");
            }
            #[cfg(mobile)]
            UiNode::Titled(t, inner) => {
                write(inner, out);
                out.push_str(&format!(" title({t})"));
            }
            #[cfg(mobile)]
            UiNode::Boxed(c, r, inner) => {
                write(inner, out);
                out.push_str(&format!(" background({c}) rounded({r})"));
            }
            UiNode::Every(ms, _, inner) => {
                write(inner, out);
                out.push_str(&format!(" every({ms})"));
            }
            UiNode::Canvas(c) => {
                let side = |n: i32| if n == 0 { "fill".into() } else { format!("{n}") };
                out.push_str(&format!("canvas {}x{}", side(c.width), side(c.height)));
                for op in &c.ops {
                    out.push_str(&match op {
                        UiOp::Clear(c) => format!(" clear(#{c:06x})"),
                        UiOp::Rect { x, y, w, h, color, outline } => format!(" rect({x} {y} {w} {h} #{color:06x} {outline})"),
                        UiOp::Circle { x, y, r, color, outline } => format!(" circle({x} {y} {r} #{color:06x} {outline})"),
                        UiOp::Line { x, y, x2, y2, color, thickness } => format!(" line({x} {y} {x2} {y2} #{color:06x} {thickness})"),
                        UiOp::Text { x, y, size, color, text } => format!(" text({x} {y} {size} #{color:06x} {text:?})"),
                        UiOp::Image { x, y, w, h, path } => format!(" image({x} {y} {w} {h} {path:?})"),
                        UiOp::Gpu => " gpu".into(),
                        UiOp::GlClear(c) => format!(" clear(#{c:06x})"),
                        UiOp::GlShader(..) => " shader".into(),
                        UiOp::GlUniform(name, values) => format!(" uniform({name:?} {values:?})"),
                        UiOp::GlTriangles(sizes, data) => format!(" triangles({} of {sizes:?})", data.len()),
                        UiOp::GlTexture(w, h, _) => format!(" texture({w}x{h})"),
                    });
                }
            }
        }
    }
    let mut out = menus;
    write(&ui_tree(text), &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;


    /// A damaged sound file is refused or played, and never stops the program.
    #[test]
    fn broken_sounds() {
        let sounds: [&[u8]; 8] = [
            include_bytes!("../tests/data/tone.mp3"),
            include_bytes!("../tests/data/tone.flac"),
            include_bytes!("../tests/data/tone.opus"),
            include_bytes!("../tests/data/tone.ogg"),
            include_bytes!("../tests/data/tone.aac"),
            include_bytes!("../tests/data/tone.m4a"),
            include_bytes!("../tests/data/tone51.ogg"),
            include_bytes!("../tests/data/tone51.m4a"),
        ];
        // A box of an M4A said to be as long as the largest number there is.
        let mut long = sounds[5].to_vec();
        let moov = long.windows(4).position(|w| w == b"moov").unwrap();
        long.splice(moov - 4..moov + 4, [&[0, 0, 0, 1][..], b"moov", &[255; 8]].concat());
        assert!(aac_as_wav(&long).is_none());
        // `KOVA_FUZZ=10000 cargo test --release broken_sounds`: a longer search. (Without
        // `--release`, `opuscule` stops on additions that are meant to wrap.)
        let rounds = std::env::var("KOVA_FUZZ").ok().and_then(|n| n.parse().ok()).unwrap_or(4);
        let threads: Vec<_> = (0..8usize).map(|k| {
            let sound = sounds[k].to_vec();
            std::thread::spawn(move || {
                let mut bad = Vec::new();
                for seed in 0..rounds {
                    let mut state = seed * 8 + k as u64 + 1;
                    let mut next = |n: usize| {
                        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                        (state >> 33) as usize % n
                    };
                    let mut data = sound.clone();
                    for _ in 0..1 + next(4) {
                        // Half of the time in the first bytes, which say how the rest is made.
                        let at = if next(2) == 0 { next(data.len().min(300)) } else { next(data.len()) };
                        match next(4) {
                            0 => data[at] = next(256) as u8,
                            1 => data[at] = 255,
                            2 => data.truncate(at.max(1)),
                            _ if data.len() > 1 => drop(data.remove(at)),
                            _ => {}
                        }
                    }
                    if std::panic::catch_unwind(|| sound_as_wav(&data)).is_err() {
                        bad.push((k, seed));
                    }
                }
                bad
            })
        }).collect();
        let bad: Vec<_> = threads.into_iter().flat_map(|t| t.join().unwrap()).collect();
        assert!(bad.is_empty(), "(sound, seed): {bad:?}");
    }
    #[test]
    fn libraries() {
        assert_eq!(library_files("sqlite3", "linux")[..3], ["libsqlite3.so", "libsqlite3.so.0", "libsqlite3.so.1"]);
        assert_eq!(library_files("m", "linux"), ["libm.so.6"]);
        assert_eq!(library_files("libgtk-4.so.1", "linux"), ["libgtk-4.so.1"]);
        assert_eq!(library_files("sqlite3", "windows"), ["sqlite3.dll", "libsqlite3.dll"]);
        assert_eq!(library_files("C:\\x\\a.dll", "windows"), ["C:\\x\\a.dll"]);
        assert_eq!(library_files("AppKit", "macos")[4], "/System/Library/Frameworks/AppKit.framework/AppKit");
    }

    #[test]
    fn ui_gestures_wait_in_order() {
        let mut q = UiQueue::new();
        q.hear(5, String::new());
        q.hear(-2, ui_mouse("move", 1, 1, 0));
        q.hear(-2, ui_mouse("move", 2, 2, 0));
        q.hear(-2, ui_mouse("press", 2, 2, 1));
        q.hear(5, String::new());
        q.hear(-2, ui_mouse("move", 3, 3, 0));
        assert_eq!(q.next(), Some((5, String::new())));
        assert_eq!(q.next(), Some((-2, "move 2 2 0".into())));
        assert_eq!(q.next(), Some((-2, "press 2 2 1".into())));
        assert_eq!(q.next(), Some((-2, "move 3 3 0".into())));
        assert_eq!(q.next(), None);
    }

    #[test]
    fn ui_canvas_read_back() {
        let tree = ui_tree("SE16:SK0:SM0:Sm4:D39:3 2\nC 5\nT 1 -2 9 0 3:a b\nL 0 0 1 1 7 2\n");
        let UiNode::Every(16, 0, spaced) = tree else { panic!() };
        let UiNode::Spaced(4, canvas) = *spaced else { panic!() };
        let UiNode::Canvas(c) = *canvas else { panic!() };
        assert_eq!((c.width, c.height, c.mouse, c.key), (3, 2, Some(0), Some(1)));
        assert_eq!(c.ops[1], UiOp::Text { x: 1, y: -2, size: 9, color: 0, text: "a b".into() });
        assert_eq!(c.ops[2], UiOp::Line { x: 0, y: 0, x2: 1, y2: 1, color: 7, thickness: 2 });
    }

    #[test]
    fn vorbis_becomes_wav() {
        let made = vorbis_as_wav(include_bytes!("../tests/data/tone.ogg")).expect("a Vorbis");
        let wav = wav(&made).expect("a WAV");
        assert_eq!((wav.channels, wav.rate, wav.bits), (1, 22050, 16));
        assert!((6000..10000).contains(&(wav.samples.len() / 2)), "{}", wav.samples.len() / 2);
        assert!(wav.samples.iter().any(|&b| b != 0), "silence");
        if let Ok(dir) = std::env::var("KOVA_DUMP") {
            std::fs::write(format!("{dir}/vorbis.wav"), &made).unwrap();
        }
        let surround = vorbis_as_wav(include_bytes!("../tests/data/tone51.ogg")).expect("5.1");
        assert_eq!(wav_of(&surround).channels, 6);
        assert!(vorbis_as_wav(include_bytes!("../tests/data/tone.opus")).is_none(), "an Opus is not a Vorbis");
        assert!(vorbis_as_wav(b"OggS not really").is_none());
    }

    fn wav_of(data: &[u8]) -> Wav<'_> {
        wav(data).expect("a WAV")
    }

    #[test]
    fn aac_becomes_wav() {
        // The same tone as ADTS frames and in an M4A: both must give the same sound.
        let adts = aac_as_wav(include_bytes!("../tests/data/tone.aac")).expect("ADTS");
        let m4a = aac_as_wav(include_bytes!("../tests/data/tone.m4a")).expect("M4A");
        let (adts, m4a) = (wav(&adts).expect("a WAV"), wav(&m4a).expect("a WAV"));
        assert_eq!((adts.channels, adts.rate, adts.bits), (1, 22050, 16));
        assert_eq!((m4a.channels, m4a.rate), (1, 22050));
        // 0.37 s, give or take the encoder's frames.
        assert!((6000..10000).contains(&(adts.samples.len() / 2)), "{}", adts.samples.len() / 2);
        assert!(adts.samples.iter().any(|&b| b != 0), "silence");
        assert!(m4a.samples.iter().any(|&b| b != 0), "silence");
        assert!(aac_as_wav(b"not a sound at all, just text").is_none());
        assert!(aac_as_wav(include_bytes!("../tests/data/tone.mp3")).is_none());
        // 5.1 stays 5.1.
        let surround = aac_as_wav(include_bytes!("../tests/data/tone51.m4a")).expect("5.1");
        let surround = wav(&surround).expect("a WAV");
        assert_eq!((surround.channels, surround.rate), (6, 22050));
        assert!(surround.samples.iter().any(|&b| b != 0), "silence");
        let stereo = stereo_wav(&surround).expect("stereo");
        let stereo = wav(&stereo).expect("a WAV");
        assert_eq!((stereo.channels, stereo.samples.len() * 3), (2, surround.samples.len()));
        assert!(stereo.samples.iter().any(|&b| b != 0), "silence");
    }

    #[test]
    fn mp3_becomes_wav() {
        let tone = include_bytes!("../tests/data/tone.mp3");
        let made = mp3_as_wav(tone).expect("an MP3");
        let wav = wav(&made).expect("a WAV");
        assert_eq!((wav.channels, wav.rate, wav.bits), (1, 22050, 16));
        // 0.3 s, give or take the encoder's frames.
        assert!((6000..8000).contains(&(wav.samples.len() / 2)), "{}", wav.samples.len() / 2);
        assert!(wav.samples.iter().any(|&b| b != 0), "silence");
        assert!(mp3_as_wav(b"not a sound at all, just text").is_none());
        assert!(mp3_as_wav(&made).is_none(), "a WAV is not an MP3");
    }

    #[test]
    fn flac_becomes_wav() {
        let tone = include_bytes!("../tests/data/tone.flac");
        let made = flac_as_wav(tone).expect("a FLAC");
        let wav = wav(&made).expect("a WAV");
        assert_eq!((wav.channels, wav.rate, wav.bits), (1, 22050, 16));
        assert_eq!(wav.samples.len() / 2, 6615, "0.3 s");
        assert!(wav.samples.iter().any(|&b| b != 0), "silence");
        assert!(flac_as_wav(b"fLaC but nothing else").is_none());
        assert!(sound_as_wav(include_bytes!("../tests/data/tone.mp3")).is_some());
    }

    #[test]
    fn opus_becomes_wav() {
        let tone = include_bytes!("../tests/data/tone.opus");
        let made = ogg_as_wav(tone).expect("an Ogg Opus");
        let wav = wav(&made).expect("a WAV");
        assert_eq!((wav.channels, wav.rate, wav.bits), (1, 48000, 16));
        // 0.3 s, give or take the encoder's frames.
        assert!((13000..16000).contains(&(wav.samples.len() / 2)), "{}", wav.samples.len() / 2);
        assert!(wav.samples.iter().any(|&b| b != 0), "silence");
        assert!(ogg_as_wav(b"OggS but nothing else at all, not even a page header").is_none());
        assert!(sound_as_wav(tone).is_some());
    }

    #[test]
    fn wav_kinds() {
        let file = |format: &[u8]| {
            let mut out = alloc::vec::Vec::from(*b"RIFF\0\0\0\0WAVEfmt ");
            out.extend((format.len() as u32).to_le_bytes());
            out.extend(format);
            out.extend(b"data\x02\0\0\0ab");
            out
        };
        let format = |kind: u16, bits: u16, tail: &[u8]| [&kind.to_le_bytes(), &[2, 0][..], &44100u32.to_le_bytes(), &[0; 6], &bits.to_le_bytes(), tail].concat();
        let plain = file(&format(1, 16, &[]));
        let read = wav(&plain).unwrap();
        assert_eq!((read.channels, read.rate, read.bits, read.float, read.samples), (2, 44100, 16, false, &b"ab"[..]));
        assert!(wav(&file(&format(3, 32, &[]))).unwrap().float);
        let extended = format(0xFFFE, 24, &[&[0; 8][..], &[1, 0]].concat());
        assert_eq!(wav(&file(&extended)).unwrap().bits, 24);
        assert!(wav(&file(&format(85, 16, &[]))).is_none(), "MP3 in a WAV");
        assert!(wav(b"RIFFxxxxAVI ").is_none());
    }

    #[test]
    fn ui_gpu_read_back() {
        let body = "3 2\ng\nc 5\ns 3 1:a\nbc\nu 1:t 1.5 -2\nv 2 3 1 0.5 1e3 0 0\nx 1 1 ff0080\nc 6\n";
        let UiNode::Canvas(c) = ui_tree(&format!("D{}:{body}", body.chars().count())) else { panic!() };
        assert!(c.gpu());
        assert_eq!(c.ops[1..], [
            UiOp::GlClear(5),
            UiOp::GlShader("a\nb".into(), "c".into()),
            UiOp::GlUniform("t".into(), alloc::vec![1.5, -2.0]),
            UiOp::GlTriangles(alloc::vec![3, 1], alloc::vec![0.5, 1000.0, 0.0, 0.0]),
            UiOp::GlTexture(1, 1, alloc::vec![255, 0, 128]),
            UiOp::GlClear(6),
        ]);
    }

    #[test]
    fn colors_and_log() {
        assert_eq!(painted("a", 31, true), "\x1b[31ma\x1b[0m");
        assert_eq!(painted(&format!("a {} c", painted("b", 32, true)), 31, true), "\x1b[31ma \x1b[32mb\x1b[0m\x1b[31m c\x1b[0m");
        assert_eq!(painted("a", 31, false), "a");
        let env = |pairs: &'static [(&str, &str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        assert!(colors(true, env(&[])) && !colors(false, env(&[])));
        assert!(!colors(true, env(&[("NO_COLOR", "1")])) && colors(true, env(&[("NO_COLOR", "")])) && !colors(true, env(&[("TERM", "dumb")])));
        assert!(colors(false, env(&[("FORCE_COLOR", "1")])) && !colors(false, env(&[("FORCE_COLOR", "0")])));
        assert_eq!(level_named(Some(" Warning ")), Ok(Some(2)));
        assert_eq!((level_named(None), level_named(Some(""))), (Ok(None), Ok(None)));
        assert_eq!(level_named(Some("verbose")), Err(()));
        assert_eq!(log_line(86400 + 3600 + 62, 1, "hi"), "01:01:02  info     hi\n");
    }

    #[test]
    fn chance_and_numbers() {
        assert_eq!(uuid([0xff; 16]), "ffffffff-ffff-4fff-bfff-ffffffffffff");
        assert_eq!(hex(&[0, 171]), "00ab");
        let mut k = 0u8;
        let mut fill = |b: &mut [u8; 8]| {
            k += 1;
            *b = [k; 8];
        };
        assert!((0..100).all(|_| (1..7).contains(&secure_random(&mut fill, 1, 7))));
        let f = |x: &[f64]| x.iter().map(|v| v.to_bits() as i64).collect::<Vec<_>>();
        assert_eq!(mean(&f(&[1e16, 1.0, -1e16]), true), 1.0 / 3.0);
        assert_eq!(mean(&[1, 2], false), 1.5);
        assert_eq!(mean(&[i64::MAX, i64::MAX], false), i64::MAX as f64);
        assert_eq!(median(&[3, 1, 2], false), 2.0);
        assert_eq!(median(&[4, 1, 3, 2], false), 2.5);
        assert_eq!(median(&f(&[0.5, -1.0]), true), -0.25);
    }

    #[test]
    fn time_zone_rules() {
        let at = |rule: &str, y: i64, m: i64, d: i64, h: i64, min: i64| offset_by_rule(rule.as_bytes(), days_from_civil(y, m, d) * 86400 + h * 3600 + min * 60);
        let paris = "CET-1CEST,M3.5.0,M10.5.0/3";
        // 2026: summer time from March 29 at 1:00 UTC to October 25 at 1:00 UTC.
        assert_eq!(at(paris, 2026, 3, 29, 0, 59), Some(3600));
        assert_eq!(at(paris, 2026, 3, 29, 1, 0), Some(7200));
        assert_eq!(at(paris, 2026, 10, 25, 0, 59), Some(7200));
        assert_eq!(at(paris, 2026, 10, 25, 1, 0), Some(3600));
        assert_eq!(at(paris, 2026, 1, 1, 12, 0), Some(3600));
        // Southern: summer time from October 4 2026 at 2:00 to April 5 2026 at 3:00 (local).
        let sydney = "AEST-10AEDT,M10.1.0,M4.1.0/3";
        assert_eq!(at(sydney, 2026, 4, 4, 15, 59), Some(39600));
        assert_eq!(at(sydney, 2026, 4, 4, 16, 0), Some(36000));
        assert_eq!(at(sydney, 2026, 10, 3, 15, 59), Some(36000));
        assert_eq!(at(sydney, 2026, 10, 3, 16, 0), Some(39600));
        assert_eq!(at(sydney, 2026, 12, 31, 13, 0), Some(39600));
        // New York without dates: March 8 2026 at 7:00 UTC, November 1 at 6:00 UTC.
        assert_eq!(at("EST5EDT", 2026, 3, 8, 6, 59), Some(-18000));
        assert_eq!(at("EST5EDT", 2026, 3, 8, 7, 0), Some(-14400));
        assert_eq!(at("EST5EDT", 2026, 11, 1, 5, 59), Some(-14400));
        assert_eq!(at("EST5EDT", 2026, 11, 1, 6, 0), Some(-18000));
        assert_eq!(at("<+0330>-3:30", 2026, 6, 1, 0, 0), Some(12600));
        assert_eq!(at("UTC0", 2026, 6, 1, 0, 0), Some(0));
        assert_eq!(at("<-03>3", 2026, 6, 1, 0, 0), Some(-10800));
        // Day numbers: `J60` is March 1st even in a leap year.
        assert_eq!(at("XST0XDT,J60/0,J300/0", 2024, 2, 29, 23, 59), Some(0));
        assert_eq!(at("XST0XDT,J60/0,J300/0", 2024, 3, 1, 0, 0), Some(3600));
        assert_eq!(at("Europe/Paris", 2026, 6, 1, 0, 0), None);
        // A file: its last line.
        let file = b"TZif2...\n<+0545>-5:45\n".to_vec();
        assert_eq!(local_offset(0, Some("Asia/Kathmandu"), &|p| (p == "/usr/share/zoneinfo/Asia/Kathmandu").then(|| file.clone())), 20700);
        assert_eq!(local_offset(0, Some("Nowhere/Else"), &|_| None), 0);
        assert_eq!(local_offset(0, Some("<+01>-1"), &|_| None), 3600);
        for days in [-719162, -1, 0, 59, 365, 20384, 2932896] {
            assert_eq!(year_of(days), (1..=9999).rev().find(|&y| days_from_civil(y, 1, 1) <= days).unwrap());
        }
    }

    #[test]
    fn ui_views() {
        assert_eq!(ui_describe("CL2:T7:0 clicsRT2:B2:GoB3:a:b"), "column(text \"0 clics\", row(button \"Go\", button \"a:b\"))");
        assert_eq!(ui_describe("T5:été !"), "text \"été !\"");
        // The last written comes first; a group hands its style down; a part's own style wins.
        assert_eq!(ui_describe("Ss20:Ss10:Sb1:T1:a"), "text \"a\" size(20) bold");
        assert_eq!(ui_describe("Sc255:Ss9:CL2:Ss5:T1:aB1:b"), "column(text \"a\" color(#0000ff) size(5), button \"b\" size(9))");
        assert_eq!(ui_describe("Ss9:RT1:Ss64:P5:a.png"), "row(image \"a.png\" size(64))");
        assert_eq!(ui_describe("Ss9:RT1:P5:a.png"), "row(image \"a.png\")");
        assert_eq!(ui_describe("Sm4:Sb1:T1:a"), "text \"a\" bold margin(4)");
    }
}

/// `files.matching(pattern)`: the paths that `pattern` describes, sorted, with `/` between the
/// names. In each name `*` stands for any characters and `?` for one; a name `**` for any number
/// of folders (none included). A wildcard does not reach names starting with `.` unless the name
/// written starts with `.` too, as in a shell. `list` gives a folder's names, `kind` says of a
/// path whether it is there (`None`), a folder, and a link: `**` does not go through links, which
/// could make it turn round forever. The folder before the first wildcard must be there (failure
/// 1, `NotFound`); folders that cannot be read further down are left out.
pub fn matching(pattern: &str, list: &dyn Fn(&str) -> Option<Vec<String>>, kind: &dyn Fn(&str) -> Option<(bool, bool)>) -> Result<Vec<String>, i64> {
    let absolute = pattern.starts_with('/');
    let names: Vec<&str> = pattern.split(['/', '\\']).filter(|n| !n.is_empty()).collect();
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let wild = |n: &str| n.contains(['*', '?']);
    let fixed = names.iter().take_while(|n| !wild(n)).count();
    let mut base = String::from(if absolute { "/" } else { "" });
    let start = fixed.min(names.len() - 1);
    for n in &names[..start] {
        base = joined(&base, n);
    }
    if fixed < names.len() && !base.is_empty() && kind(&base).is_none_or(|(folder, _)| !folder) {
        return Err(1);
    }
    let rest = &names[start..];
    let mut found = Vec::new();
    walk(&base, rest, list, kind, &mut found);
    found.sort();
    found.dedup();
    Ok(found)
}

fn joined(folder: &str, name: &str) -> String {
    match folder {
        "" => name.into(),
        f if f.ends_with('/') => format!("{f}{name}"),
        f => format!("{f}/{name}"),
    }
}

fn walk(folder: &str, names: &[&str], list: &dyn Fn(&str) -> Option<Vec<String>>, kind: &dyn Fn(&str) -> Option<(bool, bool)>, found: &mut Vec<String>) {
    let Some((&name, rest)) = names.split_first() else {
        found.push(folder.into());
        return;
    };
    let inside = || list(if folder.is_empty() { "." } else { folder }).unwrap_or_default();
    // A path that is there: the end, or a folder to go on in.
    let reach = |path: String, found: &mut Vec<String>| match kind(&path) {
        Some(_) if rest.is_empty() => found.push(path),
        Some((true, _)) => walk(&path, rest, list, kind, found),
        _ => {}
    };
    if name == "**" {
        walk(folder, rest, list, kind, found);
        for n in inside().iter().filter(|n| !n.starts_with('.')) {
            let path = joined(folder, n);
            if kind(&path) == Some((true, false)) {
                walk(&path, names, list, kind, found);
            }
        }
    } else if !name.contains(['*', '?']) {
        reach(joined(folder, name), found);
    } else {
        for n in inside().iter().filter(|n| fits(name, n) && (!n.starts_with('.') || name.starts_with('.'))) {
            reach(joined(folder, n), found);
        }
    }
}

/// `name` fits `pattern`, whose `*` stands for any characters and `?` for one.
fn fits(pattern: &str, name: &str) -> bool {
    let (p, n): (Vec<char>, Vec<char>) = (pattern.chars().collect(), name.chars().collect());
    let (mut i, mut j, mut star, mut mark) = (0, 0, None, 0);
    while j < n.len() {
        if i < p.len() && (p[i] == '?' || p[i] == n[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == '*' {
            star = Some(i);
            mark = j;
            i += 1;
        } else if let Some(s) = star {
            i = s + 1;
            mark += 1;
            j = mark;
        } else {
            return false;
        }
    }
    p[i..].iter().all(|&c| c == '*')
}

/// `system.run`'s program: as written if it names a folder (`./tool`, `C:\tools\tool`), else the
/// first one of that name in the folders of `path` (`$PATH`). On Windows a name without an
/// extension gets `.exe`, and a `.bat` or `.cmd` is refused (failure 2, `Denied`): Windows would
/// run it through `cmd.exe`, which reads its arguments its own way. Failure 1 if it is nowhere.
pub fn find_program(name: &str, path: Option<&str>, windows: bool, is_file: &dyn Fn(&str) -> bool) -> Result<String, i64> {
    let slash: &[char] = if windows { &['/', '\\'] } else { &['/'] };
    let last = name.rsplit(slash).next().unwrap_or(name);
    let name = if windows && !last.contains('.') { format!("{name}.exe") } else { name.into() };
    let lower = name.to_ascii_lowercase();
    if windows && (lower.ends_with(".bat") || lower.ends_with(".cmd")) {
        return Err(2);
    }
    if name.contains(slash) {
        return if is_file(&name) { Ok(name) } else { Err(1) };
    }
    let folders = path.unwrap_or("").split(if windows { ';' } else { ':' }).filter(|f| !f.is_empty());
    folders.map(|f| format!("{}{}{name}", f.trim_end_matches(slash), if windows { '\\' } else { '/' })).find(|p| is_file(p)).ok_or(1)
}

/// The command line Windows gives a program (`CreateProcessW`), cut back into words by the
/// program the usual way: as Rust's own `std::process::Command` writes it, so that `kova run`
/// (which uses it) and a built program (runtime/windows.rs) give the same words.
#[allow(dead_code)] // by runtime/windows.rs only: `kova run` lets Rust write it
pub fn command_line(program: &str, args: &[&str]) -> String {
    let mut line = format!("\"{program}\"");
    for a in args {
        line.push(' ');
        let quote = a.is_empty() || a.contains([' ', '\t']);
        if quote {
            line.push('"');
        }
        let mut backslashes = 0;
        for c in a.chars() {
            if c == '\\' {
                backslashes += 1;
            } else {
                if c == '"' {
                    line.extend(core::iter::repeat_n('\\', backslashes + 1));
                }
                backslashes = 0;
            }
            line.push(c);
        }
        if quote {
            line.extend(core::iter::repeat_n('\\', backslashes));
            line.push('"');
        }
    }
    line
}

/// A program's exit status as `system.run` gives it: its code, or 128 + the signal that
/// stopped it (as shells say it). `status` is what `wait4` / `waitpid` wrote.
#[cfg_attr(windows, allow(dead_code))] // Windows gives the code itself
pub fn exit_code(status: i32) -> i64 {
    match status & 0x7f {
        0 => ((status >> 8) & 0xff) as i64,
        signal => 128 + signal as i64,
    }
}

/// `s.padded(width)`: `fill` (its first character, a space if it is empty) after `s` (before it if
/// `left`) up to `width` characters.
/// `None` past `LONGEST`.
pub fn padded(s: &str, width: i64, left: bool, fill: &str) -> Option<String> {
    let c = fill.chars().next().unwrap_or(' ');
    let missing = width.saturating_sub(s.chars().count() as i64);
    let filling = repeated(c.encode_utf8(&mut [0; 4]), missing)?;
    Some(if left { filling + s } else { String::from(s) + &filling })
}

/// The longest text `repeat` and `padded` make, in bytes: more fits in no computer's memory, and
/// asking for it stopped the program with Rust's own message instead of `Fault::TooLong`.
const LONGEST: i64 = if usize::BITS > 32 { 1 << 40 } else { 1 << 30 };

/// `s.repeat(n)`: nothing for `n` <= 0, `None` past `LONGEST`.
pub fn repeated(s: &str, n: i64) -> Option<String> {
    let n = if s.is_empty() { 0 } else { n.max(0) };
    // In `i64`: a page's `usize` has 32 bits.
    (s.len() as i64).checked_mul(n).filter(|&size| size <= LONGEST)?;
    Some(s.repeat(n as usize))
}
