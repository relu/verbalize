//! Golden fixtures and property tests.
//!
//! `tests/fixtures/<lang>/<class>.tsv`: `input<TAB>expected`, `#` comments.
//! A `# region: EnGb` directive line switches `Options::region` for the
//! lines that follow (`# region: default` switches back). One test per
//! language; every failing line is reported with input, expected and actual.

use std::cell::{Cell, RefCell};
use std::fs;
use std::panic;
use std::path::{Path, PathBuf};
use std::sync::Once;

use verbalize::token::Span;
use verbalize::{Language, Normalizer, Options, Region};

fn fixture_dir(language: Language) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(language.code())
}

fn fixture_files(language: Language) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(fixture_dir(language))
        .expect("fixture directory")
        .map(|entry| entry.expect("dir entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "tsv"))
        .collect();
    files.sort();
    files
}

struct Case {
    line: usize,
    region: Option<Region>,
    input: String,
    expected: String,
}

fn region(name: &str) -> Option<Region> {
    Some(match name {
        "default" => return None,
        "DeDe" => Region::DeDe,
        "DeAt" => Region::DeAt,
        "DeCh" => Region::DeCh,
        "EnUs" => Region::EnUs,
        "EnGb" => Region::EnGb,
        "RoRo" => Region::RoRo,
        other => panic!("unknown region directive {other:?}"),
    })
}

fn cases(path: &Path) -> Vec<Case> {
    let text = fs::read_to_string(path).expect("fixture file");
    let mut current = None;
    let mut cases = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if let Some(name) = line.strip_prefix("# region:") {
            current = region(name.trim());
            continue;
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (input, expected) = line
            .split_once('\t')
            .unwrap_or_else(|| panic!("{}:{}: no tab", path.display(), i + 1));
        cases.push(Case {
            line: i + 1,
            region: current,
            input: input.to_string(),
            expected: expected.to_string(),
        });
    }
    cases
}

/// Normalizers by region, built once: construction compiles every regex.
struct Normalizers {
    language: Language,
    built: std::collections::HashMap<Option<Region>, Normalizer>,
}

impl Normalizers {
    fn new(language: Language) -> Self {
        Normalizers {
            language,
            built: std::collections::HashMap::new(),
        }
    }

    fn get(&mut self, region: Option<Region>) -> &Normalizer {
        let language = self.language;
        self.built.entry(region).or_insert_with(|| {
            Normalizer::with_options(
                language,
                Options {
                    region,
                    ..Options::default()
                },
            )
        })
    }
}

fn run_fixtures(language: Language) {
    let mut normalizers = Normalizers::new(language);
    let mut report = String::new();
    let mut total = 0;
    let mut failed = 0;
    for file in fixture_files(language) {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let mut file_failed = 0;
        let cases = cases(&file);
        for case in &cases {
            total += 1;
            let actual = normalizers.get(case.region).normalize(&case.input);
            if actual != case.expected {
                file_failed += 1;
                report.push_str(&format!(
                    "{name}:{}\n  input:    {:?}\n  expected: {:?}\n  actual:   {actual:?}\n",
                    case.line, case.input, case.expected
                ));
            }
        }
        failed += file_failed;
        eprintln!(
            "{}/{name}: {}/{} pass",
            language.code(),
            cases.len() - file_failed,
            cases.len()
        );
    }
    assert!(
        failed == 0,
        "{failed} of {total} {} fixture lines failed:\n{report}",
        language.code()
    );
}

#[test]
fn de_fixtures() {
    run_fixtures(Language::De);
}

#[test]
fn en_fixtures() {
    run_fixtures(Language::En);
}

#[test]
fn ro_fixtures() {
    run_fixtures(Language::Ro);
}

thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
    static PANIC_SITE: RefCell<String> = const { RefCell::new(String::new()) };
}

static QUIET_HOOK: Once = Once::new();

