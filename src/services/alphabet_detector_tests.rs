// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::services::alphabet_detector::*;

#[test]
fn test_path_contains_alphabet_keyword() {
    assert!(path_contains_alphabet_keyword(
        "D:/Embroidery/Alphabets/Vintage"
    ));
    assert!(path_contains_alphabet_keyword(
        "D:\\Embroidery\\My Fonts\\Cursive"
    ));
    assert!(path_contains_alphabet_keyword("Monograms/Fancy_3in"));
    assert!(path_contains_alphabet_keyword("Designs/Initials_Pack"));
    assert!(path_contains_alphabet_keyword("Collection/Alphabet_1"));
    assert!(!path_contains_alphabet_keyword(
        "D:/Embroidery/Animals/Bears"
    ));
    assert!(!path_contains_alphabet_keyword(
        "D:/Embroidery/Christmas/Tree"
    ));
}

#[test]
fn test_is_punctuation_token() {
    assert!(is_punctuation_token("!"));
    assert!(is_punctuation_token("?"));
    assert!(is_punctuation_token("&"));
    assert!(is_punctuation_token("comma"));
    assert!(is_punctuation_token("period"));
    assert!(is_punctuation_token("ampersand"));
    assert!(is_punctuation_token("exclamation"));
    assert!(is_punctuation_token("question"));
    assert!(is_punctuation_token("hyphen"));
    assert!(!is_punctuation_token("Upper"));
    assert!(!is_punctuation_token("A"));
    assert!(!is_punctuation_token("9"));
}

#[test]
fn test_extract_size_key() {
    assert_eq!(
        extract_size_key("Font_1in_Upper_A.pes"),
        Some("1in".to_string())
    );
    assert_eq!(
        extract_size_key("Font_2inch_Upper_A.pes"),
        Some("2inch".to_string())
    );
    assert_eq!(
        extract_size_key("Font_25mm_Upper_A.pes"),
        Some("25mm".to_string())
    );
    assert_eq!(
        extract_size_key("Font_4x4_Upper_A.pes"),
        Some("4x4".to_string())
    );
    assert_eq!(
        extract_size_key("Peas And Carrots Stitched 3 Inch.pes"),
        Some("3inch".to_string())
    );
    assert_eq!(
        extract_size_key("Apple And Orange Stitched 2_5 Inch.pes"),
        Some("2.5inch".to_string())
    );
    assert_eq!(
        extract_size_key("Rose 100 mm.dst"),
        Some("100mm".to_string())
    );
    assert_eq!(
        extract_size_key("Banner 4 x 4.pes"),
        Some("4x4".to_string())
    );
    assert_eq!(extract_size_key("Font_Upper_A.pes"), None);
}

