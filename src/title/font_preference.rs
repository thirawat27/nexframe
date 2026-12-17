use skrifa::Tag;

#[derive(Debug)]
pub(crate) struct FontPreference {
    pub name: String,
    pub style: Option<String>,
    pub pt_size: f32,
}

impl Default for FontPreference {
    fn default() -> Self {
        Self {
            name: "sans-serif".into(),
            style: None,
            pt_size: 10.0,
        }
    }
}

impl FontPreference {
    /// The settings a variable font needs for this style.
    pub fn variations(&self) -> &'static [(Tag, f32)] {
        const BOLD: &[(Tag, f32)] = &[(Tag::new(b"wght"), 700.0)];
        match self.style.as_deref() {
            Some(style)
                if style
                    .split(' ')
                    .any(|word| word.eq_ignore_ascii_case("bold")) =>
            {
                BOLD
            }
            _ => &[],
        }
    }

    /// Parse config string like `Cantarell 12`, `Cantarell Bold 11`, `Noto Serif CJK HK Bold 12`.
    ///
    /// This is Pango's format: the name, then any words for the style, then the size.
    pub fn from_name_style_size(conf: &str) -> Option<Self> {
        let mut name: Vec<&str> = conf.split_whitespace().collect();
        let mut pt_size = 10.0;
        if name.len() > 1 && name.last().is_some_and(|word| is_size(word)) {
            pt_size = name.pop()?.parse().ok()?;
        }
        let mut style_start = name.len();
        while style_start > 1 && is_style(name[style_start - 1]) {
            style_start -= 1;
        }
        let style = name.split_off(style_start).join(" ");
        // Pango ends a name with a comma if its last word could be taken for a style.
        let name = name.join(" ").trim_end_matches(',').to_string();
        (!name.is_empty()).then(|| Self {
            name,
            style: (!style.is_empty()).then_some(style),
            pt_size,
        })
    }
}

/// Whether a word of a font name is one of Pango's for a slant, weight or width. Any other word,
/// such as the last one of `Noto Serif`, is part of the name.
fn is_style(word: &str) -> bool {
    const STYLES: &[&str] = &[
        "normal",
        "roman",
        "oblique",
        "italic",
        "thin",
        "ultralight",
        "extralight",
        "light",
        "semilight",
        "demilight",
        "book",
        "regular",
        "medium",
        "semibold",
        "demibold",
        "bold",
        "ultrabold",
        "extrabold",
        "heavy",
        "black",
        "ultracondensed",
        "extracondensed",
        "condensed",
        "semicondensed",
        "semiexpanded",
        "expanded",
        "extraexpanded",
        "ultraexpanded",
    ];
    let word = word.replace('-', "").to_ascii_lowercase();
    STYLES.contains(&word.as_str())
}

/// Whether the last word of a font name is its size in points, such as `12` or `10.5`.
fn is_size(word: &str) -> bool {
    !word.is_empty()
        && word.chars().all(|c| c.is_ascii_digit() || c == '.')
        && word.parse::<f32>().is_ok_and(|size| size > 0.0)
}

#[test]
fn pref_from_multi_name_variant_size() {
    let pref = FontPreference::from_name_style_size("Noto Serif CJK HK Bold 12").unwrap();
    assert_eq!(pref.name, "Noto Serif CJK HK");
    assert_eq!(pref.style, Some("Bold".into()));
    assert!((pref.pt_size - 12.0).abs() < f32::EPSILON);
}

#[test]
fn pref_from_name_variant_size() {
    let pref = FontPreference::from_name_style_size("Cantarell Bold 12").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, Some("Bold".into()));
    assert!((pref.pt_size - 12.0).abs() < f32::EPSILON);
}

/// GNOME Tweaks and `gsettings` accept sizes with a fraction.
#[test]
fn pref_from_name_style_fractional_size() {
    let pref = FontPreference::from_name_style_size("Cantarell Bold 10.5").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, Some("Bold".into()));
    assert!((pref.pt_size - 10.5).abs() < f32::EPSILON);

    let pref = FontPreference::from_name_style_size("Cantarell 11.5").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, None);
    assert!((pref.pt_size - 11.5).abs() < f32::EPSILON);
}

#[test]
fn pref_from_name_size() {
    let pref = FontPreference::from_name_style_size("Cantarell 12").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, None);
    assert!((pref.pt_size - 12.0).abs() < f32::EPSILON);
}

#[test]
fn pref_from_name() {
    let pref = FontPreference::from_name_style_size("Cantarell").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, None);
    assert!((pref.pt_size - 10.0).abs() < f32::EPSILON);
}
#[test]
fn pref_from_multi_name_style() {
    let pref = FontPreference::from_name_style_size("Foo Bar Baz Bold").unwrap();
    assert_eq!(pref.name, "Foo Bar Baz");
    assert_eq!(pref.style, Some("Bold".into()));
    assert!((pref.pt_size - 10.0).abs() < f32::EPSILON);
}

/// The last word of these is part of the name, not a style.
#[test]
fn pref_from_name_without_style() {
    for name in ["Noto Serif", "Ubuntu Sans", "Noto Sans Mono", "Arial Black"] {
        let conf = match name {
            // How Pango writes a name that ends like a style.
            "Arial Black" => "Arial Black, 11".into(),
            _ => format!("{name} 11"),
        };
        let pref = FontPreference::from_name_style_size(&conf).unwrap();
        assert_eq!(pref.name, name);
        assert_eq!(pref.style, None);
        assert!((pref.pt_size - 11.0).abs() < f32::EPSILON);
    }
}

#[test]
fn pref_from_name_with_several_style_words() {
    let pref = FontPreference::from_name_style_size("Noto Sans Bold Italic 12").unwrap();
    assert_eq!(pref.name, "Noto Sans");
    assert_eq!(pref.style, Some("Bold Italic".into()));
    assert_eq!(pref.variations().len(), 1);

    let pref = FontPreference::from_name_style_size("Cantarell Semi-Bold 12").unwrap();
    assert_eq!(pref.name, "Cantarell");
    assert_eq!(pref.style, Some("Semi-Bold".into()));
}