/// Runs `f`, turning a panic into its message and source location. The
/// process-wide hook is wrapped once and stays quiet only for threads inside
/// this function, so many caught panics neither flood the output nor mute the
/// hook for other tests.
fn catch_quietly<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    QUIET_HOOK.call_once(|| {
        // Wrapping once keeps the previous hook for threads outside `catch_quietly`.
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if QUIET.get() {
                let site = info
                    .location()
                    .map_or_else(String::new, |l| format!("{}:{}", l.file(), l.line()));
                PANIC_SITE.with_borrow_mut(|s| *s = site);
            } else {
                previous(info);
            }
        }));
    });
    QUIET.set(true);
    let result = panic::catch_unwind(panic::AssertUnwindSafe(f));
    QUIET.set(false);
    result.map_err(|payload| {
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        format!("{message} at {}", PANIC_SITE.with_borrow(String::clone))
    })
}

/// The output contains no ASCII digit, a second pass is a no-op, and every
/// span has a clean shape. Panics are reported as failures so one bad input
/// does not hide the rest.
fn check_properties(normalizer: &Normalizer, input: &str) -> Result<(), String> {
    let run = || -> Result<(), String> {
        let once = normalizer.normalize(input);
        if once.bytes().any(|b| b.is_ascii_digit()) {
            return Err(format!("digits left: {input:?} -> {once:?}"));
        }
        let twice = normalizer.normalize(&once);
        if twice != once {
            return Err(format!(
                "not idempotent: {input:?} -> {once:?} -> {twice:?}"
            ));
        }
        check_spans(input, &normalizer.annotate(input)).map_err(|e| format!("{e}: {input:?}"))
    };
    catch_quietly(run).unwrap_or_else(|panic| Err(format!("panicked ({panic}) on: {input:?}")))
}

