//! The config text of `spec/settings.md` sections 3 and 4: the `.yml` form and the `.env` form.
//!
//! One generic parser serves both forms. It knows no field: it finds each key in the tables of
//! `settings.rs`, so a task that adds a setting adds one table entry. No memory is allocated.

#![expect(
    clippy::indexing_slicing,
    reason = "numeric code: the indexes are in range by the length checks of the caller"
)]
use crate::exact::fraction;
use crate::settings::{Entry, NUMBERS, SET_FIELDS, Settings};
use crate::uncertain::Measured;
use core::fmt;

/// The prefix of the names of the environment variables of this library.
const ENV_PREFIX: &str = "RICEMATH_AGN_";
/// The section name of this library in a config file.
const SECTION: &str = "agn";
/// The longest key (in bytes) that the `.env` form accepts.
const ENV_KEY_MAX: usize = 96;

/// The kind of an error of the config text.
///
/// ```
/// use ricemath_agn::ConfigErrorKind;
/// assert_eq!(ConfigErrorKind::BadNumber, ConfigErrorKind::BadNumber);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigErrorKind {
    /// A key that is not a setting of this library.
    UnknownKey,
    /// A set name that is not a named set of the field.
    UnknownSet,
    /// A value that is not a finite number.
    BadNumber,
    /// A value outside its range.
    OutOfRange,
    /// A negative standard deviation.
    NegativeStdDev,
    /// Text that is not in the accepted form.
    BadSyntax,
    /// A block that is nested too deep.
    TooDeep,
    /// A key that occurs two times.
    DuplicateKey,
    /// The section of this library occurs two times.
    DuplicateSection,
    /// Correct YAML that is outside the accepted subset (a list, an anchor).
    NotSupported,
}

/// An error of the config text, with the line and the byte range that is wrong.
///
/// ```
/// use ricemath_agn::Settings;
/// let mut s = Settings::DEFAULT;
/// let e = s.apply_yaml("agn:\n  nope: 1\n").unwrap_err();
/// assert_eq!((e.line, e.start, e.end), (2, 7, 11));
/// assert_eq!(e.to_string(), "line 2: unknown key");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// What is wrong.
    pub kind: ConfigErrorKind,
    /// The line number (the first line is 1; 0 for a call of `set`).
    pub line: u32,
    /// The start of the wrong key or value, in bytes from the start of the text.
    pub start: u32,
    /// The end of the wrong key or value, in bytes from the start of the text.
    pub end: u32,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self.kind {
            ConfigErrorKind::UnknownKey => "unknown key",
            ConfigErrorKind::UnknownSet => "unknown set name",
            ConfigErrorKind::BadNumber => "the value is not a finite number",
            ConfigErrorKind::OutOfRange => "the value is outside its range",
            ConfigErrorKind::NegativeStdDev => "the standard deviation is negative",
            ConfigErrorKind::BadSyntax => "bad syntax",
            ConfigErrorKind::TooDeep => "the block is nested too deep",
            ConfigErrorKind::DuplicateKey => "the key occurs two times",
            ConfigErrorKind::DuplicateSection => "the section occurs two times",
            ConfigErrorKind::NotSupported => "this YAML form is not supported",
        };
        write!(f, "line {}: {text}", self.line)
    }
}

#[cfg(feature = "std")]
impl core::error::Error for ConfigError {}

/// One `key: value` of the text, with its place.
struct Item<'a> {
    line: u32,
    field: &'a str,
    coef: &'a str,
    sd: bool,
    value: &'a str,
    ks: u32,
    ke: u32,
    vs: u32,
    ve: u32,
}