#[test]
fn test_classify_glyph_name() {
    // Upper A
    assert_eq!(classify_glyph_name("Upper_A.pes"), GlyphCategory::UpperA);
    assert_eq!(classify_glyph_name("UpperA.pes"), GlyphCategory::UpperA);
    assert_eq!(classify_glyph_name("Caps_A.pes"), GlyphCategory::UpperA);
    assert_eq!(classify_glyph_name("Font_UC_A.pes"), GlyphCategory::UpperA);
    assert_eq!(classify_glyph_name("A.pes"), GlyphCategory::UpperA);

    // Lower a
    assert_eq!(classify_glyph_name("Lower_a.pes"), GlyphCategory::LowerA);
    assert_eq!(classify_glyph_name("Lowera.pes"), GlyphCategory::LowerA);
    assert_eq!(classify_glyph_name("Font_LC_a.pes"), GlyphCategory::LowerA);
    assert_eq!(classify_glyph_name("a.pes"), GlyphCategory::LowerA);

    // Other Upper
    assert_eq!(
        classify_glyph_name("Upper_B.pes"),
        GlyphCategory::OtherUpperLetter('B')
    );
    assert_eq!(
        classify_glyph_name("Upper_Z.pes"),
        GlyphCategory::OtherUpperLetter('Z')
    );
    assert_eq!(
        classify_glyph_name("B.pes"),
        GlyphCategory::OtherUpperLetter('B')
    );

    // Other Lower
    assert_eq!(
        classify_glyph_name("Lower_b.pes"),
        GlyphCategory::OtherLowerLetter('b')
    );
    assert_eq!(
        classify_glyph_name("Lower_z.pes"),
        GlyphCategory::OtherLowerLetter('z')
    );
    assert_eq!(
        classify_glyph_name("b.pes"),
        GlyphCategory::OtherLowerLetter('b')
    );

    // Digit 9
    assert_eq!(classify_glyph_name("Number_9.pes"), GlyphCategory::Digit9);
    assert_eq!(classify_glyph_name("9.pes"), GlyphCategory::Digit9);

    // Other Digits
    assert_eq!(
        classify_glyph_name("Number_0.pes"),
        GlyphCategory::OtherDigit('0')
    );
    assert_eq!(
        classify_glyph_name("Number_5.pes"),
        GlyphCategory::OtherDigit('5')
    );
    assert_eq!(classify_glyph_name("0.pes"), GlyphCategory::OtherDigit('0'));

    // Punctuation and symbols
    assert_eq!(
        classify_glyph_name("comma.pes"),
        GlyphCategory::PunctuationOrSymbol
    );
    assert_eq!(
        classify_glyph_name("Font_exclamation.pes"),
        GlyphCategory::PunctuationOrSymbol
    );
    assert_eq!(
        classify_glyph_name("!.pes"),
        GlyphCategory::PunctuationOrSymbol
    );
    assert_eq!(
        classify_glyph_name("?.pes"),
        GlyphCategory::PunctuationOrSymbol
    );
    assert_eq!(
        classify_glyph_name("&.pes"),
        GlyphCategory::PunctuationOrSymbol
    );

    // Non-glyph
    assert_eq!(
        classify_glyph_name("Instructions.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(classify_glyph_name("Cover.pes"), GlyphCategory::NonGlyph);
}

#[test]
fn test_analyze_alphabet_folder_partitions_correctly() {
    let files = vec![
        "Upper_A.pes".to_string(),
        "Upper_B.pes".to_string(),
        "Upper_C.pes".to_string(),
        "Lower_a.pes".to_string(),
        "Lower_b.pes".to_string(),
        "9.pes".to_string(),
        "8.pes".to_string(),
        "comma.pes".to_string(),
        "exclamation.pes".to_string(),
        "Cover.pes".to_string(),
    ];

    let result = analyze_alphabet_folder("C:/Designs/Vintage_Alphabet", &files, false, None);

    assert!(result.is_alphabet);
    // Samples must include: Upper A, Lower a, 9, comma, exclamation
    assert!(result.sample_files.contains(&"Upper_A.pes".to_string()));
    assert!(result.sample_files.contains(&"Lower_a.pes".to_string()));
    assert!(result.sample_files.contains(&"9.pes".to_string()));
    assert!(result.sample_files.contains(&"comma.pes".to_string()));
    assert!(result.sample_files.contains(&"exclamation.pes".to_string()));

    // Compressible must include: Upper B, Upper C, Lower b, 8
    assert!(result
        .compressible_files
        .contains(&"Upper_B.pes".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Upper_C.pes".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Lower_b.pes".to_string()));
    assert!(result.compressible_files.contains(&"8.pes".to_string()));

    // Non-glyph must include Cover.pes
    assert!(result.other_files.contains(&"Cover.pes".to_string()));
}

#[test]
fn test_analyze_alphabet_folder_multi_size_keeps_samples_for_each_size() {
    let files = vec![
        "Font_1in_Upper_A.pes".to_string(),
        "Font_1in_Upper_B.pes".to_string(),
        "Font_1in_Lower_a.pes".to_string(),
        "Font_1in_9.pes".to_string(),
        "Font_1in_comma.pes".to_string(),
        "Font_2in_Upper_A.pes".to_string(),
        "Font_2in_Upper_B.pes".to_string(),
        "Font_2in_Lower_a.pes".to_string(),
        "Font_2in_9.pes".to_string(),
        "Font_2in_comma.pes".to_string(),
    ];

    let result = analyze_alphabet_folder(
        "C:/Designs/Fancy_Font",
        &files,
        true, // has .bx
        None,
    );

    assert!(result.is_alphabet);
    // Both 1in and 2in samples must be present
    assert!(result
        .sample_files
        .contains(&"Font_1in_Upper_A.pes".to_string()));
    assert!(result
        .sample_files
        .contains(&"Font_1in_Lower_a.pes".to_string()));
    assert!(result.sample_files.contains(&"Font_1in_9.pes".to_string()));
    assert!(result
        .sample_files
        .contains(&"Font_1in_comma.pes".to_string()));

    assert!(result
        .sample_files
        .contains(&"Font_2in_Upper_A.pes".to_string()));
    assert!(result
        .sample_files
        .contains(&"Font_2in_Lower_a.pes".to_string()));
    assert!(result.sample_files.contains(&"Font_2in_9.pes".to_string()));
    assert!(result
        .sample_files
        .contains(&"Font_2in_comma.pes".to_string()));

    // Compressible contains Upper B for both sizes
    assert!(result
        .compressible_files
        .contains(&"Font_1in_Upper_B.pes".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Font_2in_Upper_B.pes".to_string()));
}

#[test]
fn test_non_alphabet_folder_keeps_all_files() {
    let files = vec![
        "TeddyBear.pes".to_string(),
        "TeddyBearWithBalloon.pes".to_string(),
        "TeddyBearSleeping.pes".to_string(),
    ];

    let result = analyze_alphabet_folder("C:/Designs/TeddyBears", &files, false, None);

    assert!(!result.is_alphabet);
    assert_eq!(result.sample_files.len(), 3);
    assert_eq!(result.compressible_files.len(), 0);
}

#[test]
fn test_classify_glyph_name_with_dimensions_returns_non_glyph() {
    assert_eq!(
        classify_glyph_name("Peas And Carrots Stitched 3 Inch.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Peas And Carrots Stitched 2_5 Inch.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Apple And Orange Stitched 5_5 Inch.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Chicken And Waffles Stitched 4 Inch.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Give Peas a Chance Stitched 5 Inch.jef"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("06 Carrots Applique 6x10 Hoop.jef"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Christmas Tree 2.pes"),
        GlyphCategory::NonGlyph
    );
}

#[test]
fn test_font_set_with_separated_size_units_classified_correctly() {
    assert_eq!(
        classify_glyph_name("Upper A 3 Inch.pes"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Lower a 3 Inch.pes"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Number 9 3 Inch.pes"),
        GlyphCategory::Digit9
    );
    assert_eq!(
        classify_glyph_name("Number 0 3 Inch.pes"),
        GlyphCategory::OtherDigit('0')
    );
}

#[test]
fn test_multi_size_design_set_not_detected_as_alphabet() {
    let files = vec![
        "Peas And Carrots Stitched 2_5 Inch.pes".to_string(),
        "Peas And Carrots Stitched 3 Inch.pes".to_string(),
        "Peas And Carrots Stitched 3_5 Inch.pes".to_string(),
        "Peas And Carrots Stitched 4 Inch.pes".to_string(),
        "Peas And Carrots Stitched 4_5 Inch.pes".to_string(),
        "Peas And Carrots Stitched 5 Inch.pes".to_string(),
        "Peas And Carrots Stitched 5_5 Inch.pes".to_string(),
        "Apple And Orange Stitched 2_5 Inch.pes".to_string(),
        "Apple And Orange Stitched 3 Inch.pes".to_string(),
        "Apple And Orange Stitched 3_5 Inch.pes".to_string(),
        "Apple And Orange Stitched 4 Inch.pes".to_string(),
        "Apple And Orange Stitched 4_5 Inch.pes".to_string(),
        "Apple And Orange Stitched 5 Inch.pes".to_string(),
        "Apple And Orange Stitched 5_5 Inch.pes".to_string(),
        "Chicken And Waffles Stitched 2_5 Inch.pes".to_string(),
        "Chicken And Waffles Stitched 3 Inch.pes".to_string(),
    ];

    let result = analyze_alphabet_folder(
        "H:/New Embroidery Designs/Embroidery Super Deal/PerfectFoodPairsPES/PES",
        &files,
        false,
        None,
    );

    assert!(!result.is_alphabet);
    assert_eq!(result.sample_files.len(), 16);
    assert_eq!(result.compressible_files.len(), 0);
}

fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{}_{}", prefix, now));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_find_companion_zip_in_dir() {
    let tmp = unique_temp_dir("companion_zip_test");
    let font_dir = tmp.join("VintageFont");
    std::fs::create_dir_all(&font_dir).unwrap();

    // 1. Matching stem zip should be found
    let zip_path = font_dir.join("VintageFont.zip");
    std::fs::write(&zip_path, b"dummy zip").unwrap();
    assert_eq!(find_companion_zip_in_dir(&font_dir), Some(zip_path.clone()));

    // 2. Directory with multiple unrelated design archives should NOT match as companion zip
    let pes_dir = tmp.join("PES");
    std::fs::create_dir_all(&pes_dir).unwrap();
    std::fs::write(pes_dir.join("AppleAndOrange.zip"), b"dummy").unwrap();
    std::fs::write(pes_dir.join("PeasAndCarrots.zip"), b"dummy").unwrap();
    assert_eq!(find_companion_zip_in_dir(&pes_dir), None);
}

#[test]
fn test_classify_glyph_name_anders_font_and_multi_word_fonts() {
    // Anders Font letters and numbers
    assert_eq!(
        classify_glyph_name("Anders Font Alpha A 1 Inch.jef"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Anders Font Alpha B 1 Inch.jef"),
        GlyphCategory::OtherUpperLetter('B')
    );
    assert_eq!(
        classify_glyph_name("Anders Font Alpha Z 3 Inch.jef"),
        GlyphCategory::OtherUpperLetter('Z')
    );
    assert_eq!(
        classify_glyph_name("Anders Font Number 9 1 Inch.jef"),
        GlyphCategory::Digit9
    );
    assert_eq!(
        classify_glyph_name("Anders Font Number 0 1 Inch.jef"),
        GlyphCategory::OtherDigit('0')
    );
    assert_eq!(
        classify_glyph_name("Anders Font Bonus Ampersand 1 Inch.jef"),
        GlyphCategory::PunctuationOrSymbol
    );
    assert_eq!(
        classify_glyph_name("Anders Font Bonus Question 2 Inch.jef"),
        GlyphCategory::PunctuationOrSymbol
    );

    // Multi-word font names
    assert_eq!(
        classify_glyph_name("The Shire Font Alpha Upper C 2 Inch.jef"),
        GlyphCategory::OtherUpperLetter('C')
    );
    assert_eq!(
        classify_glyph_name("The Shire Font Alpha Lower a 1 Inch.jef"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Winter Dream Font Alpha Lower a 1 Inch.jef"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Space Star Font Alpha Upper A 1 Inch.jef"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Space Star Font Alpha Upper B 1 Inch.jef"),
        GlyphCategory::OtherUpperLetter('B')
    );
}

#[test]
fn test_classify_glyph_name_explicit_lower_with_capitalised_letter() {
    // Explicit Lower indicator must override single capital letter token
    assert_eq!(
        classify_glyph_name("Lower A 1 Inch.jef"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Lower A 1_5 Inch.jef"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Lower B 1 Inch.jef"),
        GlyphCategory::OtherLowerLetter('b')
    );
    assert_eq!(
        classify_glyph_name("Upper A 1 Inch.jef"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Upper B 1 Inch.jef"),
        GlyphCategory::OtherUpperLetter('B')
    );
}

#[test]
fn test_path_contains_subfont_and_alpha_keywords() {
    assert!(path_contains_alphabet_keyword(
        "MonogramMegaPackJEF/53 Bonus Subfont JEF"
    ));
    assert!(path_contains_alphabet_keyword(
        "Embroidery Super Deal/Subfonts/Package1"
    ));
    assert!(path_contains_alphabet_keyword("FontDealIVJEF/AndersFont"));
    assert!(path_contains_alphabet_keyword("Alpha/Classic"));
}

#[test]
fn test_analyze_alphabet_folder_anders_font_full_set() {
    let mut files = Vec::new();
    // 3 sizes of letters A-Z
    for ch in 'A'..='Z' {
        for size in 1..=3 {
            files.push(format!("Anders Font Alpha {} {} Inch.jef", ch, size));
        }
    }
    // 3 sizes of numbers 0-9
    for digit in 0..=9 {
        for size in 1..=3 {
            files.push(format!("Anders Font Number {} {} Inch.jef", digit, size));
        }
    }
    // Bonus punctuation
    for punct in &[
        "Ampersand",
        "Dash",
        "Dollar",
        "Exclamation",
        "Period",
        "Question",
    ] {
        for size in 1..=3 {
            files.push(format!("Anders Font Bonus {} {} Inch.jef", punct, size));
        }
    }

    let result = analyze_alphabet_folder(
        "H:/Embroidery Designs/Alphabets/Embroidery Super Deal/FontDealIVJEF/FontDealIVJEF/AndersFont",
        &files,
        false,
        None,
    );

    assert!(result.is_alphabet);

    // Samples: 3 sizes of Alpha A, 3 sizes of Number 9, and 3 sizes of 6 punctuation marks
    // Total samples = 3 + 3 + (6 * 3) = 24
    assert_eq!(result.sample_files.len(), 24);
    assert!(result
        .sample_files
        .contains(&"Anders Font Alpha A 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Anders Font Alpha A 2 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Anders Font Alpha A 3 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Anders Font Number 9 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Anders Font Bonus Ampersand 1 Inch.jef".to_string()));

    // Compressible: 25 letters (B-Z) * 3 sizes = 75, plus 9 numbers (0-8) * 3 sizes = 27
    // Total compressible = 75 + 27 = 102
    assert_eq!(result.compressible_files.len(), 102);
    assert!(result
        .compressible_files
        .contains(&"Anders Font Alpha B 1 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Anders Font Alpha Z 3 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Anders Font Number 0 1 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Anders Font Number 8 3 Inch.jef".to_string()));

    // No non-glyph other files
    assert_eq!(result.other_files.len(), 0);
}

#[test]
fn test_analyze_alphabet_folder_subfont_package() {
    let mut files = Vec::new();
    for ch in 'A'..='Z' {
        files.push(format!("Upper {} 1 Inch.jef", ch));
        files.push(format!("Upper {} 1_5 Inch.jef", ch));
        files.push(format!("Upper {} 2 Inch.jef", ch));
        files.push(format!("Lower {} 1 Inch.jef", ch));
        files.push(format!("Lower {} 1_5 Inch.jef", ch));
        files.push(format!("Lower {} 2 Inch.jef", ch));
    }

    let result = analyze_alphabet_folder(
        "H:/Embroidery Designs/Embroidery Super Deal/MonogramMegaPackJEF/MonogramMegaPackJEF/53 Bonus Subfont JEF",
        &files,
        false,
        None,
    );

    assert!(result.is_alphabet);

    // Samples: Upper A (3 sizes) + Lower A (3 sizes) = 6 sample files
    assert_eq!(result.sample_files.len(), 6);
    assert!(result
        .sample_files
        .contains(&"Upper A 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Upper A 1_5 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Upper A 2 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Lower A 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Lower A 1_5 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Lower A 2 Inch.jef".to_string()));

    // Compressible: (25 upper + 25 lower) * 3 sizes = 150 compressible files
    assert_eq!(result.compressible_files.len(), 150);
    assert!(result
        .compressible_files
        .contains(&"Upper B 1 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Lower B 1 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Upper Z 2 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Lower Z 2 Inch.jef".to_string()));

    assert_eq!(result.other_files.len(), 0);
}

#[test]
fn test_classify_glyph_name_plural_number_and_numeral_prefixes() {
    // Space- and underscore-delimited plural number prefixes (e.g. JaneAustinFontJEF)
    assert_eq!(
        classify_glyph_name("Numbers 9 _5 Inch.jef"),
        GlyphCategory::Digit9
    );
    assert_eq!(
        classify_glyph_name("Numbers 9 1 Inch.jef"),
        GlyphCategory::Digit9
    );
    assert_eq!(
        classify_glyph_name("Numbers 0 _5 Inch.jef"),
        GlyphCategory::OtherDigit('0')
    );
    assert_eq!(
        classify_glyph_name("Numbers 8 3 Inch.jef"),
        GlyphCategory::OtherDigit('8')
    );
    assert_eq!(classify_glyph_name("numbers_9.jef"), GlyphCategory::Digit9);
    assert_eq!(
        classify_glyph_name("numbers_0.jef"),
        GlyphCategory::OtherDigit('0')
    );
    assert_eq!(classify_glyph_name("nums_9.pes"), GlyphCategory::Digit9);
    assert_eq!(
        classify_glyph_name("digits_4.pes"),
        GlyphCategory::OtherDigit('4')
    );
    assert_eq!(classify_glyph_name("numeral_9.pes"), GlyphCategory::Digit9);
    assert_eq!(
        classify_glyph_name("numerals_2.pes"),
        GlyphCategory::OtherDigit('2')
    );
}

#[test]
fn test_analyze_alphabet_folder_jane_austin_numbers_prefix() {
    let mut files = Vec::new();
    let sizes = ["_5 Inch", "1 Inch", "2 Inch", "3 Inch"];

    for size in sizes {
        files.push(format!("Upper A {}.jef", size));
        files.push(format!("Lower a {}.jef", size));
        files.push(format!("Bonus At {}.jef", size));
        for digit in 0..=9 {
            files.push(format!("Numbers {} {}.jef", digit, size));
        }
    }

    let result = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Alphabets/Embroidery Super Deal/50JEFFonts/JaneAustinFontJEF",
        &files,
        false,
        None,
    );

    assert!(result.is_alphabet);
    // Per size: Upper A, Lower a, Bonus At, Numbers 9 = 4 samples * 4 sizes = 16
    assert_eq!(result.sample_files.len(), 16);
    assert!(result
        .sample_files
        .contains(&"Numbers 9 _5 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Numbers 9 3 Inch.jef".to_string()));

    // Compressible: Numbers 0-8 (9 digits) * 4 sizes = 36
    assert_eq!(result.compressible_files.len(), 36);
    assert!(result
        .compressible_files
        .contains(&"Numbers 0 _5 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Numbers 8 3 Inch.jef".to_string()));

    // No numbers should fall through as NonGlyph other_files
    assert_eq!(result.other_files.len(), 0);
}

#[test]
fn test_classify_glyph_name_shorthand_case_glued_digits_and_glued_units() {
    // Shorthand Up / Low must NOT trigger glyph classification on standalone non-font filenames
    assert_eq!(
        classify_glyph_name("Cheer Up A Friend 4 Inch.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Low A Frame 5x7.pes"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Disneyland Low A 1 Inch.jef"),
        GlyphCategory::NonGlyph
    );
    assert_eq!(
        classify_glyph_name("Disneyland Up X 2 Inch.jef"),
        GlyphCategory::NonGlyph
    );

    // Shorthand Up / Low DO act as case hints when paired with an explicit font keyword
    assert_eq!(
        classify_glyph_name("Potter Font Low A 1 Inch.jef"),
        GlyphCategory::LowerA
    );
    assert_eq!(
        classify_glyph_name("Potter Font Up A 1 Inch.jef"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Alice Font Low B 2 Inch Fill.jef"),
        GlyphCategory::OtherLowerLetter('b')
    );

    // Concatenated Number<d> (e.g. Wavie)
    assert_eq!(
        classify_glyph_name("Number5 3 Inch.jef"),
        GlyphCategory::OtherDigit('5')
    );
    assert_eq!(
        classify_glyph_name("Number9 3 Inch.jef"),
        GlyphCategory::Digit9
    );
    assert_eq!(
        classify_glyph_name("Numbers0 1 Inch.jef"),
        GlyphCategory::OtherDigit('0')
    );

    // Glued Inch<c> (e.g. LightSwitchFontJEF)
    assert_eq!(
        classify_glyph_name("Light Switch Font Alpha Upper  1 InchA.jef"),
        GlyphCategory::UpperA
    );
    assert_eq!(
        classify_glyph_name("Light Switch Font Alpha Upper  1 InchB.jef"),
        GlyphCategory::OtherUpperLetter('B')
    );
    assert_eq!(
        extract_size_key("Light Switch Font Alpha Upper  1 InchA.jef"),
        Some("1inch".to_string())
    );
}

#[test]
fn test_analyze_alphabet_folder_disneyland_low_and_up_clusters() {
    let mut files = Vec::new();
    for size in 1..=3 {
        for ch in 'A'..='Z' {
            files.push(format!("Disneyland Low {} {} Inch.jef", ch, size));
            files.push(format!("Disneyland Up {} {} Inch.jef", ch, size));
        }
        for d in 0..=9 {
            files.push(format!("Disneyland Numbers {} {} Inch.jef", d, size));
        }
    }
    files.push("Disneyland Bonus At 1 Inch.jef".to_string());
    files.push("Disneyland Bonus At 2 Inch.jef".to_string());

    let result = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Alphabets/Embroidery Super Deal/FontDealIIJEF/JEF/DisneylandFont/JEF",
        &files,
        false,
        None,
    );

    assert!(result.is_alphabet);
    // Samples: Low A (3) + Up A (3) + Numbers 9 (3) + Bonus At (2) = 11
    assert_eq!(result.sample_files.len(), 11);
    assert!(result
        .sample_files
        .contains(&"Disneyland Low A 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Disneyland Up A 1 Inch.jef".to_string()));
    assert!(result
        .sample_files
        .contains(&"Disneyland Numbers 9 3 Inch.jef".to_string()));

    // Compressible: Low B-Z (75) + Up B-Z (75) + Numbers 0-8 (27) = 177
    assert_eq!(result.compressible_files.len(), 177);
    assert!(result
        .compressible_files
        .contains(&"Disneyland Low B 1 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Disneyland Up X 2 Inch.jef".to_string()));
    assert!(result
        .compressible_files
        .contains(&"Disneyland Numbers 0 1 Inch.jef".to_string()));
    assert_eq!(result.other_files.len(), 0);
}

#[test]
fn test_analyze_alphabet_folder_karate_and_stitched_stem_clusters() {
    // Karate: `<FontName> <Glyph> <Size> Inch.jef` without Font/Alpha/Number keyword
    let mut karate_files = Vec::new();
    for size in 1..=3 {
        for ch in 'A'..='Z' {
            karate_files.push(format!("Karate {} {} Inch.jef", ch, size));
        }
        for d in 0..=9 {
            karate_files.push(format!("Karate {} {} Inch.jef", d, size));
        }
    }
    let karate = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Alphabets/Embroidery Super Deal/FontDealIIJEF/JEF/Karate/JEF",
        &karate_files,
        false,
        None,
    );
    assert!(karate.is_alphabet);
    // Samples: A (3 sizes) + 9 (3 sizes) = 6
    assert_eq!(karate.sample_files.len(), 6);
    assert!(karate
        .sample_files
        .contains(&"Karate A 1 Inch.jef".to_string()));
    assert!(karate
        .sample_files
        .contains(&"Karate 9 3 Inch.jef".to_string()));
    // Compressible: B-Z (25 * 3 = 75) + 0-8 (9 * 3 = 27) = 102
    assert_eq!(karate.compressible_files.len(), 102);
    assert_eq!(karate.other_files.len(), 0);

    // Circus Carnival: `<Glyph> Stitched 5_5 Inch.jef`
    let mut circus_files = Vec::new();
    for ch in 'A'..='Z' {
        circus_files.push(format!("{} Stitched 5_5 Inch.jef", ch));
    }
    for d in 0..=9 {
        circus_files.push(format!("{} Stitched 5_5 Inch.jef", d));
    }
    let circus = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Alphabets/Embroidery Super Deal/5 Letters & Numbers Pack JEF/Circus Carnival Alphabet & NumbersJEF",
        &circus_files,
        false,
        None,
    );
    assert!(circus.is_alphabet);
    assert_eq!(circus.sample_files.len(), 2);
    assert!(circus
        .sample_files
        .contains(&"A Stitched 5_5 Inch.jef".to_string()));
    assert!(circus
        .sample_files
        .contains(&"9 Stitched 5_5 Inch.jef".to_string()));
    assert_eq!(circus.compressible_files.len(), 34);
    assert_eq!(circus.other_files.len(), 0);
}

#[test]
fn test_analyze_alphabet_folder_monogram_mega_pack_and_glued_hoop() {
    // Hat And Stache: `Hat And Stache 4x4 Hoopa.jef` .. `Hoopz.jef`
    let mut hat_files = Vec::new();
    for hoop in ["4x4", "5x7", "6x10"] {
        for ch in 'a'..='z' {
            hat_files.push(format!("Hat And Stache {} Hoop{}.jef", hoop, ch));
        }
    }
    let hat = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Embroidery Super Deal/MonogramMegaPackJEF/MonogramMegaPackJEF/06 Hat And Stache JEF",
        &hat_files,
        false,
        None,
    );
    assert!(hat.is_alphabet);
    assert_eq!(hat.sample_files.len(), 3);
    assert!(hat
        .sample_files
        .contains(&"Hat And Stache 4x4 Hoopa.jef".to_string()));
    assert_eq!(hat.compressible_files.len(), 75);
    assert_eq!(hat.other_files.len(), 0);

    // Plane Alpha: `Plane 4x4 Hoop A.jef` .. `Z.jef`
    let mut plane_files = Vec::new();
    for hoop in ["4x4", "5x7", "6x10"] {
        for ch in 'A'..='Z' {
            plane_files.push(format!("Plane {} Hoop {}.jef", hoop, ch));
        }
    }
    let plane = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Embroidery Super Deal/MonogramMegaPackJEF/MonogramMegaPackJEF/08 Airplane Alpha JEF",
        &plane_files,
        false,
        None,
    );
    assert!(plane.is_alphabet);
    assert_eq!(plane.sample_files.len(), 3);
    assert_eq!(plane.compressible_files.len(), 75);
    assert_eq!(plane.other_files.len(), 0);
}

#[test]
fn test_numbered_monogram_frames_are_not_compressed_as_alphabet() {
    let mut frame_files = Vec::new();
    for frame_num in 1..=15 {
        for size in ["2_5", "3", "3_5", "4"] {
            frame_files.push(format!(
                "Easter Monogram Frame {} Stitched {} Inch.jef",
                frame_num, size
            ));
        }
    }

    let result = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Embroidery Super Deal/Easter-Monogram-Frames-JEF-89r4an/Easter Monogram Frames JEF",
        &frame_files,
        false,
        None,
    );

    assert!(!result.is_alphabet);
    assert_eq!(result.sample_files.len(), 60);
    assert_eq!(result.compressible_files.len(), 0);
}

#[test]
fn test_letter_and_digit_range_sheets_classify_as_non_glyph() {
    for name in [
        "A-F.hus",
        "G-M.hus",
        "N-S.hus",
        "T-W.hus",
        "X-Z.hus",
        "Font_A-F.pes",
        "0-9.hus",
        "Numbers_0-9.pes",
    ] {
        assert_eq!(
            classify_glyph_name(name),
            GlyphCategory::NonGlyph,
            "{name} should be classified as NonGlyph, not a single compressible glyph"
        );
    }

    // When only range sheets remain uncatalogued in a monogram folder with a companion zip,
    // none of them should be dropped as compressible glyphs.
    let files = vec![
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/A-F.hus".to_string(),
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/G-M.hus".to_string(),
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/N-S.hus".to_string(),
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/T-W.hus".to_string(),
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/X-Z.hus".to_string(),
    ];
    let analysis = analyze_alphabet_folder(
        "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram",
        &files,
        false,
        Some(
            "F:/MachineEmbroideryDesigns/Alphabets/MES02 Ribbon Monogram/MES02 Ribbon Monogram.zip"
                .to_string(),
        ),
    );
    assert!(!analysis.is_alphabet);
    assert_eq!(analysis.compressible_files.len(), 0);
    assert_eq!(analysis.sample_files.len(), 5);
}
