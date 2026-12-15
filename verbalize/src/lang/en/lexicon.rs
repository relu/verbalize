//! English hand tables. Provenance per entry is in
//! `docs/rules/en.md`.

use crate::lang::units::{ExtraUnit, UnitTable};
use crate::lang::{Currency, Tables};

pub(super) const TABLES: Tables = Tables {
    ratio_triggers: &[
        "titer", "Titer", "titre", "ratio", "Ratio", "ANA", "dilution", "Dilution", "scale",
        "Scale", "odds", "Odds",
    ],
    blood_pressure: &["BP", "RR"],
    currencies: &[
        Currency {
            code: "USD",
            written: &["$", "US$", "USD", "dollar", "dollars"],
            gender: None,
            minor: ("cent", "cents", None),
        },
        Currency {
            code: "EUR",
            written: &["€", "EUR", "euro", "euros"],
            gender: None,
            minor: ("cent", "cents", None),
        },
        Currency {
            code: "GBP",
            written: &["£", "GBP", "pound", "pounds"],
            gender: None,
            minor: ("penny", "pence", None),
        },
        Currency {
            code: "CHF",
            written: &["CHF", "franc", "francs"],
            gender: None,
            minor: ("centime", "centimes", None),
        },
    ],
    fractions: &[
        (2, "half", "halves"),
        (3, "third", "thirds"),
        (4, "quarter", "quarters"),
        (5, "fifth", "fifths"),
        (6, "sixth", "sixths"),
        (7, "seventh", "sevenths"),
        (8, "eighth", "eighths"),
        (9, "ninth", "ninths"),
        (10, "tenth", "tenths"),
        (11, "eleventh", "elevenths"),
        (12, "twelfth", "twelfths"),
        (100, "hundredth", "hundredths"),
        (1000, "thousandth", "thousandths"),
    ],
    unicode_fractions: crate::lang::de::lexicon::UNICODE_FRACTIONS,
    compass: &[('N', "north"), ('E', "east"), ('S', "south"), ('W', "west")],
    roman_context: &[
        "Class",
        "Grade",
        "Type",
        "Stage",
        "NYHA",
        "Mallampati",
        "Billroth",
        "Phase",
        "Category",
        "Group",
        "Level",
        "Tier",
        "Part",
        "Chapter",
        "Act",
        "Section",
        "Generation",
        "Lead",
        "War",
        "Volume",
        "Book",
    ],
    plus: "plus",
    minus: "minus",
    decade_suffix: "s",
    point: "point",
    tld_words: &["at", "it", "me", "co"],
    electronic: &[
        ('@', "at"),
        ('.', "dot"),
        ('/', "slash"),
        (':', "colon"),
        ('?', "question mark"),
        ('=', "equals"),
        ('&', "and"),
        ('-', "dash"),
        ('_', "underscore"),
        ('#', "hash"),
        ('+', "plus"),
        ('~', "tilde"),
        ('%', "percent"),
    ],
};

pub(super) const UNIT_TABLE: UnitTable = UnitTable {
    aliases: &[
        ("l", "volume-liter"),
        ("ml", "volume-milliliter"),
        ("dl", "volume-deciliter"),
        // `cc` would otherwise compose as `c` + `c` ("centicenturies").
        ("cc", "volume-cubic-centimeter"),
        ("h", "duration-hour"),
        ("hrs", "duration-hour"),
        ("d", "duration-day"),
        ("s", "duration-second"),
        ("mins", "duration-minute"),
        ("mo", "duration-month"),
        ("y", "duration-year"),
        ("AU", "length-astronomical-unit"),
        ("°", "angle-degree"),
        ("°C", "temperature-celsius"),
        ("°F", "temperature-fahrenheit"),
        // Digital units (CLDR `digital-*`): `Bit`/`bit`, `KB`/`kB`, `Mbit`.
        ("Bit", "digital-bit"),
        ("Byte", "digital-byte"),
        ("KB", "digital-kilobyte"),
        ("kbit", "digital-kilobit"),
        ("Mbit", "digital-megabit"),
        ("Gbit", "digital-gigabit"),
        ("Tbit", "digital-terabit"),
    ],
    extra: &[
        ExtraUnit {
            symbol: "IU",
            one: "international unit",
            few: None,
            other: "international units",
            gender: None,
        },
        ExtraUnit {
            symbol: "IE",
            one: "international unit",
            few: None,
            other: "international units",
            gender: None,
        },
        ExtraUnit {
            symbol: "kU",
            one: "kilounit",
            few: None,
            other: "kilounits",
            gender: None,
        },
        ExtraUnit {
            symbol: "mU",
            one: "milliunit",
            few: None,
            other: "milliunits",
            gender: None,
        },
        ExtraUnit {
            symbol: "U",
            one: "unit",
            few: None,
            other: "units",
            gender: None,
        },
        ExtraUnit {
            symbol: "Gpt",
            one: "gigaparticle",
            few: None,
            other: "gigaparticles",
            gender: None,
        },
        ExtraUnit {
            symbol: "Tpt",
            one: "teraparticle",
            few: None,
            other: "teraparticles",
            gender: None,
        },
        ExtraUnit {
            symbol: "G",
            one: "giga",
            few: None,
            other: "giga",
            gender: None,
        },
        ExtraUnit {
            symbol: "mEq",
            one: "milliequivalent",
            few: None,
            other: "milliequivalents",
            gender: None,
        },
        ExtraUnit {
            symbol: "mosmol",
            one: "milliosmole",
            few: None,
            other: "milliosmoles",
            gender: None,
        },
        ExtraUnit {
            symbol: "kN",
            one: "kilonewton",
            few: None,
            other: "kilonewtons",
            gender: None,
        },
        ExtraUnit {
            symbol: "mSv",
            one: "millisievert",
            few: None,
            other: "millisieverts",
            gender: None,
        },
        ExtraUnit {
            symbol: "dB",
            one: "decibel",
            few: None,
            other: "decibels",
            gender: None,
        },
        // CLDR en calls the tonne a "metric ton"; the SI Brochure (9th ed.,
        // Table 8) names it "tonne", and en-GB CLDR agrees.
        ExtraUnit {
            symbol: "t",
            one: "tonne",
            few: None,
            other: "tonnes",
            gender: None,
        },
        ExtraUnit {
            symbol: "kt",
            one: "kilotonne",
            few: None,
            other: "kilotonnes",
            gender: None,
        },
        ExtraUnit {
            symbol: "Mt",
            one: "megatonne",
            few: None,
            other: "megatonnes",
            gender: None,
        },
        // CLDR has only `kWh` (kilowatt-hour); the other energy-hour symbols
        // are read as the unit name with a space.
        ExtraUnit {
            symbol: "Wh",
            one: "watt hour",
            few: None,
            other: "watt hours",
            gender: None,
        },
        ExtraUnit {
            symbol: "MWh",
            one: "megawatt hour",
            few: None,
            other: "megawatt hours",
            gender: None,
        },
        ExtraUnit {
            symbol: "GWh",
            one: "gigawatt hour",
            few: None,
            other: "gigawatt hours",
            gender: None,
        },
        ExtraUnit {
            symbol: "person-Sv",
            one: "person-sievert",
            few: None,
            other: "person-sieverts",
            gender: None,
        },
        ExtraUnit {
            symbol: "person-mSv",
            one: "person-millisievert",
            few: None,
            other: "person-millisieverts",
            gender: None,
        },
    ],
    prefer: &[("pt", "volume-pint"), ("°", "angle-degree")],
    // Single letters and English words that are also symbols.
    deny_bare: &[
        "s", "d", "N", "A", "J", "G", "c", "in", "a", "y", "mo", "my",
    ],
    per: "per",
    link: "",
    region_keep: &["temperature-kelvin"],
};