#[derive(Clone, Copy)]
enum Source<'a> {
    Yaml(&'a str),
    Env(&'a str),
    Var(&'a str, &'a str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Check,
    Select,
    Value,
    StdDev,
}

type Callback<'c> = &'c mut dyn FnMut(&Item<'_>) -> Result<bool, ConfigError>;

fn pos(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The byte offset of `sub` in `text` (`sub` must be a part of `text`).
fn off(text: &str, sub: &str) -> usize {
    (sub.as_ptr() as usize).saturating_sub(text.as_ptr() as usize)
}

fn fail(kind: ConfigErrorKind, line: u32, start: usize, end: usize) -> ConfigError {
    ConfigError {
        kind,
        line,
        start: pos(start),
        end: pos(end),
    }
}

/// Splits a key into `(field, coefficient, is_std_dev)`.
fn split_key(key: &str) -> (&str, &str, bool) {
    let (base, sd) = match key.strip_suffix("_sd") {
        Some(b) => (b, true),
        None => (key, false),
    };
    match base.split_once('.') {
        Some((f, c)) => (f, c, sd),
        None => (base, "", sd),
    }
}

/// Removes a comment (`#` at the start or after a space, outside quotes) and trailing blanks.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut quote = 0u8;
    let mut end = bytes.len();
    for (i, &b) in bytes.iter().enumerate() {
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'"' || b == b'\'' {
            quote = b;
        } else if b == b'#' && (i == 0 || bytes[i - 1] == b' ') {
            end = i;
            break;
        }
    }
    line[..end].trim_end_matches([' ', '\t'])
}

/// A value without its quotes; `None` when a quote is not closed.
fn unquote(value: &str) -> Option<&str> {
    let b = value.as_bytes();
    match b.first() {
        Some(q @ (b'"' | b'\'')) => {
            if b.len() >= 2 && b[b.len() - 1] == *q {
                Some(&value[1..value.len() - 1])
            } else {
                None
            }
        }
        _ => Some(value),
    }
}

/// The value of a fraction text `p/q`: an optional sign, digits, `/`, digits (`spec/exact.md`
/// section 4). `None` when the text has another form or `exact::fraction` refuses it.
fn parse_fraction(text: &str) -> Option<f64> {
    let (neg, body) = match text.as_bytes().first()? {
        b'-' => (true, &text[1..]),
        b'+' => (false, &text[1..]),
        _ => (false, text),
    };
    let (p, q) = body.split_once('/')?;
    let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
    if !(digits(p) && digits(q)) {
        return None;
    }
    let num = i64::try_from(p.parse::<u64>().ok()?).ok()?;
    let den = i64::try_from(q.parse::<u64>().ok()?).ok()?;
    fraction(if neg { -num } else { num }, den)
}

/// A finite number of config text, for the two forms: a fraction `p/q`, or a decimal or scientific
/// number (not `inf` or `nan`). Each other text with a `/` is not a number.
fn parse_number(text: &str) -> Option<f64> {
    if text.contains('/') {
        return parse_fraction(text);
    }
    let v: f64 = text.parse().ok()?;
    v.is_finite().then_some(v)
}

/// Text of the form of a fraction (it has a `/`, and only digits, signs, `.`, `/` and spaces).
/// The `.yml` form lets it pass as a value, so that the number rule gives `BadNumber`.
fn fraction_like(text: &str) -> bool {
    text.contains('/')
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'/' | b' '))
}

struct Kv<'a> {
    key: &'a str,
    value: &'a str,
}

/// `key: value` of a content part; the value can be empty.
fn split_kv(content: &str) -> Option<Kv<'_>> {
    let i = content.find(':')?;
    let rest = &content[i + 1..];
    if !(rest.is_empty() || rest.starts_with(' ')) {
        return None;
    }
    let key = &content[..i];
    if key.is_empty() || key.contains([' ', '\'', '"']) {
        return None;
    }
    Some(Kv {
        key,
        value: rest.trim_start_matches(' '),
    })
}