fn properties_over_fixture_inputs(language: Language) {
    let mut normalizers = Normalizers::new(language);
    let failures: Vec<String> = fixture_files(language)
        .iter()
        .flat_map(|f| cases(f))
        .filter_map(|case| check_properties(normalizers.get(case.region), &case.input).err())
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn de_properties_over_fixture_inputs() {
    properties_over_fixture_inputs(Language::De);
}

#[test]
fn en_properties_over_fixture_inputs() {
    properties_over_fixture_inputs(Language::En);
}

#[test]
fn ro_properties_over_fixture_inputs() {
    properties_over_fixture_inputs(Language::Ro);
}

/// Contexts a fixture input is embedded in: (name, prefix, suffix). The fillers
/// `qq` and `zzq` are pronounceable nonsense that is no abbreviation, unit,
/// month, numeral, roman numeral or counted noun in de, en or ro, so any
/// difference they cause comes from how the recogniser treats its
/// surroundings. A comma or period is followed by a word, not by the end of the
/// text, so the number is not "at the end of the input". The word after a
/// period is capitalised: it starts a sentence, as the period says.
///
/// Romanian reads any non-function word after a cardinal of 20 or more as the
/// counted noun ("21 de zzq"), so an unknown word on the same line legitimately
/// changes the reading; its same-line suffix is the conjunction `dar`, which
/// the language never takes for a noun. A line break ends the counted-noun
/// relationship, so the `lines` wrapper keeps `zzq` in every language.
fn wrappers(language: Language) -> [(&'static str, &'static str, &'static str); 5] {
    let word_suffix = if language == Language::Ro {
        " dar"
    } else {
        " zzq"
    };
    [
        ("words", "qq ", word_suffix),
        ("lines", "qq\n", "\nzzq"),
        ("parens", "(", ")"),
        ("comma", "", ", zzq"),
        ("period", "", ". Zzq"),
    ]
}

/// Whether `wrapper` makes a different input rather than embedding the same
/// one: "X.." and "X,," are not "X. Zzq", and in de and ro a period after a
/// dotted number (`2.3` + `.`) is the closing dot of a date, which the date
/// reading consumes.
fn wrapper_applies(language: Language, wrapper: &str, input: &str) -> bool {
    match wrapper {
        "comma" => !input.ends_with(','),
        "period" => {
            let dotted_number = input
                .rsplit(|c: char| !c.is_ascii_digit() && c != '.')
                .next()
                .is_some_and(|run| {
                    run.contains('.') && run.ends_with(|c: char| c.is_ascii_digit())
                });
            !input.ends_with('.') && !(language != Language::En && dotted_number)
        }
        _ => true,
    }
}

/// Embedding a fixture input in text must change nothing outside it: the
/// output keeps the prefix and suffix byte for byte, equals
/// `prefix + expected + suffix`, and the spans are clean tokens.
fn context_invariance(language: Language) {
    let mut normalizers = Normalizers::new(language);
    for (name, prefix, suffix) in wrappers(language) {
        let filler = format!("{prefix}{suffix}");
        assert_eq!(
            normalizers.get(None).normalize(&filler),
            filler,
            "wrapper {name:?} filler is not neutral in {}",
            language.code()
        );
    }
    let mut report = String::new();
    let mut total = 0;
    let mut failed = 0;
    for file in fixture_files(language) {
        let file_name = file.file_name().unwrap().to_string_lossy().into_owned();
        for case in cases(&file) {
            let normalizer = normalizers.get(case.region);
            for (wrapper, prefix, suffix) in wrappers(language) {
                if !wrapper_applies(language, wrapper, &case.input) {
                    continue;
                }
                total += 1;
                let wrapped = format!("{prefix}{}{suffix}", case.input);
                // The dot of Romanian `min.` belongs to the abbreviation, so a
                // sentence period right after `min` is absorbed into it.
                let absorbed =
                    language == Language::Ro && wrapper == "period" && case.input.ends_with(" min");
                let kept_suffix = if absorbed { &suffix[1..] } else { suffix };
                let expected = format!("{prefix}{}{kept_suffix}", case.expected);
                let outcome = catch_quietly(|| {
                    (
                        normalizer.normalize(&wrapped),
                        normalizer.annotate(&wrapped),
                    )
                });
                let mut broken = Vec::new();
                let actual = match outcome {
                    Err(panic) => {
                        broken.push(format!("panic: {panic}"));
                        String::new()
                    }
                    Ok((actual, spans)) => {
                        if !actual.starts_with(prefix) || !actual.ends_with(kept_suffix) {
                            broken.push("wrapper not preserved".to_string());
                        }
                        if actual != expected {
                            broken.push("differs from prefix+expected+suffix".to_string());
                        }
                        if let Err(e) = check_spans(&wrapped, &spans) {
                            broken.push(e);
                        }
                        actual
                    }
                };
                if broken.is_empty() {
                    continue;
                }
                failed += 1;
                report.push_str(&format!(
                    "{}/{file_name}:{} [{wrapper}] {}\n  input:    {wrapped:?}\n  expected: {expected:?}\n  actual:   {actual:?}\n",
                    language.code(),
                    case.line,
                    broken.join("; ")
                ));
            }
        }
    }
    assert!(
        failed == 0,
        "{failed} of {total} {} wrapped fixture cases failed:\n{report}",
        language.code()
    );
}

#[test]
fn de_context_invariance() {
    context_invariance(Language::De);
}

#[test]
fn en_context_invariance() {
    context_invariance(Language::En);
}

#[test]
fn ro_context_invariance() {
    context_invariance(Language::Ro);
}

/// Every head, gap, tail combination of number shapes with the spaces and
/// invisible characters of pasted text: where the crashes and glued words
/// live, and too rare in random strings to hit reliably.
fn properties_over_space_shapes(language: Language) {
    const HEADS: &[&str] = &["270°", "2°", "1-0-1", "5", "§", "1,5 × 10³", "5 mg", "2x"];
    const GAPS: &[&str] = &[
        " ", "\u{a0}", "\u{202f}", "\u{2009}", "\u{200b}", "\u{2011}", "\u{ad}", "\n", "\u{2028}",
        "\u{85}",
    ];
    const TAILS: &[&str] = &["Nord", "EUR", "mg", "foo", "x", "kg", ""];
    let normalizer = Normalizer::new(language);
    let failures: Vec<String> = HEADS
        .iter()
        .flat_map(|h| {
            GAPS.iter()
                .flat_map(move |g| TAILS.iter().map(move |t| format!("{h}{g}{t}")))
        })
        .filter_map(|input| check_properties(&normalizer, &input).err())
        .collect();
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn de_properties_over_space_shapes() {
    properties_over_space_shapes(Language::De);
}

#[test]
fn en_properties_over_space_shapes() {
    properties_over_space_shapes(Language::En);
}

#[test]
fn ro_properties_over_space_shapes() {
    properties_over_space_shapes(Language::Ro);
}

/// xorshift64*: deterministic random digit-rich strings without a dev-dependency.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[(self.next() % items.len() as u64) as usize]
    }
}

/// Digit-bearing shapes, separators, units and the noise of text pasted from
/// documents, as pieces of random inputs.
const COMMON_PIECES: &[&str] = &[
    "0",
    "1",
    "2",
    "5",
    "9",
    "10",
    "19",
    "30",
    "99",
    "100",
    "1990",
    "2024",
    "12345",
    "007",
    " ",
    " ",
    " ",
    ".",
    ",",
    ":",
    "/",
    "-",
    "–",
    "+",
    "%",
    "°",
    "°C",
    "€",
    "$",
    "mg",
    "km",
    "m²",
    "x",
    "×",
    "e",
    "^",
    "½",
    "§",
    "II",
    "(",
    ")",
    "\n",
    "a",
    "B",
    "Ω",
    "µ",
    "⁻¹",
    "²",
    "₂",
    "H",
    "O",
    "IE",
    "'",
    "″",
    "N",
    "±",
    "√",
    "≥",
    "=",
    "1,5",
    "3,14",
    "0,5",
    "1.5",
    "3.14",
    "0.5",
    "mmHg",
    "min",
    "l",
    "L",
    // Text pasted from Word/PDF: non-ASCII spaces, non-breaking and soft hyphens, true minus,
    // zero-width space, typographic quotes, ellipsis, CRLF and tab.
    "\u{a0}",
    "\u{202f}",
    "\u{2009}",
    "\u{2011}",
    "\u{2212}",
    "\u{ad}",
    "\u{200b}",
    "\u{201c}",
    "\u{201d}",
    "\u{2019}",
    "\u{201e}",
    "…",
    "\r\n",
    "\t",
    // Heads and tails that meet those spaces in the shapes that have crashed or glued words.
    "270°",
    "2°",
    "1-0-1",
    "20 mg",
    "Nord",
    "EUR",
    "foo",
    "1,5 × 10³",
    "(§)",
    // A subscript count too large for any integer type.
    "H₅₀₀₀₀₀₀₀₀₀O",
];

fn properties_over_random_strings(language: Language, pieces: &[&str]) {
    let mut all: Vec<&str> = COMMON_PIECES.to_vec();
    all.extend_from_slice(pieces);
    let normalizer = Normalizer::new(language);
    let mut rng = XorShift(0x9e37_79b9_7f4a_7c15);
    let mut failures = Vec::new();
    for _ in 0..2000 {
        let length = 1 + (rng.next() % 12) as usize;
        let input: String = (0..length).map(|_| rng.pick(&all)).collect();
        if let Err(e) = check_properties(&normalizer, &input) {
            failures.push(e);
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures, first 20:\n{}",
        failures.len(),
        failures
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn de_properties_over_random_digit_strings() {
    properties_over_random_strings(
        Language::De,
        &[
            "Uhr", "am", "der", "Klasse", "Platz", "Liter", "Monat", "November", "Tel.", "z. B.",
            "RR", "Kalium", "Titer", "Std.",
        ],
    );
}

#[test]
fn en_properties_over_random_digit_strings() {
    properties_over_random_strings(
        Language::En,
        &[
            "pm", "am", "a.m.", "the", "Grade", "November", "Nov.", "St.", "e.g.", "BP", "titer",
            "hrs", "st", "nd", "th", "1st", "s",
        ],
    );
}

#[test]
fn ro_properties_over_random_digit_strings() {
    properties_over_random_strings(
        Language::Ro,
        &[
            "ora",
            "de",
            "lei",
            "ore",
            "ani",
            "noiembrie",
            "ian.",
            "str.",
            "nr.",
            "TA",
            "titru",
            "al",
            "a",
            "-lea",
            "-a",
            "II-lea",
            "x",
            "mp",
        ],
    );
}

/// Scalar values from ranges likely to break naive UTF-8/byte assumptions:
/// combining marks, right-to-left scripts, CJK, emoji, the zero-width
/// joiner, and fully arbitrary code points. `char::from_u32` already
/// rejects surrogate halves and out-of-range values, so a rejection just
/// retries.
fn random_unicode_char(rng: &mut XorShift) -> char {
    loop {
        let code = match rng.next() % 7 {
            0 => 0x0300 + (rng.next() as u32 % 0x70), // combining marks
            1 => 0x0590 + (rng.next() as u32 % 0x70), // Hebrew block
            2 => 0x0600 + (rng.next() as u32 % 0x100), // Arabic block
            3 => 0x4E00 + (rng.next() as u32 % 0x5200), // CJK unified ideographs
            4 => 0x1F300 + (rng.next() as u32 % 0x800), // emoji/pictographs
            5 => 0x200D,                              // zero-width joiner
            _ => rng.next() as u32 % 0x11_0000,       // any scalar value
        };
        if let Some(c) = char::from_u32(code) {
            return c;
        }
    }
}

/// A piece shaped to probe near-miss separator/nesting/digit-run handling:
/// bare separator runs, deeply nested brackets, and digit runs long enough
/// to exceed any RBNF rule and fall back to digit-by-digit spelling
/// (`spell::digits`).
fn random_pathological_piece(rng: &mut XorShift) -> String {
    match rng.next() % 4 {
        0 => rng
            .pick(&[".", ":", "/", "-"])
            .repeat(1 + (rng.next() % 24) as usize),
        1 => {
            let depth = 1 + (rng.next() % 12) as usize;
            let mut s = String::new();
            for _ in 0..depth {
                s.push_str(rng.pick(&["(", "[", "{"]));
            }
            for _ in 0..depth {
                s.push_str(rng.pick(&[")", "]", "}"]));
            }
            s
        }
        2 => rng
            .pick(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"])
            .repeat(200 + (rng.next() % 400) as usize),
        _ => random_unicode_char(rng).to_string(),
    }
}

/// One piece of an adversarial input: common shapes, raw Unicode noise, or
/// a pathological near-miss shape, in roughly equal measure.
fn random_wide_piece(rng: &mut XorShift) -> String {
    match rng.next() % 4 {
        0 => COMMON_PIECES[(rng.next() % COMMON_PIECES.len() as u64) as usize].to_string(),
        1 => random_unicode_char(rng).to_string(),
        2 => random_pathological_piece(rng),
        _ => random_unicode_char(rng).to_string(),
    }
}

/// Every span is in-bounds, sorted, non-overlapping, cut on a UTF-8 char
/// boundary (so a caller slicing `input` by span range never panics), and
/// shaped like a token: no leading or trailing whitespace of any kind and no
/// line break inside. Whitespace and line breaks around a token belong to the
/// surrounding text, which a caller must be able to keep byte for byte.
fn check_spans(input: &str, spans: &[Span]) -> Result<(), String> {
    let mut prev_end = 0usize;
    for span in spans {
        if span.range.start < prev_end {
            return Err(format!("span {:?} overlaps or is out of order", span.range));
        }
        if span.range.start > span.range.end {
            return Err(format!("span {:?} has start after end", span.range));
        }
        if span.range.end > input.len() {
            return Err(format!(
                "span {:?} exceeds input length {}",
                span.range,
                input.len()
            ));
        }
        if !input.is_char_boundary(span.range.start) || !input.is_char_boundary(span.range.end) {
            return Err(format!(
                "span {:?} does not fall on a char boundary",
                span.range
            ));
        }
        let text = &input[span.range.clone()];
        if text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace) {
            return Err(format!(
                "span {:?} {text:?} starts or ends with whitespace",
                span.range
            ));
        }
        if text.contains(['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}']) {
            return Err(format!(
                "span {:?} {text:?} contains a line break",
                span.range
            ));
        }
        prev_end = span.range.end;
    }
    Ok(())
}

/// `normalize` and `annotate` must never panic, on any input whatsoever,
/// every span `annotate` returns must be a valid slice of the input, and
/// a second pass must be a no-op (`Normalizer::normalize`; the documented
/// URL exception is not reachable from random pieces). Narrower than
/// `check_properties` only in dropping "no digit left behind": arbitrary
/// Unicode noise carrying no digits to begin with trivially satisfies that
/// one and adds nothing.
///
/// Panics go through `catch_quietly`, so their location is reported.
fn panic_safety_over_arbitrary_unicode(language: Language, seed: u64) {
    let normalizer = Normalizer::new(language);
    let mut rng = XorShift(seed);
    let mut failures = Vec::new();

    for i in 0..300 {
        let piece_count = if i % 40 == 0 {
            // Occasionally build a multi-KB input: catches quadratic
            // blowup or scale-only panics the short cases miss.
            500 + (rng.next() % 500) as usize
        } else {
            1 + (rng.next() % 16) as usize
        };
        let input: String = (0..piece_count)
            .map(|_| random_wide_piece(&mut rng))
            .collect();

        match catch_quietly(|| normalizer.normalize(&input)) {
            Err(panic) => failures.push(format!("normalize panicked ({panic}) on: {input:?}")),
            Ok(once) => match catch_quietly(|| normalizer.normalize(&once)) {
                Err(panic) => failures.push(format!(
                    "normalize(normalize(t)) panicked ({panic}) on: {input:?}"
                )),
                Ok(twice) if twice != once => failures.push(format!(
                    "not idempotent: {input:?} -> {once:?} -> {twice:?}"
                )),
                Ok(_) => {}
            },
        }
        match catch_quietly(|| normalizer.annotate(&input)) {
            Err(panic) => failures.push(format!("annotate panicked ({panic}) on: {input:?}")),
            Ok(spans) => {
                if let Err(e) = check_spans(&input, &spans) {
                    failures.push(format!("{e}: {input:?}"));
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} failures, first 5:\n{}",
        failures.len(),
        failures
            .iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn de_panic_safety_over_arbitrary_unicode() {
    panic_safety_over_arbitrary_unicode(Language::De, 0xC0FF_EE00_1234_5678);
}

#[test]
fn en_panic_safety_over_arbitrary_unicode() {
    panic_safety_over_arbitrary_unicode(Language::En, 0xC0FF_EE00_1234_9ABC);
}

#[test]
fn ro_panic_safety_over_arbitrary_unicode() {
    panic_safety_over_arbitrary_unicode(Language::Ro, 0xC0FF_EE00_1234_DEF0);
}

#[test]
fn lexicon_replaces_untouched_shorthand_only() {
    let options = Options {
        lexicon: vec![
            ("RR".into(), "Blutdruck".into()),
            ("SpO2".into(), "Sauerstoffsättigung".into()),
            ("HF".into(), "Herzfrequenz".into()),
            ("AF".into(), "Atemfrequenz".into()),
            ("BMI".into(), "B M I".into()),
            ("GFR".into(), "G F R".into()),
        ],
        ..Options::default()
    };
    let normalizer = Normalizer::with_options(Language::De, options);
    assert_eq!(
        normalizer.normalize("RR 120/80 mmHg"),
        "Blutdruck einhundertzwanzig zu achtzig Millimeter Quecksilbersäule"
    );
    assert_eq!(
        normalizer.normalize("SpO2 92 %, HF 110/min, AF 24/min."),
        "Sauerstoffsättigung zweiundneunzig Prozent, Herzfrequenz einhundertzehn pro Minute, Atemfrequenz vierundzwanzig pro Minute."
    );
    assert_eq!(
        normalizer.normalize("BMI 31 kg/m²"),
        "B M I einunddreißig Kilogramm pro Quadratmeter"
    );
    // Word-bounded and case-sensitive: no replacement inside a word or in another case.
    assert_eq!(normalizer.normalize("HFrEF, rr, GFRs"), "HFrEF, rr, GFRs");
    // Never over a digit span: the ratio keeps its own reading.
    assert_eq!(
        normalizer.normalize("RR 120/80"),
        "Blutdruck einhundertzwanzig zu achtzig"
    );
    let without = Normalizer::new(Language::De);
    assert_eq!(
        without.normalize("RR 120/80"),
        "RR einhundertzwanzig zu achtzig"
    );
}

#[test]
fn abbreviations_can_be_left_alone() {
    let options = Options {
        expand_abbreviations: false,
        ..Options::default()
    };
    let de = Normalizer::with_options(Language::De, options.clone());
    assert_eq!(de.normalize("z. B. 5 km"), "z. B. fünf Kilometer");
    let en = Normalizer::with_options(Language::En, options);
    assert_eq!(en.normalize("e.g. 5 km"), "e.g. five kilometers");
}

/// A line break ends an abbreviation: `z.⏎B.` is two lines, and no span may
/// cross it. Every abbreviation fixture with a space is re-read with line
/// breaks in place of its spaces (the spaced lexicon keys are among them).
fn abbreviations_stop_at_line_breaks(language: Language) {
    let mut normalizers = Normalizers::new(language);
    let mut report = String::new();
    let mut tested = 0;
    for case in cases(&fixture_dir(language).join("abbreviation.tsv")) {
        if !case.input.contains(' ') {
            continue;
        }
        tested += 1;
        let broken = case.input.replace(' ', "\n");
        let spans = normalizers.get(case.region).annotate(&broken);
        if let Err(e) = check_spans(&broken, &spans) {
            report.push_str(&format!("{broken:?}: {e}\n"));
        }
    }
    assert!(
        tested > 0,
        "no spaced abbreviation fixture in {}",
        language.code()
    );
    assert!(
        report.is_empty(),
        "{} spans cross a line break:\n{report}",
        language.code()
    );
}

#[test]
fn de_abbreviations_stop_at_line_breaks() {
    abbreviations_stop_at_line_breaks(Language::De);
}

#[test]
fn en_abbreviations_stop_at_line_breaks() {
    abbreviations_stop_at_line_breaks(Language::En);
}

#[test]
fn ro_abbreviations_stop_at_line_breaks() {
    abbreviations_stop_at_line_breaks(Language::Ro);
}

/// en-GB differs from en-US in numbers only by an inserted "and": removing
/// every " and " from the British reading of a bare integer gives the
/// American one, and the American one never contains "and".
#[test]
fn en_gb_cardinals_are_en_us_plus_and() {
    let us = Normalizer::new(Language::En);
    let gb = Normalizer::with_options(
        Language::En,
        Options {
            region: Some(Region::EnGb),
            ..Options::default()
        },
    );
    let mut rng = XorShift(0x9e37_79b9_7f4a_7c15);
    let mut numbers: Vec<u64> = (0..=1_200).collect();
    for _ in 0..20_000 {
        numbers.push(rng.next() % 1_000_000_000_000);
    }
    for n in numbers {
        // Grouped, so the reading is a cardinal and never a year.
        let written = {
            let digits = n.to_string();
            let mut out = String::new();
            for (i, c) in digits.chars().enumerate() {
                if i > 0 && (digits.len() - i) % 3 == 0 {
                    out.push(',');
                }
                out.push(c);
            }
            out
        };
        let (a, b) = (us.normalize(&written), gb.normalize(&written));
        assert!(!a.contains(" and "), "{written}: en-US reads {a:?}");
        assert_eq!(b.replace(" and ", " "), a, "{written}: en-GB reads {b:?}");
    }
}