/// Bare `G` is giga only before `/l`, `/L`.
pub(super) const GIGA_CONTEXT: &[&str] = &["G/l", "G/L"];

/// Common English abbreviations, case-sensitive; inter-word spaces are
/// optional at match time.
pub(super) const ABBREVIATIONS: &[(&str, &str)] = &[
    ("e.g.", "for example"),
    ("i.e.", "that is"),
    ("etc.", "et cetera"),
    ("et al.", "and others"),
    ("cf.", "compare"),
    ("vs.", "versus"),
    ("approx.", "approximately"),
    ("a.k.a.", "also known as"),
    ("Dr.", "Doctor"),
    ("Mr.", "Mister"),
    ("Mrs.", "Missus"),
    ("Prof.", "Professor"),
    ("Sr.", "Senior"),
    ("Jr.", "Junior"),
    ("St.", "Street"),
    ("Mt.", "Mount"),
    ("Ave.", "Avenue"),
    ("Blvd.", "Boulevard"),
    ("Rd.", "Road"),
    ("No.", "Number"),
    ("no.", "number"),
    ("Inc.", "Incorporated"),
    ("Ltd.", "Limited"),
    ("Co.", "Company"),
    ("Corp.", "Corporation"),
    ("dept.", "department"),
    ("Dept.", "Department"),
    ("govt.", "government"),
    ("misc.", "miscellaneous"),
    ("max.", "maximum"),
    ("min.", "minimum"),
    ("fig.", "figure"),
    ("Fig.", "Figure"),
    ("p.", "page"),
    ("pp.", "pages"),
    ("vol.", "volume"),
    ("ch.", "chapter"),
    ("ed.", "edition"),
    ("est.", "established"),
    ("Sept.", "September"),
];

/// "St." is "Saint" before a capitalised name and "Street" otherwise.
pub(super) const SAINT: &str = "Saint";

/// Plain-digit formulas read letter by letter: written `CO2`, spoken
/// "C O two" (the glued-digit rendering would give "CO two"). `(formula,
/// element letters spelled apart, count)`.
pub(super) const SPELLED_FORMULAS: &[(&str, &str, u32)] = &[
    ("CO2", "C O", 2),
    ("NO2", "N O", 2),
    ("SO2", "S O", 2),
    ("SO3", "S O", 3),
    ("CH4", "C H", 4),
    ("NH3", "N H", 3),
];

/// Words after `a`/`an`/`this`/`that`/`each`/`every` and a measure that
/// are not the noun the measure modifies: prepositions, conjunctions,
/// auxiliaries, pronouns and common adverbs (`a 5 kg of flour`, `a 5 m is`).
pub(super) const NOT_A_NOUN: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "been", "but", "by", "can", "could", "did", "do",
    "does", "for", "from", "had", "has", "have", "he", "i", "if", "in", "into", "is", "it", "its",
    "may", "might", "must", "not", "of", "on", "or", "per", "she", "should", "so", "than", "that",
    "the", "then", "there", "they", "to", "up", "was", "we", "were", "when", "which", "while",
    "who", "will", "with", "would", "you", "away", "ago", "apart", "later", "earlier", "before",
    "after", "above", "below", "off", "out", "over", "under", "north", "south", "east", "west",
];

/// Determiners that take one countable noun, so a measure after them is
/// never a plural count.
pub(super) const SINGULAR_DETERMINERS: &[&str] = &["a", "an", "this", "that", "each", "every"];