#[expect(
    clippy::too_many_lines,
    clippy::if_not_else,
    reason = "numeric code: the form of the formula"
)]
fn yaml_items(text: &str, f: Callback<'_>) -> Result<(), ConfigError> {
    let mut seen_content = false;
    let mut seen_section = false;
    let mut in_section = false;
    let mut base: Option<usize> = None;
    let mut child: Option<usize> = None;
    let mut parent: &str = "";
    // A key of the second level with an empty value: (line, start, end, indent).
    let mut pending: Option<(u32, usize, usize, usize)> = None;
    for (n, raw) in text.split('\n').enumerate() {
        let line_no = pos(n + 1);
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let body = strip_comment(line);
        let indent = body.len() - body.trim_start_matches(' ').len();
        let content = &body[indent..];
        if content.is_empty() {
            continue;
        }
        let cs = off(text, content);
        let ce = cs + content.len();
        if content == "---" && indent == 0 && !seen_content {
            seen_content = true;
            continue;
        }
        seen_content = true;
        if content == "---" && indent == 0 {
            return Err(fail(ConfigErrorKind::BadSyntax, line_no, cs, ce));
        }
        if let Some((l, s, e, p)) = pending.take() {
            if indent > p {
                return Err(fail(ConfigErrorKind::TooDeep, line_no, cs, ce));
            }
            return Err(fail(ConfigErrorKind::BadSyntax, l, s, e));
        }
        if indent == 0 && !content.starts_with('\t') {
            in_section = false;
            parent = "";
            base = None;
            child = None;
            let Some(kv) = split_kv(content) else {
                continue;
            };
            if kv.key != SECTION {
                continue;
            }
            let (ks, ke) = (cs, cs + kv.key.len());
            if seen_section {
                return Err(fail(ConfigErrorKind::DuplicateSection, line_no, ks, ke));
            }
            seen_section = true;
            in_section = true;
            if !kv.value.is_empty() {
                let kind = if kv.value.starts_with(['{', '[']) {
                    ConfigErrorKind::NotSupported
                } else {
                    ConfigErrorKind::BadSyntax
                };
                let vs = off(text, kv.value);
                return Err(fail(kind, line_no, vs, vs + kv.value.len()));
            }
            continue;
        }
        if !in_section {
            continue;
        }
        if content.starts_with('\t') {
            return Err(fail(ConfigErrorKind::BadSyntax, line_no, cs, cs + 1));
        }
        if content == "-" || content.starts_with("- ") {
            return Err(fail(ConfigErrorKind::NotSupported, line_no, cs, ce));
        }
        let Some(kv) = split_kv(content) else {
            return Err(fail(ConfigErrorKind::BadSyntax, line_no, cs, ce));
        };
        let ks = cs;
        let ke = cs + kv.key.len();
        let level_one = indent == *base.get_or_insert(indent);
        if !level_one {
            if indent < base.unwrap_or(0) || parent.is_empty() {
                return Err(fail(ConfigErrorKind::BadSyntax, line_no, cs, ce));
            }
            let ci = *child.get_or_insert(indent);
            if indent > ci {
                return Err(fail(ConfigErrorKind::TooDeep, line_no, cs, ce));
            }
            if indent < ci {
                return Err(fail(ConfigErrorKind::BadSyntax, line_no, cs, ce));
            }
        } else {
            parent = "";
            child = None;
        }
        if kv.value.is_empty() {
            if level_one {
                parent = kv.key;
            } else {
                pending = Some((line_no, ks, ke, indent));
            }
            continue;
        }
        if kv
            .value
            .starts_with(['[', '{', '&', '*', '!', '|', '>', '%', '@', '`'])
        {
            let vs = off(text, kv.value);
            return Err(fail(
                ConfigErrorKind::NotSupported,
                line_no,
                vs,
                vs + kv.value.len(),
            ));
        }
        let Some(inner) = unquote(kv.value) else {
            let vs = off(text, kv.value);
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                vs,
                vs + kv.value.len(),
            ));
        };
        let quoted = inner.len() != kv.value.len();
        let vs = off(text, inner);
        let word_ok = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '+' | '-');
        if !quoted && !inner.chars().all(word_ok) && !fraction_like(inner) {
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                vs,
                vs + inner.len(),
            ));
        }
        let (field, coef, sd) = if level_one {
            split_key(kv.key)
        } else {
            let (b, sd) = match kv.key.strip_suffix("_sd") {
                Some(b) => (b, true),
                None => (kv.key, false),
            };
            (parent, if b == "set" && !sd { "" } else { b }, sd)
        };
        let item = Item {
            line: line_no,
            field,
            coef,
            sd,
            value: inner,
            ks: pos(ks),
            ke: pos(ke),
            vs: pos(vs),
            ve: pos(vs + inner.len()),
        };
        if f(&item)? {
            return Ok(());
        }
    }
    if let Some((l, s, e, _)) = pending {
        return Err(fail(ConfigErrorKind::BadSyntax, l, s, e));
    }
    Ok(())
}

/// The key of an environment name: lower case, with `__` as `.`.
fn env_key<'b>(name: &str, buf: &'b mut [u8; ENV_KEY_MAX]) -> Option<&'b str> {
    let src = name.as_bytes();
    if !name.is_ascii() {
        return None;
    }
    let (mut i, mut n) = (0, 0);
    while i < src.len() {
        if n >= ENV_KEY_MAX {
            return None;
        }
        if src[i] == b'_' && src.get(i + 1) == Some(&b'_') {
            buf[n] = b'.';
            i += 2;
        } else {
            buf[n] = src[i].to_ascii_lowercase();
            i += 1;
        }
        n += 1;
    }
    core::str::from_utf8(&buf[..n]).ok()
}

