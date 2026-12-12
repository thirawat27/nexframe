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
            Some(style) if style.eq_ignore_ascii_case("bold") => BOLD,
            _ => &[],
        }
    }

    /// Parse config string like `Cantarell 12`, `Cantarell Bold 11`, `Noto Serif CJK HK Bold 12`.
    pub fn from_name_style_size(conf: &str) -> Option<Self> {
        // assume last is size, 2nd last is style and the rest is name.
        match conf.rsplit_once(' ') {
            Some((head, tail)) if is_size(tail) => {
                let pt_size: f32 = tail.parse().unwrap_or(10.0);
                match head.rsplit_once(' ') {
                    Some((name, style)) if !name.is_empty() => Some(Self {
                        name: name.into(),
                        style: Some(style.into()),
                        pt_size,
                    }),
                    None if !head.is_empty() => Some(Self {
                        name: head.into(),
                        style: None,
                        pt_size,
                    }),
                    _ => None,
                }
            }
            Some((head, tail)) if !head.is_empty() => Some(Self {
                name: head.into(),
                style: Some(tail.into()),
                pt_size: 10.0,
            }),
            None if !conf.is_empty() => Some(Self {
                name: conf.into(),
                style: None,
                pt_size: 10.0,
            }),
            _ => None,
        }
    }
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