fn env_items(text: &str, f: Callback<'_>) -> Result<(), ConfigError> {
    for (n, raw) in text.split('\n').enumerate() {
        let line_no = pos(n + 1);
        let mut t = raw.strip_suffix('\r').unwrap_or(raw).trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(rest) = t.strip_prefix("export ") {
            t = rest.trim_start();
        }
        let Some(after) = t.strip_prefix(ENV_PREFIX) else {
            continue;
        };
        let ts = off(text, t);
        let Some(eq) = after.find('=') else {
            return Err(fail(ConfigErrorKind::BadSyntax, line_no, ts, ts + t.len()));
        };
        let name = &after[..eq];
        let ns = off(text, name);
        let raw_value = after[eq + 1..].trim();
        let Some(value) = unquote(raw_value) else {
            let vs = off(text, raw_value);
            return Err(fail(
                ConfigErrorKind::BadSyntax,
                line_no,
                vs,
                vs + raw_value.len(),
            ));
        };
        let mut buf = [0u8; ENV_KEY_MAX];
        let Some(key) = env_key(name, &mut buf) else {
            return Err(fail(
                ConfigErrorKind::UnknownKey,
                line_no,
                ns,
                ns + name.len(),
            ));
        };
        let (field, coef, sd) = split_key(key);
        let vs = off(text, value);
        let item = Item {
            line: line_no,
            field,
            coef,
            sd,
            value,
            ks: pos(ns),
            ke: pos(ns + name.len()),
            vs: pos(vs),
            ve: pos(vs + value.len()),
        };
        if f(&item)? {
            return Ok(());
        }
    }
    Ok(())
}

fn items(source: Source<'_>, f: Callback<'_>) -> Result<(), ConfigError> {
    match source {
        Source::Yaml(text) => yaml_items(text, f),
        Source::Env(text) => env_items(text, f),
        Source::Var(name, value) => {
            let mut buf = [0u8; ENV_KEY_MAX];
            let Some(key) = name
                .strip_prefix(ENV_PREFIX)
                .and_then(|n| env_key(n, &mut buf))
            else {
                return Err(fail(ConfigErrorKind::UnknownKey, 0, 0, name.len()));
            };
            let (field, coef, sd) = split_key(key);
            let item = Item {
                line: 0,
                field,
                coef,
                sd,
                value,
                ks: 0,
                ke: pos(name.len()),
                vs: 0,
                ve: pos(value.len()),
            };
            f(&item).map(|_| ())
        }
    }
}

fn find_entry(field: &str, coef: &str) -> Option<&'static Entry> {
    if coef.is_empty() {
        NUMBERS.iter().find(|e| e.name == field)
    } else {
        SET_FIELDS
            .iter()
            .find(|f| f.name == field)?
            .entries
            .iter()
            .find(|e| e.name == coef)
    }
}

/// Checks one item and, in the phase that fits it, applies it.
fn apply_item(s: &mut Settings, it: &Item<'_>, phase: Phase) -> Result<(), ConfigError> {
    let at = |kind, a: u32, b: u32| ConfigError {
        kind,
        line: it.line,
        start: a,
        end: b,
    };
    if it.coef.is_empty() && !it.sd {
        if let Some(f) = SET_FIELDS.iter().find(|f| f.name == it.field) {
            if !(f.named)(it.value) {
                return Err(at(ConfigErrorKind::UnknownSet, it.vs, it.ve));
            }
            if phase == Phase::Select {
                (f.select)(s, it.value);
            }
            return Ok(());
        }
    }
    let entry =
        find_entry(it.field, it.coef).ok_or(at(ConfigErrorKind::UnknownKey, it.ks, it.ke))?;
    let v = parse_number(it.value).ok_or(at(ConfigErrorKind::BadNumber, it.vs, it.ve))?;
    if it.sd {
        if v < 0.0 {
            return Err(at(ConfigErrorKind::NegativeStdDev, it.vs, it.ve));
        }
        if phase == Phase::StdDev {
            let m = (entry.get)(s);
            let Ok(updated) = Measured::new(m.value(), v) else {
                return Err(at(ConfigErrorKind::NegativeStdDev, it.vs, it.ve));
            };
            (entry.set)(s, updated);
        }
    } else {
        if !entry.in_range(v) {
            return Err(at(ConfigErrorKind::OutOfRange, it.vs, it.ve));
        }
        if phase == Phase::Value {
            (entry.set)(s, Measured::exact(v));
        }
    }
    Ok(())
}

fn same_key(a: &Item<'_>, b: &Item<'_>) -> bool {
    a.field == b.field && a.coef == b.coef && a.sd == b.sd
}

/// Checks the whole text, then applies it in three passes (sets, values, standard deviations).
fn run(target: &mut Settings, source: Source<'_>) -> Result<usize, ConfigError> {
    let mut count = 0usize;
    let mut scratch = *target;
    items(source, &mut |it| {
        if let Source::Yaml(_) = source {
            let mut index = 0usize;
            let mut dup = false;
            items(source, &mut |earlier| {
                if index == count {
                    return Ok(true);
                }
                index += 1;
                if same_key(earlier, it) {
                    dup = true;
                    return Ok(true);
                }
                Ok(false)
            })?;
            if dup {
                return Err(ConfigError {
                    kind: ConfigErrorKind::DuplicateKey,
                    line: it.line,
                    start: it.ks,
                    end: it.ke,
                });
            }
        }
        apply_item(&mut scratch, it, Phase::Check)?;
        count += 1;
        Ok(false)
    })?;
    let mut work = *target;
    for phase in [Phase::Select, Phase::Value, Phase::StdDev] {
        items(source, &mut |it| {
            apply_item(&mut work, it, phase).map(|()| false)
        })?;
    }
    work.validate()?;
    *target = work;
    Ok(count)
}

impl Settings {
    /// Applies the text of a `.yml` file (section `agn`). Gives the number of `key: value` lines that
    /// it applied. Nothing changes when it returns an error.
    ///
    /// # Errors
    /// A [`ConfigError`] with the kind, the line and the byte range.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// let mut s = Settings::DEFAULT;
    /// let n = s.apply_yaml("agn:\n  constants.speed_of_light: 3e8\n").unwrap();
    /// assert_eq!(n, 1);
    /// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 3e8);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::apply_yaml`.
    /// - No published source: definition.
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        run(self, Source::Yaml(text))
    }

    /// Applies the text of a `.env` file (names that start with `RICEMATH_AGN_`).
    ///
    /// # Errors
    /// A [`ConfigError`] with the kind, the line and the byte range.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// let mut s = Settings::DEFAULT;
    /// s.apply_env_text("RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n").unwrap();
    /// assert_eq!(s.get("constants.speed_of_light").unwrap().value(), 3e8);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::apply_env_text`.
    /// - No published source: definition.
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        run(self, Source::Env(text))
    }

    /// Applies one environment variable. Gives `false` when the name is not for this library.
    ///
    /// # Errors
    /// A [`ConfigError`] (line 0) for a bad key or value.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// let mut s = Settings::DEFAULT;
    /// assert!(!s.apply_env_var("PATH", "/usr/bin").unwrap());
    /// assert!(s.apply_env_var("RICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT", "3e8").unwrap());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::apply_env_var`.
    /// - No published source: definition.
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        if !name.starts_with(ENV_PREFIX) {
            return Ok(false);
        }
        run(self, Source::Var(name, value)).map(|_| true)
    }

    /// The defaults, then `apply_yaml`.
    ///
    /// # Errors
    /// A [`ConfigError`] as for `apply_yaml`.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// let s = Settings::from_yaml("agn:\n  constants.parsec: 3e16\n").unwrap();
    /// assert_eq!(s.constants.parsec.value(), 3e16);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::from_yaml`.
    /// - No published source: definition.
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }

    /// The full settings as config text (section `agn`). `from_yaml` of this text gives equal
    /// settings, when the key of each set is a named set.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// let text = Settings::DEFAULT.yaml().to_string();
    /// assert_eq!(Settings::from_yaml(&text).unwrap(), Settings::DEFAULT);
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::yaml`.
    /// - No published source: definition.
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display + '_ {
        YamlText(self)
    }

    /// FNV-1a (64 bit) of the bytes of `yaml()`. It identifies a set of settings; it is not a
    /// security hash.
    ///
    /// ```
    /// use ricemath_agn::Settings;
    /// assert_eq!(Settings::DEFAULT.fingerprint(), Settings::DEFAULT.fingerprint());
    /// ```
    ///
    /// # References
    ///
    /// Method: `docs/methods/config.md#Settings::fingerprint`.
    /// - No published source: definition.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        struct Fnv(u64);
        impl fmt::Write for Fnv {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for b in s.bytes() {
                    self.0 ^= u64::from(b);
                    self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
                }
                Ok(())
            }
        }
        let mut hash = Fnv(0xcbf2_9ce4_8422_2325);
        // Writing into `Fnv` never fails.
        let _ = fmt::write(&mut hash, format_args!("{}", self.yaml()));
        hash.0
    }
}

struct YamlText<'a>(&'a Settings);

/// The largest denominator that `yaml()` writes (`spec/exact.md` section 4 rule 5).
const WRITE_Q_MAX: i64 = 100_000;

/// A buffer for the shortest text of a number (no memory is allocated).
struct Digits {
    buf: [u8; 48],
    len: usize,
}

impl fmt::Write for Digits {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        self.buf
            .get_mut(self.len..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// The number of significant digits of the shortest text of `v` (`v` is finite).
fn significant_digits(v: f64) -> usize {
    let mut d = Digits {
        buf: [0; 48],
        len: 0,
    };
    if fmt::write(&mut d, format_args!("{v:e}")).is_err() {
        return usize::MAX;
    }
    d.buf[..d.len]
        .iter()
        .take_while(|&&b| b != b'e')
        .filter(|b| b.is_ascii_digit())
        .count()
}

/// `(p, q)` with the smallest `q` that gives `v` back, for a value that `yaml()` writes as a fraction.
#[expect(clippy::float_cmp, reason = "numeric code: the form of the formula")]
fn written_fraction(v: f64) -> Option<(i64, i64)> {
    if !v.is_finite() || v == libm::trunc(v) || significant_digits(v) <= 15 {
        return None;
    }
    for q in 1..=WRITE_Q_MAX {
        #[expect(
            clippy::cast_precision_loss,
            clippy::cast_possible_truncation,
            reason = "numeric code: the form of the formula"
        )]
        let p = libm::round(v * q as f64) as i64;
        if fraction(p, q).is_some_and(|x| x.to_bits() == v.to_bits()) {
            return Some((p, q));
        }
    }
    None
}

#[expect(
    clippy::many_single_char_names,
    reason = "numeric code: the form of the formula"
)]
fn write_entry(f: &mut fmt::Formatter<'_>, indent: &str, e: &Entry, s: &Settings) -> fmt::Result {
    let m = (e.get)(s);
    write!(f, "{indent}{}: ", e.name)?;
    match (m.std_dev() == 0.0)
        .then(|| written_fraction(m.value()))
        .flatten()
    {
        Some((p, q)) => write!(f, "{p}/{q}")?,
        None => write!(f, "{}", m.value())?,
    }
    writeln!(f, "  # {}", e.cite)?;
    if m.std_dev() != 0.0 {
        writeln!(f, "{indent}{}_sd: {}  # {}", e.name, m.std_dev(), e.cite)?;
    }
    Ok(())
}

impl fmt::Display for YamlText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{SECTION}:")?;
        for e in &NUMBERS {
            write_entry(f, "  ", e, self.0)?;
        }
        for field in &SET_FIELDS {
            writeln!(f, "  {}:", field.name)?;
            let key = (field.selected)(self.0);
            if (field.named)(key) {
                writeln!(f, "    set: {key}  # named set")?;
            }
            for e in field.entries {
                write_entry(f, "    ", e, self.0)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn written_fraction_rules() {
        assert_eq!(written_fraction(1.0 / 3.0), Some((1, 3)));
        assert_eq!(written_fraction(743.0 / 336.0), Some((743, 336)));
        assert_eq!(written_fraction(0.1), None);
        assert_eq!(written_fraction(6.91), None);
        assert_eq!(written_fraction(-0.2), None);
        assert_eq!(written_fraction(2.0), None);
        assert_eq!(written_fraction(f64::NAN), None);
        assert_eq!(written_fraction(-1.0 / 3.0), Some((-1, 3)));
    }

    #[test]
    fn number_text_forms() {
        assert_eq!(parse_number("-1/5"), Some(-0.2));
        assert_eq!(parse_number("+1/5"), Some(0.2));
        for bad in [
            "1/0", "1/-3", "1.5/2", "1/2/3", "1 / 3", "/3", "1/", "1e3/2", "-/3",
        ] {
            assert_eq!(parse_number(bad), None, "{bad}");
        }
        assert_eq!(parse_number("1e3"), Some(1000.0));
        assert_eq!(parse_number("inf"), None);
    }
}
