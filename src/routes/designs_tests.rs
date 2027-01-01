// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

// Tests for the designs route.
//
// This module was split out of designs.rs so the route file can stay
// focused on production logic. helper_tests and parser_tests are nested
// one level deeper than before, so they reach the parent designs module
// through super::super::* instead of super::*.

mod helper_tests {
    use super::super::*;

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ round_mm_to_i64 Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn round_mm_normal_value() {
        assert_eq!(round_mm_to_i64(Some(12.6)), Some(13));
        assert_eq!(round_mm_to_i64(Some(12.4)), Some(12));
        assert_eq!(round_mm_to_i64(Some(0.5)), Some(1));
        assert_eq!(round_mm_to_i64(Some(-0.4)), Some(0));
    }

    #[test]
    fn round_mm_none_returns_none() {
        assert_eq!(round_mm_to_i64(None), None);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ ceil_mm_to_i64 Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn ceil_mm_normal_value() {
        assert_eq!(ceil_mm_to_i64(Some(5.1)), Some(6));
        assert_eq!(ceil_mm_to_i64(Some(5.0)), Some(5));
        assert_eq!(ceil_mm_to_i64(Some(0.1)), Some(1));
    }

    #[test]
    fn ceil_mm_none_returns_none() {
        assert_eq!(ceil_mm_to_i64(None), None);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ normalize_optional_text Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn normalize_optional_text_trims_whitespace() {
        assert_eq!(
            normalize_optional_text(&Some("  hello world  ".to_string())),
            Some("hello world".to_string())
        );
    }

    #[test]
    fn normalize_optional_text_empty_returns_none() {
        assert_eq!(normalize_optional_text(&Some("   ".to_string())), None);
        assert_eq!(normalize_optional_text(&Some(String::new())), None);
    }

    #[test]
    fn normalize_optional_text_none_returns_none() {
        assert_eq!(normalize_optional_text(&None), None);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ normalize_optional_fk Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn normalize_optional_fk_positive_id_ok() {
        let result = normalize_optional_fk(Some(5), "Designer");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Some(5));
    }

    #[test]
    fn normalize_optional_fk_none_ok() {
        let result = normalize_optional_fk(None, "Test");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), None);
    }

    #[test]
    fn normalize_optional_fk_zero_rejected() {
        let result = normalize_optional_fk(Some(0), "Designer");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be a positive id"));
    }

    #[test]
    fn normalize_optional_fk_negative_rejected() {
        let result = normalize_optional_fk(Some(-1), "Source");
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("must be a positive id"));
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ validate_rating Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn validate_rating_accepts_valid_range() {
        for rating in 1..=5 {
            let result = validate_rating(Some(rating));
            assert!(result.is_ok(), "rating {} should be valid", rating);
            assert_eq!(result.unwrap(), Some(rating));
        }
    }

    #[test]
    fn validate_rating_rejects_out_of_range() {
        let result = validate_rating(Some(0));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("between 1 and 5"));

        let result = validate_rating(Some(6));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("between 1 and 5"));

        let result = validate_rating(Some(99));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("between 1 and 5"));
    }

    #[test]
    fn validate_rating_none_accepted() {
        let result = validate_rating(None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), None);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ image_mime_from_type Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn image_mime_for_known_types() {
        assert_eq!(image_mime_from_type(Some("jpg")), "image/jpeg");
        assert_eq!(image_mime_from_type(Some("jpeg")), "image/jpeg");
        assert_eq!(image_mime_from_type(Some("webp")), "image/webp");
        assert_eq!(image_mime_from_type(Some("gif")), "image/gif");
        assert_eq!(image_mime_from_type(Some("bmp")), "image/bmp");
    }

    #[test]
    fn image_mime_defaults_to_png() {
        assert_eq!(image_mime_from_type(Some("png")), "image/png");
        assert_eq!(image_mime_from_type(Some("svg")), "image/png");
        assert_eq!(image_mime_from_type(None), "image/png");
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ build_data_url Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn build_data_url_returns_correct_mime_and_base64() {
        let data = Some(vec![0_u8, 1_u8, 2_u8]);
        let result = build_data_url(data, Some("png"));
        assert_eq!(result.as_deref(), Some("data:image/png;base64,AAEC"));
    }

    #[test]
    fn build_data_url_none_data_returns_none() {
        assert_eq!(build_data_url(None, Some("png")), None);
        assert_eq!(build_data_url(None, None), None);
    }

    #[test]
    fn build_data_url_uses_correct_mime_for_jpeg() {
        let data = Some(vec![255_u8; 4]);
        let result = build_data_url(data, Some("jpg"));
        assert!(result
            .as_deref()
            .unwrap_or_default()
            .starts_with("data:image/jpeg;base64,"));
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ strip_sqlite_prefix Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn strip_sqlite_prefix_triple_slash() {
        assert_eq!(
            strip_sqlite_prefix("sqlite:///data/test.db"),
            "data/test.db"
        );
    }

    #[test]
    fn strip_sqlite_prefix_double_slash() {
        assert_eq!(strip_sqlite_prefix("sqlite://data/test.db"), "data/test.db");
    }

    #[test]
    fn strip_sqlite_prefix_single_colon() {
        assert_eq!(strip_sqlite_prefix("sqlite:data/test.db"), "data/test.db");
    }

    #[test]
    fn strip_sqlite_prefix_bare_path_unchanged() {
        assert_eq!(strip_sqlite_prefix("data/test.db"), "data/test.db");
    }

    #[test]
    fn strip_sqlite_prefix_empty_unchanged() {
        assert_eq!(strip_sqlite_prefix(""), "");
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ parse_general_token Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn parse_general_token_plain_term() {
        let token = parse_general_token("rose");
        assert_eq!(token.text, "rose");
        assert!(!token.exclude);
        assert!(!token.phrase);
        assert!(!token.is_extension);
        assert_eq!(token.extension, None);
    }

    #[test]
    fn parse_general_token_exclusion() {
        let token = parse_general_token("-applique");
        assert_eq!(token.text, "applique");
        assert!(token.exclude);
        assert_eq!(token.extension, None);
    }

    #[test]
    fn parse_general_token_extension() {
        let token = parse_general_token("*.hus");
        assert_eq!(token.text, "hus");
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("hus"));
        assert!(!token.exclude);
    }

    #[test]
    fn parse_general_token_extension_with_dot() {
        let token = parse_general_token("*.pes");
        assert_eq!(token.text, "pes");
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("pes"));
    }

    #[test]
    fn parse_general_token_quoted_phrase() {
        let token = parse_general_token("\"cross stitch\"");
        assert_eq!(token.text, "cross stitch");
        assert!(token.phrase);
        assert_eq!(token.extension, None);
    }

    #[test]
    fn parse_general_token_excluded_extension() {
        let token = parse_general_token("-*.jef");
        assert_eq!(token.text, "jef");
        assert!(token.exclude);
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("jef"));
    }

    #[test]
    fn parse_general_token_bare_unambiguous_format() {
        let token = parse_general_token("jef");
        assert_eq!(token.text, "jef");
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("jef"));
        assert_eq!(token.pattern, "%jef%");
    }

    #[test]
    fn parse_general_token_bare_ambiguous_format_remains_keyword() {
        let token = parse_general_token("art");
        assert_eq!(token.text, "art");
        assert!(!token.is_extension);
        assert_eq!(token.extension, None);
        assert_eq!(token.pattern, "%art%");
    }

    #[test]
    fn parse_general_token_dotted_ambiguous_format() {
        let token = parse_general_token(".art");
        assert_eq!(token.text, "art");
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("art"));
    }

    #[test]
    fn parse_general_token_dotted_format() {
        let token = parse_general_token(".pes");
        assert_eq!(token.text, "pes");
        assert!(token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("pes"));
    }

    #[test]
    fn parse_general_token_compound_filename_with_extension() {
        let token = parse_general_token("Cake 3.jef");
        assert_eq!(token.text, "Cake 3.jef");
        assert!(!token.is_extension);
        assert_eq!(token.extension.as_deref(), Some("jef"));
        assert_eq!(token.pattern, "%cake 3.jef%");
    }

    #[test]
    fn parse_general_token_plain_pattern_is_substring() {
        let token = parse_general_token("rose");
        assert_eq!(token.text, "rose");
        assert_eq!(token.pattern, "%rose%");
        assert!(!token.is_extension);
    }

    #[test]
    fn parse_general_token_trailing_wildcard_is_prefix_pattern() {
        let token = parse_general_token("Sig4*");
        assert_eq!(token.text, "Sig4*");
        assert_eq!(token.pattern, "sig4%");
        assert!(!token.is_extension);
    }

    #[test]
    fn parse_general_token_leading_wildcard_is_suffix_pattern() {
        let token = parse_general_token("*Sig4");
        assert_eq!(token.pattern, "%sig4");
    }

    #[test]
    fn parse_general_token_both_wildcards_is_substring_pattern() {
        let token = parse_general_token("*Sig4*");
        assert_eq!(token.pattern, "%sig4%");
    }

    #[test]
    fn parse_general_token_internal_wildcard_anchors_both_edges() {
        let token = parse_general_token("Sig*4");
        assert_eq!(token.pattern, "sig%4");
    }

    #[test]
    fn parse_general_token_extension_pattern_ends_with_dot_ext() {
        let token = parse_general_token("*.hus");
        assert_eq!(token.text, "hus");
        assert_eq!(token.pattern, "%.hus");
        assert!(token.is_extension);
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ push_where_clause Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn push_where_clause_first_time_inserts_where() {
        let mut builder = sqlx::QueryBuilder::<sqlx::Sqlite>::new("SELECT * FROM designs");
        let mut has_where = false;
        push_where_clause(&mut builder, &mut has_where);
        assert!(has_where);
        let sql = builder.sql();
        assert!(
            sql.as_str().contains(" WHERE "),
            "sql should have WHERE clause"
        );
    }

    #[test]
    fn push_where_clause_subsequent_times_inserts_and() {
        let mut builder = sqlx::QueryBuilder::<sqlx::Sqlite>::new("SELECT * FROM designs");
        let mut has_where = true;
        push_where_clause(&mut builder, &mut has_where);
        assert!(has_where);
        let sql = builder.sql();
        assert!(sql.as_str().contains(" AND "), "sql should have AND clause");
        assert!(!sql.as_str().contains(" WHERE "));
    }

    // Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ is_truthy Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

    #[test]
    fn is_truthy_accepts_expected_values() {
        assert!(is_truthy("1"));
        assert!(is_truthy("true"));
        assert!(is_truthy("YES"));
        assert!(is_truthy("y"));
        assert!(is_truthy("accepted"));
    }

    #[test]
    fn is_truthy_rejects_falsy_values() {
        assert!(!is_truthy("no"));
        assert!(!is_truthy("false"));
        assert!(!is_truthy("0"));
        assert!(!is_truthy("n"));
        assert!(!is_truthy("declined"));
    }

    #[test]
    fn is_truthy_trims_whitespace() {
        assert!(is_truthy("  true  "));
        assert!(!is_truthy("  false  "));
    }
}

mod parser_tests {
    use super::super::parse_general_search_groups;

    #[test]
    fn parses_or_groups_exclusions_and_extensions() {
        let groups = parse_general_search_groups(r#"rose "cross stitch" -applique OR *.hus"#);

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].len(), 3);
        assert_eq!(groups[1].len(), 1);

        let first = &groups[0][0];
        assert_eq!(first.text, "rose");
        assert!(!first.exclude);
        assert!(!first.phrase);

        let second = &groups[0][1];
        assert_eq!(second.text, "cross stitch");
        assert!(!second.exclude);
        assert!(second.phrase);

        let third = &groups[0][2];
        assert_eq!(third.text, "applique");
        assert!(third.exclude);
        assert!(!third.phrase);

        let extension = &groups[1][0];
        assert_eq!(extension.text, "hus");
        assert!(extension.is_extension);
    }

    #[test]
    fn preserves_terms_inside_quotes() {
        let groups = parse_general_search_groups(r#""exact phrase""#);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 1);
        let token = &groups[0][0];
        assert_eq!(token.text, "exact phrase");
        assert!(token.phrase);
    }
}

use super::*;
use serial_test::serial;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::atomic::AtomicBool;
use tauri::Manager;

async fn test_pool() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("failed to create test sqlite pool");

    sqlx::query(
        r#"
			CREATE TABLE designers (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				name VARCHAR(255) NOT NULL UNIQUE
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create designers table");

    sqlx::query(
        r#"
			CREATE TABLE sources (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				name VARCHAR(255) NOT NULL UNIQUE
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create sources table");

    sqlx::query(
        r#"
			CREATE TABLE hoops (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				name VARCHAR(100) NOT NULL UNIQUE,
				max_width_mm NUMERIC(8,2) NOT NULL,
				max_height_mm NUMERIC(8,2) NOT NULL
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create hoops table");

    sqlx::query(
        r#"
			CREATE TABLE tags (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				description VARCHAR(255) NOT NULL UNIQUE,
				tag_group VARCHAR(20)
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create tags table");

    sqlx::query(
        r#"
			CREATE TABLE projects (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				name VARCHAR(255) NOT NULL UNIQUE,
				description TEXT,
				date_created DATE
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create projects table");

    sqlx::query(
        r#"
			CREATE TABLE designs (
				id INTEGER PRIMARY KEY AUTOINCREMENT,
				filename VARCHAR(500) NOT NULL,
				filepath VARCHAR(1000) NOT NULL,
				image_data BLOB,
				image_type VARCHAR(10),
				width_mm NUMERIC(8,2),
				height_mm NUMERIC(8,2),
				stitch_count INTEGER,
				color_count INTEGER,
				color_change_count INTEGER,
				notes TEXT,
				rating SMALLINT,
				is_stitched BOOLEAN NOT NULL DEFAULT 0,
				is_archived INTEGER NOT NULL DEFAULT 0,
				image_tags_verified BOOLEAN NOT NULL DEFAULT 0,
				stitching_tags_verified BOOLEAN NOT NULL DEFAULT 0,
				date_added DATE,
				date_updated TEXT,
				designer_id INTEGER REFERENCES designers(id) ON DELETE SET NULL,
				source_id INTEGER REFERENCES sources(id) ON DELETE SET NULL,
				hoop_id INTEGER REFERENCES hoops(id) ON DELETE SET NULL,
				master_filepath VARCHAR(1000),
				is_master_only BOOLEAN NOT NULL DEFAULT 0,
				file_size_bytes INTEGER,
				file_hash_blake3 TEXT,
				preview_error TEXT
			);
			"#,
    )
    .execute(&pool)
    .await
    .expect("failed to create designs table");

    sqlx::query(
			"CREATE TABLE design_tags (design_id INTEGER NOT NULL, tag_id INTEGER NOT NULL, PRIMARY KEY (design_id, tag_id));",
		)
		.execute(&pool)
		.await
		.expect("failed to create design_tags table");

    sqlx::query(
			"CREATE TABLE project_designs (project_id INTEGER NOT NULL, design_id INTEGER NOT NULL, PRIMARY KEY (project_id, design_id));",
		)
		.execute(&pool)
		.await
		.expect("failed to create project_designs table");

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS design_files (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            design_id INTEGER NOT NULL REFERENCES designs(id) ON DELETE CASCADE,
            filepath TEXT NOT NULL UNIQUE,
            filename TEXT NOT NULL,
            extension TEXT NOT NULL,
            file_type TEXT NOT NULL,
            is_primary INTEGER NOT NULL DEFAULT 0,
            stitch_count INTEGER,
            width_mm REAL,
            height_mm REAL,
            color_count INTEGER,
            color_change_count INTEGER,
            file_size_bytes INTEGER,
            file_hash_blake3 TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS ix_design_files_design_id ON design_files(design_id);
        CREATE INDEX IF NOT EXISTS ix_design_files_filepath ON design_files(filepath);
        "#,
    )
    .execute(&pool)
    .await
    .expect("failed to create design_files table");

    sqlx::query("INSERT INTO designers (name) VALUES ('Acme Designer')")
        .execute(&pool)
        .await
        .expect("failed to seed designer");
    sqlx::query("INSERT INTO sources (name) VALUES ('USB Import')")
        .execute(&pool)
        .await
        .expect("failed to seed source");
    sqlx::query(
        "INSERT INTO hoops (name, max_width_mm, max_height_mm) VALUES ('Hoop A', 126, 126)",
    )
    .execute(&pool)
    .await
    .expect("failed to seed hoop");
    sqlx::query("INSERT INTO tags (description, tag_group) VALUES ('Flowers', 'image')")
        .execute(&pool)
        .await
        .expect("failed to seed tag");
    sqlx::query("INSERT INTO tags (description, tag_group) VALUES ('Satin Stitch', 'stitching')")
        .execute(&pool)
        .await
        .expect("failed to seed tag");
    sqlx::query("INSERT INTO projects (name) VALUES ('Summer Quilt')")
        .execute(&pool)
        .await
        .expect("failed to seed project");
    sqlx::query("INSERT INTO projects (name) VALUES ('Gift Ideas')")
        .execute(&pool)
        .await
        .expect("failed to seed project");

    sqlx::query(
			"INSERT INTO designs (filename, filepath, notes, designer_id, source_id, hoop_id, is_stitched, image_tags_verified, stitching_tags_verified, rating) VALUES ('rose.pes', 'Roses/rose.pes', 'old note', 1, 1, 1, 0, 0, 0, NULL)",
		)
		.execute(&pool)
		.await
		.expect("failed to seed design");

    pool
}

#[tokio::test]
async fn get_designs_page_with_pool_returns_paginated_page_and_total() {
    let pool = test_pool().await;

    // Seed 12 more designs. Names chosen so the default (filename) sort order
    // differs from insertion order, proving the backend actually sorts.
    for name in [
        "alpha.pes",
        "zeta.pes",
        "beta.pes",
        "gamma.pes",
        "delta.pes",
        "epsilon.pes",
        "kappa.pes",
        "lambda.pes",
        "mu.pes",
        "nu.pes",
        "theta.pes",
        "omega.pes",
    ]
    .iter()
    {
        let filepath = format!("Folder/{name}");
        sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES (?, ?, NULL)")
            .bind(name)
            .bind(filepath)
            .execute(&pool)
            .await
            .expect("seed design");
    }

    // Give the first design (rose.pes, id 1) two tags + a project so we can
    // assert that aggregation only happens on the returned page rows.
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("seed design tag");
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 2)")
        .execute(&pool)
        .await
        .expect("seed design tag");
    sqlx::query("INSERT INTO project_designs (project_id, design_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("seed project design");

    // Page 1: first 5 of 13 (rose.pes + 12) sorted by filename.
    let page1 = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            page: Some(1),
            page_size: Some(5),
            ..Default::default()
        }),
    )
    .await
    .expect("paged query should succeed");

    assert_eq!(page1.total, 13);
    assert_eq!(page1.total_pages, 3);
    assert_eq!(page1.page, 1);
    assert_eq!(page1.page_size, 5);
    assert_eq!(page1.items.len(), 5);
    assert_eq!(page1.items[0].filename, "alpha.pes");
    assert_eq!(page1.items[4].filename, "gamma.pes");

    // rose.pes sorts 11th, so it lands on page 3 with its aggregated tags.
    let page3 = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            page: Some(3),
            page_size: Some(5),
            ..Default::default()
        }),
    )
    .await
    .expect("page 3 should succeed");

    assert_eq!(page3.page, 3);
    assert_eq!(page3.items.len(), 3);
    let rose = page3
        .items
        .iter()
        .find(|item| item.id == 1)
        .expect("rose.pes should be on page 3");
    assert!(rose.tags.iter().any(|t| t == "Flowers"));
    assert!(rose.tags.iter().any(|t| t == "Satin Stitch"));
    assert!(rose.image_tags.iter().any(|t| t == "Flowers"));
    assert!(rose.stitching_tags.iter().any(|t| t == "Satin Stitch"));
    assert_eq!(rose.projects, vec!["Summer Quilt".to_string()]);
}

#[tokio::test]
async fn get_designs_page_with_pool_supports_backend_sorting() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES ('a.pes', 'a.pes', 5)")
        .execute(&pool)
        .await
        .expect("seed design");
    sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES ('b.pes', 'b.pes', 1)")
        .execute(&pool)
        .await
        .expect("seed design");
    sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES ('c.pes', 'c.pes', 3)")
        .execute(&pool)
        .await
        .expect("seed design");

    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("rating".to_string()),
            sort_dir: Some("desc".to_string()),
            page: Some(1),
            page_size: Some(10),
            ..Default::default()
        }),
    )
    .await
    .expect("sort query should succeed");

    // rose.pes has NULL rating -> COALESCE(d.rating, -1), so it sorts last.
    assert_eq!(result.items[0].filename, "a.pes");
    assert_eq!(result.items[1].filename, "c.pes");
    assert_eq!(result.items[2].filename, "b.pes");
    assert_eq!(result.items[3].filename, "rose.pes");
}

#[tokio::test]
async fn get_design_ids_with_pool_returns_full_filtered_ids_in_sort_order() {
    let pool = test_pool().await;

    for name in ["zeta.pes", "alpha.pes", "gamma.pes"] {
        let filepath = format!("Folder/{name}");
        sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES (?, ?, NULL)")
            .bind(name)
            .bind(filepath)
            .execute(&pool)
            .await
            .expect("seed design");
    }

    let result = get_design_ids_with_pool(&pool, None)
        .await
        .expect("ids query should succeed");

    // Default sort (filename) â†’ alpha, gamma, rose, zeta. IDs must match the
    // same deterministic ORDER BY the paginated page query uses.
    let expected: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM designs ORDER BY filename COLLATE NOCASE ASC, id ASC")
            .fetch_all(&pool)
            .await
            .expect("read sorted ids");

    assert_eq!(result.ids, expected);
    assert_eq!(result.ids.len(), 4);
}

#[tokio::test]
async fn get_design_ids_with_pool_applies_filters() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES ('a.pes', 'a.pes', 5)")
        .execute(&pool)
        .await
        .expect("seed design");
    sqlx::query("INSERT INTO designs (filename, filepath, rating) VALUES ('b.pes', 'b.pes', 1)")
        .execute(&pool)
        .await
        .expect("seed design");

    // min_rating >= 4 keeps only a.pes (rating 5); rose.pes has a NULL rating
    // and b.pes has rating 1, so both are excluded.
    let result = get_design_ids_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                min_rating: Some(4),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("filtered ids query should succeed");

    assert_eq!(result.ids.len(), 1);
    assert_eq!(result.ids[0], 2); // a.pes is id 2 (rose.pes is id 1)
}

#[tokio::test]
async fn hoop_unknown_sentinel_filters_null_hoop_designs() {
    let pool = test_pool().await;

    // rose.pes (seeded by test_pool) has hoop_id = 1 (Hoop A). Add one design
    // with no hoop and one assigned to the same Hoop A.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, hoop_id) VALUES ('unknown.pes', 'Folder/unknown.pes', NULL)",
    )
    .execute(&pool)
    .await
    .expect("seed unknown-hoop design");
    sqlx::query(
        "INSERT INTO designs (filename, filepath, hoop_id) VALUES ('hooped.pes', 'Folder/hooped.pes', 1)",
    )
    .execute(&pool)
    .await
    .expect("seed assigned-hoop design");

    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                hoop_size: Some("__hoop_unknown__".to_string()),
                ..Default::default()
            }),
            page: Some(1),
            page_size: Some(50),
            ..Default::default()
        }),
    )
    .await
    .expect("hoop-unknown filter should succeed");

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].filename, "unknown.pes");
    assert!(result.items[0].hoop.is_none());
}

#[tokio::test]
async fn hoop_unknown_sentinel_combines_with_name_search() {
    let pool = test_pool().await;

    sqlx::query(
        "INSERT INTO designs (filename, filepath, hoop_id) VALUES ('unknown.pes', 'Folder/unknown.pes', NULL)",
    )
    .execute(&pool)
    .await
    .expect("seed unknown-hoop design");
    sqlx::query(
        "INSERT INTO designs (filename, filepath, hoop_id) VALUES ('other-unknown.pes', 'Folder/other-unknown.pes', NULL)",
    )
    .execute(&pool)
    .await
    .expect("seed second unknown-hoop design");

    // Sentinel + a filename search that only matches one of the two null-hoop
    // designs, proving the predicates intersect cleanly.
    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            q: Some("other".to_string()),
            search_file_name: Some(true),
            search_tags: Some(false),
            search_folder_name: Some(false),
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                hoop_size: Some("__hoop_unknown__".to_string()),
                ..Default::default()
            }),
            page: Some(1),
            page_size: Some(50),
            ..Default::default()
        }),
    )
    .await
    .expect("combined filter should succeed");

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].filename, "other-unknown.pes");
}

#[tokio::test]
async fn get_designs_page_with_pool_clamps_page_to_valid_range() {
    let pool = test_pool().await;

    // Only rose.pes exists (total 1), page_size 5 -> total_pages 1.
    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            page: Some(99),
            page_size: Some(5),
            ..Default::default()
        }),
    )
    .await
    .expect("query should succeed");

    assert_eq!(result.total, 1);
    assert_eq!(result.total_pages, 1);
    assert_eq!(result.page, 1);
    assert_eq!(result.items.len(), 1);
}

#[tokio::test]
async fn update_design_metadata_updates_core_fields() {
    let pool = test_pool().await;

    let result = update_design_metadata_with_pool(
        &pool,
        1,
        UpdateDesignMetadataRequest {
            notes: Some("  updated note  ".to_string()),
            designer_id: Some(1),
            source_id: Some(1),
            hoop_id: Some(1),
        },
    )
    .await;

    assert!(result.is_ok());

    let row = sqlx::query_as::<_, (Option<String>, Option<i64>, Option<i64>, Option<i64>)>(
        "SELECT notes, designer_id, source_id, hoop_id FROM designs WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("design row should exist");

    assert_eq!(row.0.as_deref(), Some("updated note"));
    assert_eq!(row.1, Some(1));
    assert_eq!(row.2, Some(1));
    assert_eq!(row.3, Some(1));
}

#[tokio::test]
async fn set_design_rating_rejects_invalid_values() {
    let pool = test_pool().await;

    let result = set_design_rating_with_pool(&pool, 1, Some(9)).await;
    assert!(result.is_err());
    assert!(result
        .expect_err("expected rating error")
        .contains("between 1 and 5"));
}

#[tokio::test]
async fn set_design_tags_replaces_and_marks_verified() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("should insert original tag");

    let result = set_design_tags_with_pool(&pool, 1, vec![2], None, None).await;
    assert!(result.is_ok());

    let assigned = sqlx::query_as::<_, (i64,)>(
        "SELECT tag_id FROM design_tags WHERE design_id = 1 ORDER BY tag_id ASC",
    )
    .fetch_all(&pool)
    .await
    .expect("assigned tags query should succeed");

    assert_eq!(assigned.len(), 1);
    assert_eq!(assigned[0].0, 2);

    let image_checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query should succeed");
    let stitching_checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query should succeed");

    assert_eq!(image_checked, 1);
    assert_eq!(stitching_checked, 1);
}

#[tokio::test]
async fn bulk_set_tags_adds_only_requested_tags() {
    let pool = test_pool().await;

    // Design 1 starts with Flowers (tag 1), design 2 starts with Satin (tag 2).
    sqlx::query(
        "INSERT INTO designs (filename, filepath) VALUES ('second.pes', 'Roses/second.pes')",
    )
    .execute(&pool)
    .await
    .expect("seed design 2");
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("seed design 1 tag");
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (2, 2)")
        .execute(&pool)
        .await
        .expect("seed design 2 tag");

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1, 2],
        BulkApplyTagsRequest {
            tags_to_add: vec![2],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());
    // Design 1 changes (Satin added); design 2 already had Satin so its
    // INSERT OR IGNORE is a no-op. With no flag overrides, design 2 is
    // not counted as updated.
    assert_eq!(result.unwrap().updated_count, 1);

    // Design 1 should now have Satin (2) added but keep Flowers (1).
    let design1 = sqlx::query_as::<_, (i64,)>(
        "SELECT tag_id FROM design_tags WHERE design_id = 1 ORDER BY tag_id ASC",
    )
    .fetch_all(&pool)
    .await
    .expect("design 1 tags query");

    assert_eq!(design1.len(), 2);
    assert_eq!(design1[0].0, 1);
    assert_eq!(design1[1].0, 2);

    // Design 2 should retain Satin (2) and NOT gain Flowers (1).
    let design2 = sqlx::query_as::<_, (i64,)>(
        "SELECT tag_id FROM design_tags WHERE design_id = 2 ORDER BY tag_id ASC",
    )
    .fetch_all(&pool)
    .await
    .expect("design 2 tags query");

    assert_eq!(design2.len(), 1);
    assert_eq!(design2[0].0, 2);
}

#[tokio::test]
async fn bulk_set_tags_remove_only_removes_requested_tags() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("seed design 1 tag");
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 2)")
        .execute(&pool)
        .await
        .expect("seed design 1 second tag");

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![1],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());

    // Only tag 1 removed; tag 2 stays (mixed/indeterminate tags are untouched).
    let remaining = sqlx::query_as::<_, (i64,)>(
        "SELECT tag_id FROM design_tags WHERE design_id = 1 ORDER BY tag_id ASC",
    )
    .fetch_all(&pool)
    .await
    .expect("remaining tags query");

    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].0, 2);
}

#[tokio::test]
async fn bulk_set_tags_clear_all_removes_everything() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("seed design 1 tag");
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 2)")
        .execute(&pool)
        .await
        .expect("seed design 1 second tag");

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![],
            clear_all_tags: true,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());

    let count =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM design_tags WHERE design_id = 1")
            .fetch_one(&pool)
            .await
            .expect("count query");

    assert_eq!(count, 0);
}

#[tokio::test]
async fn bulk_set_tags_add_wins_when_tag_in_both_lists() {
    let pool = test_pool().await;

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![1, 1, 2],
            tags_to_remove: vec![1],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());

    // Duplicate add ids deduplicate; tag 1 survives because add wins.
    let assigned = sqlx::query_as::<_, (i64,)>(
        "SELECT tag_id FROM design_tags WHERE design_id = 1 ORDER BY tag_id ASC",
    )
    .fetch_all(&pool)
    .await
    .expect("assigned tags query");

    assert_eq!(assigned.len(), 2);
    assert_eq!(assigned[0].0, 1);
    assert_eq!(assigned[1].0, 2);
}

#[tokio::test]
async fn bulk_set_tags_rejects_unknown_tag_id() {
    let pool = test_pool().await;

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![999],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_err());
    assert!(result
        .expect_err("expected error")
        .contains("Tag with id=999 not found."));
}

#[tokio::test]
async fn bulk_set_tags_explicit_flags_override() {
    let pool = test_pool().await;

    // Explicitly mark only image verified and stitching unverified, with no
    // tag diff at all. Flags are always written when explicitly provided.
    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: Some(true),
            stitching_tags_verified: Some(false),
        },
    )
    .await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().updated_count, 1);

    let image_checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    let stitching_checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");

    assert_eq!(image_checked, 1);
    assert_eq!(stitching_checked, 0);
}

#[tokio::test]
async fn bulk_set_tags_unchanged_domain_preserves_verification() {
    let pool = test_pool().await;

    // Pre-verify the image category; the design starts unverified for it.
    sqlx::query(
        "UPDATE designs SET image_tags_verified = 1, stitching_tags_verified = 1 WHERE id = 1",
    )
    .execute(&pool)
    .await
    .expect("pre-verify design");

    // A tag diff that only touches the stitching domain (tag 2 = Satin Stitch).
    // With `None` flags, the image flag must be preserved (not cleared).
    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![2],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());

    let image_checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    let stitching_checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");

    assert_eq!(image_checked, 1, "untouched image flag must be preserved");
    // Both flags were pre-set to 1; because the request carried no flag
    // overrides (None), the stitching flag is also preserved as-is.
    assert_eq!(
        stitching_checked, 1,
        "untouched stitching flag must be preserved"
    );
}

#[tokio::test]
async fn bulk_set_tags_no_diff_no_flags_keeps_flags_untouched() {
    let pool = test_pool().await;

    sqlx::query(
        "UPDATE designs SET image_tags_verified = 1, stitching_tags_verified = 1 WHERE id = 1",
    )
    .execute(&pool)
    .await
    .expect("pre-verify design");

    // No tag diff and no flag overrides â€” nothing is written, flags preserved.
    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());
    assert_eq!(result.unwrap().updated_count, 0);

    let image_checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    let stitching_checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");

    assert_eq!(image_checked, 1);
    assert_eq!(stitching_checked, 1);
}

#[tokio::test]
async fn bulk_set_tags_clear_all_without_flags_preserves_verification() {
    let pool = test_pool().await;

    sqlx::query(
        "UPDATE designs SET image_tags_verified = 1, stitching_tags_verified = 0 WHERE id = 1",
    )
    .execute(&pool)
    .await
    .expect("pre-verify design");

    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &[1],
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![],
            clear_all_tags: true,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await;

    assert!(result.is_ok());

    let image_checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    let stitching_checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");

    assert_eq!(
        image_checked, 1,
        "clear-all without flags must not clear image flag"
    );
    assert_eq!(stitching_checked, 0);
}

#[tokio::test]
async fn bulk_set_tags_handles_large_batch_efficiently() {
    let pool = test_pool().await;

    // Seed tag 3
    sqlx::query("INSERT INTO tags (description, tag_group) VALUES ('Roses', 'image')")
        .execute(&pool)
        .await
        .expect("seed tag 3");

    // Seed 1,000 designs
    let mut design_ids = Vec::with_capacity(1000);
    for i in 100..1100 {
        sqlx::query("INSERT INTO designs (id, filename, filepath) VALUES (?, ?, ?)")
            .bind(i)
            .bind(format!("design_{i}.pes"))
            .bind(format!("folder/design_{i}.pes"))
            .execute(&pool)
            .await
            .expect("seed design");
        design_ids.push(i);
    }

    // Seed tag 1 on the first 500 designs
    for id in &design_ids[..500] {
        sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (?, 1)")
            .bind(*id)
            .execute(&pool)
            .await
            .expect("seed initial tag");
    }

    // 1. Bulk apply across 1,000 designs:
    //    - Remove tag 1
    //    - Add tags 2 and 3
    let result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &design_ids,
        BulkApplyTagsRequest {
            tags_to_add: vec![2, 3],
            tags_to_remove: vec![1],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await
    .expect("bulk set tags across 1000 designs should succeed");

    assert_eq!(result.requested_count, 1000);
    assert_eq!(result.updated_count, 1000);

    // Verify tag 1 is completely gone from all designs
    let count_tag1 =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM design_tags WHERE tag_id = 1")
            .fetch_one(&pool)
            .await
            .expect("count tag 1");
    assert_eq!(count_tag1, 0);

    // Verify tags 2 and 3 exist on all 1,000 designs (2,000 rows in design_tags)
    let count_tags_total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM design_tags")
        .fetch_one(&pool)
        .await
        .expect("count total tags");
    assert_eq!(count_tags_total, 2000);

    // 2. Re-applying the exact same tags (no change, no flags) should be a complete no-op (updated_count = 0)
    let noop_result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &design_ids,
        BulkApplyTagsRequest {
            tags_to_add: vec![2, 3],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: None,
            stitching_tags_verified: None,
        },
    )
    .await
    .expect("noop bulk set tags should succeed");

    assert_eq!(noop_result.requested_count, 1000);
    assert_eq!(noop_result.updated_count, 0);

    // 3. Applying explicit verification flags across all 1,000 designs
    let flag_result = bulk_set_tags_for_designs_with_pool(
        &pool,
        &design_ids,
        BulkApplyTagsRequest {
            tags_to_add: vec![],
            tags_to_remove: vec![],
            clear_all_tags: false,
            image_tags_verified: Some(true),
            stitching_tags_verified: Some(true),
        },
    )
    .await
    .expect("flag bulk set tags should succeed");

    assert_eq!(flag_result.requested_count, 1000);
    assert_eq!(flag_result.updated_count, 1000);

    let verified_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM designs WHERE image_tags_verified = 1 AND stitching_tags_verified = 1 AND id >= 100",
    )
    .fetch_one(&pool)
    .await
    .expect("count verified designs");
    assert_eq!(verified_count, 1000);
}

#[tokio::test]
async fn add_and_remove_project_membership_round_trip() {
    let pool = test_pool().await;

    let add_result = add_design_to_project_with_pool(&pool, 1, 1).await;
    assert!(add_result.is_ok());

    let count_after_add = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM project_designs WHERE design_id = 1 AND project_id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("project assignment count should work");
    assert_eq!(count_after_add, 1);

    let remove_result = remove_design_from_project_with_pool(&pool, 1, 1).await;
    assert!(remove_result.is_ok());

    let count_after_remove = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM project_designs WHERE design_id = 1 AND project_id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("project assignment count should work");
    assert_eq!(count_after_remove, 0);
}

#[tokio::test]
async fn get_design_image_data_returns_data_url_when_image_exists() {
    let pool = test_pool().await;

    sqlx::query("UPDATE designs SET image_data = ?, image_type = ? WHERE id = 1")
        .bind(vec![1_u8, 2_u8, 3_u8, 4_u8])
        .bind("png")
        .execute(&pool)
        .await
        .expect("should update image data");

    let image = get_design_image_data_with_pool(&pool, 1)
        .await
        .expect("image query should succeed")
        .expect("image should exist");

    assert_eq!(image.design_id, 1);
    assert_eq!(image.image_type.as_deref(), Some("png"));
    assert!(image
        .data_url
        .as_deref()
        .unwrap_or_default()
        .starts_with("data:image/png;base64,"));
}

#[tokio::test]
async fn open_design_in_editor_returns_error_for_missing_design() {
    let pool = test_pool().await;

    let result = open_design_in_editor_with_pool(&pool, 999).await;
    assert!(result.is_err());
    assert!(result
        .expect_err("expected missing design error")
        .contains("not found"));
}

#[tokio::test]
async fn open_design_in_explorer_returns_error_for_missing_design() {
    let pool = test_pool().await;

    let result = open_design_in_explorer_with_pool(&pool, 999).await;
    assert!(result.is_err());
    assert!(result
        .expect_err("expected missing design error")
        .contains("not found"));
}

#[tokio::test]
async fn render_design_3d_preview_returns_error_when_source_file_is_missing() {
    let pool = test_pool().await;

    let result = render_design_3d_preview_with_pool(&pool, 1, true).await;
    assert!(result.is_err());
    assert!(result
        .expect_err("expected missing file error")
        .contains("not found on disk"));
}

#[tokio::test]
async fn render_design_2d_preview_returns_error_when_source_file_is_missing() {
    let pool = test_pool().await;

    let result = render_design_3d_preview_with_pool(&pool, 1, false).await;
    assert!(result.is_err());
    assert!(result
        .expect_err("expected missing file error")
        .contains("not found on disk"));
}

#[test]
fn launch_disable_parser_accepts_expected_truthy_values() {
    assert!(is_truthy("1"));
    assert!(is_truthy("true"));
    assert!(is_truthy("YES"));
    assert!(!is_truthy("no"));
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ Phase 2: Environment-dependent tests Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[test]
#[serial]
fn external_launches_disabled_returns_true_when_env_var_is_set() {
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", "true");
    assert!(external_launches_disabled());
    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    } else {
        std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    }
}

#[test]
#[serial]
fn external_launches_disabled_returns_false_when_falsy_env_var() {
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", "false");
    assert!(!external_launches_disabled());
    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    } else {
        std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    }
}

#[test]
#[serial]
fn external_launches_disabled_returns_false_when_env_var_absent() {
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    assert!(!external_launches_disabled());
    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ Phase 3: Async DB-dependent functions Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[tokio::test]
async fn ensure_design_exists_found() {
    let pool = test_pool().await;
    let result = ensure_design_exists(&pool, 1).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn ensure_design_exists_not_found() {
    let pool = test_pool().await;
    let result = ensure_design_exists(&pool, 999).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn ensure_foreign_key_exists_when_exists() {
    let pool = test_pool().await;
    let result = ensure_foreign_key_exists(&pool, "designers", Some(1), "Designer").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn ensure_foreign_key_exists_when_missing() {
    let pool = test_pool().await;
    let result = ensure_foreign_key_exists(&pool, "designers", Some(999), "Designer").await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn ensure_foreign_key_exists_none_passes() {
    let pool = test_pool().await;
    let result = ensure_foreign_key_exists(&pool, "designers", None, "Designer").await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn get_design_filepath_returns_path_for_valid_design() {
    let pool = test_pool().await;
    let result = get_design_filepath(&pool, 1).await;
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "Roses/rose.pes");
}

#[tokio::test]
async fn get_design_filepath_errors_for_missing_design() {
    let pool = test_pool().await;
    let result = get_design_filepath(&pool, 999).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn get_design_filepath_errors_for_empty_filepath() {
    let pool = test_pool().await;

    sqlx::query("INSERT INTO designs (filename, filepath) VALUES ('empty.pes', '')")
        .execute(&pool)
        .await
        .expect("should insert design with empty filepath");

    let result = get_design_filepath(&pool, 2).await;
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .contains("does not have a stored filepath"));
}

#[tokio::test]
async fn set_design_stitched_with_pool_sets_true() {
    let pool = test_pool().await;

    let result = set_design_stitched_with_pool(&pool, 1, true).await;
    assert!(result.is_ok());

    let stitched = sqlx::query_scalar::<_, i64>("SELECT is_stitched FROM designs WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("query should succeed");
    assert_eq!(stitched, 1);
}

#[tokio::test]
async fn set_design_stitched_with_pool_sets_false() {
    let pool = test_pool().await;

    let result = set_design_stitched_with_pool(&pool, 1, false).await;
    assert!(result.is_ok());

    let stitched = sqlx::query_scalar::<_, i64>("SELECT is_stitched FROM designs WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("query should succeed");
    assert_eq!(stitched, 0);
}

#[tokio::test]
async fn set_design_verification_with_pool_sets_image_true() {
    let pool = test_pool().await;

    let result = set_design_verification_with_pool(&pool, 1, Some(true), None).await;
    assert!(result.is_ok());

    let checked =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("query should succeed");
    assert_eq!(checked, 1);
}

#[tokio::test]
async fn set_design_verification_with_pool_sets_stitching_false() {
    let pool = test_pool().await;

    let result = set_design_verification_with_pool(&pool, 1, Some(true), Some(false)).await;
    assert!(result.is_ok());

    let checked =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("query should succeed");
    assert_eq!(checked, 0);
}

#[tokio::test]
async fn remove_design_tag_with_pool_removes_existing() {
    let pool = test_pool().await;

    sqlx::query(
        "UPDATE designs SET image_tags_verified = 1, stitching_tags_verified = 1 WHERE id = 1",
    )
    .execute(&pool)
    .await
    .expect("mark verified");

    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("should seed tag link");

    let result = remove_design_tag_with_pool(&pool, 1, 1).await;
    assert!(result.is_ok());

    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM design_tags WHERE design_id = 1 AND tag_id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("count should work");
    assert_eq!(count, 0);

    let image_verified =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    assert_eq!(image_verified, 0);

    let stitching_verified =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");
    assert_eq!(stitching_verified, 1);
}

#[tokio::test]
async fn remove_design_tag_with_pool_resets_stitching_tags_verified() {
    let pool = test_pool().await;

    sqlx::query(
        "UPDATE designs SET image_tags_verified = 1, stitching_tags_verified = 1 WHERE id = 1",
    )
    .execute(&pool)
    .await
    .expect("mark verified");

    // Tag 2 is in stitching group (from test_pool seed: id=2, name='Satin', tag_group='stitching')
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 2)")
        .execute(&pool)
        .await
        .expect("should seed stitching tag link");

    let result = remove_design_tag_with_pool(&pool, 1, 2).await;
    assert!(result.is_ok());

    let stitching_verified =
        sqlx::query_scalar::<_, i64>("SELECT stitching_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("stitching_tags_verified query");
    assert_eq!(stitching_verified, 0);

    let image_verified =
        sqlx::query_scalar::<_, i64>("SELECT image_tags_verified FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("image_tags_verified query");
    assert_eq!(image_verified, 1);
}

#[tokio::test]
async fn remove_design_tag_with_pool_rejects_invalid_tag_id() {
    let pool = test_pool().await;
    let result = remove_design_tag_with_pool(&pool, 1, 0).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("positive integer"));
}

#[tokio::test]
async fn remove_design_tag_with_pool_errors_for_missing_design() {
    let pool = test_pool().await;
    let result = remove_design_tag_with_pool(&pool, 999, 1).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn delete_design_without_file_removes_from_db() {
    let pool = test_pool().await;

    let result = delete_design_with_pool(&pool, 1, false).await;
    assert!(result.is_ok());

    let exists = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM designs WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("count should work");
    assert_eq!(exists, 0);
}

#[tokio::test]
async fn delete_design_errors_when_design_missing() {
    let pool = test_pool().await;
    let result = delete_design_with_pool(&pool, 999, false).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn set_design_rating_with_pool_sets_valid_rating() {
    let pool = test_pool().await;

    let result = set_design_rating_with_pool(&pool, 1, Some(4)).await;
    assert!(result.is_ok());

    let rating = sqlx::query_scalar::<_, Option<i64>>("SELECT rating FROM designs WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("query should succeed");
    assert_eq!(rating, Some(4));
}

#[tokio::test]
async fn set_design_rating_with_pool_clears_rating() {
    let pool = test_pool().await;

    sqlx::query("UPDATE designs SET rating = 3 WHERE id = 1")
        .execute(&pool)
        .await
        .expect("should set rating");

    let result = set_design_rating_with_pool(&pool, 1, None).await;
    assert!(result.is_ok());

    let rating = sqlx::query_scalar::<_, Option<i64>>("SELECT rating FROM designs WHERE id = 1")
        .fetch_one(&pool)
        .await
        .expect("query should succeed");
    assert_eq!(rating, None);
}

#[tokio::test]
async fn get_design_detail_returns_full_detail_for_existing_design() {
    let pool = test_pool().await;

    // Add design to a project and tag for a full detail response
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("should seed tag link");
    sqlx::query("INSERT INTO project_designs (project_id, design_id) VALUES (1, 1)")
        .execute(&pool)
        .await
        .expect("should seed project link");

    let detail = get_design_detail_with_pool(&pool, 1)
        .await
        .expect("query should succeed")
        .expect("detail should exist");

    assert_eq!(detail.id, 1);
    assert_eq!(detail.filename, "rose.pes");
    assert_eq!(detail.designer, "Acme Designer");
    assert_eq!(detail.source, "USB Import");
    assert_eq!(detail.hoop.as_deref(), Some("Hoop A"));
    assert_eq!(detail.notes.as_deref(), Some("old note"));
    assert!(!detail.tags.is_empty());
    assert!(!detail.projects.is_empty());
    assert!(!detail.available_projects.is_empty());
    assert!(!detail.all_tags.is_empty());
    assert!(!detail.designers.is_empty());
    assert!(!detail.sources.is_empty());
    assert!(!detail.hoops.is_empty());
}

#[tokio::test]
async fn get_design_detail_returns_none_for_missing() {
    let pool = test_pool().await;

    let detail = get_design_detail_with_pool(&pool, 999)
        .await
        .expect("query should succeed");
    assert!(detail.is_none());
}

#[tokio::test]
async fn bulk_delete_designs_empty_list() {
    let pool = test_pool().await;

    let result = bulk_delete_designs_with_pool(&pool, &[], false)
        .await
        .expect("empty list should succeed");
    assert_eq!(result.requested_count, 0);
    assert_eq!(result.deleted_count, 0);
}

#[tokio::test]
async fn bulk_delete_designs_single_design() {
    let pool = test_pool().await;

    let result = bulk_delete_designs_with_pool(&pool, &[1], false)
        .await
        .expect("single delete should succeed");
    assert_eq!(result.requested_count, 1);
    assert_eq!(result.deleted_count, 1);
}

#[tokio::test]
async fn bulk_delete_designs_exceeds_limit() {
    let pool = test_pool().await;

    let ids: Vec<i64> = (1..=201).collect();
    let result = bulk_delete_designs_with_pool(&pool, &ids, false).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("more than 200"));
}

#[tokio::test]
async fn bulk_delete_designs_deduplicates() {
    let pool = test_pool().await;

    let result = bulk_delete_designs_with_pool(&pool, &[1, 1, 1], false)
        .await
        .expect("dedup should succeed");
    assert_eq!(result.requested_count, 1);
    assert_eq!(result.deleted_count, 1);
}

#[tokio::test]
async fn update_design_metadata_rejects_invalid_fk() {
    let pool = test_pool().await;

    let result = update_design_metadata_with_pool(
        &pool,
        1,
        UpdateDesignMetadataRequest {
            notes: None,
            designer_id: Some(999),
            source_id: None,
            hoop_id: None,
        },
    )
    .await;

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ Phase 4: Filesystem-dependent tests Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[test]
#[serial]
fn derive_data_root_from_database_url_when_db_is_in_database_subfolder() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var(
        "DATABASE_URL",
        "sqlite:/tmp/test_root/Database/catalogue.db",
    );

    let root = derive_data_root_from_database_url();

    assert_eq!(root, PathBuf::from("/tmp/test_root"));

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
#[serial]
fn derive_data_root_from_database_url_when_db_is_in_non_database_folder() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var("DATABASE_URL", "sqlite:/tmp/my_data/catalogue.db");

    let root = derive_data_root_from_database_url();

    // When parent folder is not 'Database', the parent is used directly
    assert_eq!(root, PathBuf::from("/tmp/my_data"));

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
#[serial]
fn get_designs_base_path_joins_machine_embroidery_designs() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var(
        "DATABASE_URL",
        "sqlite:/tmp/test_data/Database/catalogue.db",
    );

    let base = get_designs_base_path();
    assert_eq!(
        base,
        PathBuf::from("/tmp/test_data/MachineEmbroideryDesigns")
    );

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
#[serial]
fn resolve_design_full_path_returns_designs_base_for_empty() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var(
        "DATABASE_URL",
        "sqlite:/tmp/test_data/Database/catalogue.db",
    );

    let result = resolve_design_full_path("");
    assert_eq!(
        result,
        PathBuf::from("/tmp/test_data/MachineEmbroideryDesigns")
    );

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
fn nearest_existing_folder_returns_existing_dir_when_given_dir() {
    let tmp = std::env::temp_dir().join(format!(
        "nearest-dir-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&tmp).expect("should create temp dir");

    let result = nearest_existing_folder(&tmp, &PathBuf::from("/fallback"));
    assert_eq!(result, tmp);

    let _ = std::fs::remove_dir_all(&tmp);
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ Additional coverage for open/launch suppressed paths Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[tokio::test]
#[serial]
async fn open_design_in_editor_returns_suppressed_when_launches_disabled() {
    let pool = test_pool().await;
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", "true");

    let result = open_design_in_editor_with_pool(&pool, 1).await;
    assert!(result.is_ok());
    let launch = result.unwrap();
    assert!(launch.suppressed);
    assert!(!launch.success);

    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    } else {
        std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    }
}

#[tokio::test]
#[serial]
async fn open_design_in_explorer_returns_suppressed_when_launches_disabled() {
    let pool = test_pool().await;
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", "true");

    let result = open_design_in_explorer_with_pool(&pool, 1).await;
    assert!(result.is_ok());
    let launch = result.unwrap();
    assert!(launch.suppressed);
    assert!(!launch.success);

    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    } else {
        std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    }
}

#[tokio::test]
#[serial]
async fn open_design_in_editor_returns_file_not_found_error() {
    let pool = test_pool().await;
    // Set disable to false so it proceeds past the suppressed check
    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");

    let result = open_design_in_editor_with_pool(&pool, 1).await;
    assert!(result.is_ok());
    let launch = result.unwrap();
    assert!(!launch.suppressed);
    assert!(!launch.success);
    assert!(launch.message.contains("not found on disk"));

    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    }
}

#[tokio::test]
async fn open_design_master_in_editor_returns_error_when_no_master_paired() {
    let pool = test_pool().await;
    let result = open_design_master_in_editor_with_pool(&pool, 1).await;
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .contains("does not have a paired master file"));
}

#[tokio::test]
#[serial]
async fn open_design_master_in_editor_returns_file_not_found_when_master_missing() {
    let pool = test_pool().await;
    sqlx::query("UPDATE designs SET master_filepath = 'missing/flower.eof' WHERE id = 1")
        .execute(&pool)
        .await
        .expect("update master_filepath");

    let prior = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");

    let result = open_design_master_in_editor_with_pool(&pool, 1).await;
    assert!(result.is_ok());
    let launch = result.unwrap();
    assert!(!launch.suppressed);
    assert!(!launch.success);
    assert!(launch
        .message
        .contains("Master design file was not found on disk"));

    if let Some(val) = prior {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ Additional DB error paths Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[tokio::test]
async fn set_design_stitched_errors_when_missing() {
    let pool = test_pool().await;
    let result = set_design_stitched_with_pool(&pool, 999, true).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn set_design_verification_errors_when_missing() {
    let pool = test_pool().await;
    let result = set_design_verification_with_pool(&pool, 999, Some(true), None).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn add_design_to_project_rejects_invalid_project() {
    let pool = test_pool().await;
    let result = add_design_to_project_with_pool(&pool, 1, 0).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("valid project"));
}

#[tokio::test]
async fn remove_design_from_project_rejects_invalid_project() {
    let pool = test_pool().await;
    let result = remove_design_from_project_with_pool(&pool, 1, 0).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("valid project"));
}

#[tokio::test]
async fn update_design_metadata_rejects_invalid_hoop() {
    let pool = test_pool().await;

    let result = update_design_metadata_with_pool(
        &pool,
        1,
        UpdateDesignMetadataRequest {
            notes: None,
            designer_id: None,
            source_id: None,
            hoop_id: Some(999),
        },
    )
    .await;

    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
async fn set_design_tags_rejects_non_positive_tag_id() {
    let pool = test_pool().await;

    let result = set_design_tags_with_pool(&pool, 1, vec![0], None, None).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("positive integer"));
}

#[tokio::test]
async fn get_design_image_data_returns_no_data_url_when_no_image() {
    let pool = test_pool().await;

    let result = get_design_image_data_with_pool(&pool, 1)
        .await
        .expect("query should succeed");
    // Design 1 exists but has no image data seeded Ã¢â‚¬â€ returns Some with data_url=None
    let image_data = result.expect("should return Some for existing design");
    assert!(image_data.data_url.is_none());
    assert!(image_data.image_type.is_none());
}

#[tokio::test]
async fn bulk_verify_empty_list_returns_zero_works() {
    let pool = test_pool().await;

    // Test tauri command logic indirectly through design update
    let result = bulk_delete_designs_with_pool(&pool, &[], false).await;
    assert!(result.is_ok());
    let res = result.unwrap();
    assert_eq!(res.requested_count, 0);
}

#[tokio::test]
async fn add_design_to_project_with_missing_project_errors() {
    let pool = test_pool().await;

    let result = add_design_to_project_with_pool(&pool, 1, 999).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[test]
#[serial]
fn resolve_design_full_path_for_med_prefixed_path() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var(
        "DATABASE_URL",
        "sqlite:/tmp/test_data/Database/catalogue.db",
    );

    let result = resolve_design_full_path("MachineEmbroideryDesigns/Roses/rose.pes");
    assert_eq!(
        result,
        PathBuf::from("/tmp/test_data/MachineEmbroideryDesigns/Roses/rose.pes")
    );

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

#[test]
#[serial]
fn resolve_design_full_path_for_relative_path() {
    let prior = std::env::var("DATABASE_URL").ok();
    std::env::set_var(
        "DATABASE_URL",
        "sqlite:/tmp/test_data/Database/catalogue.db",
    );

    let result = resolve_design_full_path("Roses/rose.pes");
    assert_eq!(
        result,
        PathBuf::from("/tmp/test_data/MachineEmbroideryDesigns/Roses/rose.pes")
    );

    if let Some(val) = prior {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ parse_general_search_groups additional coverage Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[test]
fn parse_general_search_groups_empty_returns_empty() {
    let groups = parse_general_search_groups("");
    assert!(groups.is_empty());
}

#[test]
fn parse_general_search_groups_whitespace_returns_empty() {
    let groups = parse_general_search_groups("   ");
    assert!(groups.is_empty());
}

#[test]
fn parse_general_search_groups_single_word() {
    let groups = parse_general_search_groups("rose");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].len(), 1);
    assert_eq!(groups[0][0].text, "rose");
}

#[test]
fn parse_general_search_groups_multiple_ors() {
    let groups = parse_general_search_groups("cat OR dog OR bird");
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0][0].text, "cat");
    assert_eq!(groups[1][0].text, "dog");
    assert_eq!(groups[2][0].text, "bird");
}

#[test]
fn parse_general_search_groups_trailing_or_is_skipped() {
    let groups = parse_general_search_groups("hello OR ");
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0][0].text, "hello");
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ bulk_delete with delete_files=true (trash errors collected) Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[tokio::test]
async fn bulk_delete_with_delete_files_errors_when_file_not_found() {
    let pool = test_pool().await;

    // Design 1 has filepath 'Roses/rose.pes' which doesn't exist on disk
    let result = bulk_delete_designs_with_pool(&pool, &[1], true)
        .await
        .expect("bulk delete should not fail even with file errors");
    assert_eq!(result.deleted_count, 1);
    assert!(result.files_trashed == 0);
    // Should report error about file not found
    assert!(!result.errors.is_empty());
    assert!(result.errors[0].contains("not found on disk"));
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ generate_preview is external Ã¢â‚¬â€ just document the gap Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ push_general_search_clause Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[test]
fn push_general_search_clause_adds_file_and_tag_and_folder_search() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let tokens = vec![GeneralSearchToken {
        text: "rose".to_string(),
        pattern: "%rose%".to_string(),
        phrase: false,
        exclude: false,
        is_extension: false,
        extension: None,
    }];
    let groups = vec![tokens];

    push_general_search_clause(&mut builder, true, true, true, &groups);

    let sql = builder.sql();
    // When both file and folder are searched with an unanchored non-extension
    // pattern (`%rose%`), filename is collapsed into filepath so SQLite uses
    // the compact `ix_designs_filepath_lower` covering index.
    assert!(!sql.as_str().contains("LOWER(d.filename) LIKE"));
    assert!(sql.as_str().contains("design_tags"));
    assert!(sql.as_str().contains("LOWER(tags.description) LIKE"));
    // Folder search matches the canonical relative filepath directly.
    assert!(sql.as_str().contains("LOWER(d.filepath) LIKE"));
    assert!(sql.as_str().contains("LIKE "));
    // Tags + collapsed filepath = 2 LIKE predicates.
    assert_eq!(sql.as_str().matches("LIKE ").count(), 2);
}

#[test]
fn push_general_search_clause_with_exclusion_adds_not() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let tokens = vec![GeneralSearchToken {
        text: "applique".to_string(),
        pattern: "%applique%".to_string(),
        phrase: false,
        exclude: true,
        is_extension: false,
        extension: None,
    }];
    let groups = vec![tokens];

    push_general_search_clause(&mut builder, true, false, false, &groups);

    let sql = builder.sql();
    assert!(sql.as_str().contains("NOT ("));
    assert!(sql.as_str().contains("LOWER(d.filename) LIKE"));
    assert!(sql.as_str().contains(")"));
}

#[test]
fn push_general_search_clause_parenthesises_each_token() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let tokens = vec![
        GeneralSearchToken {
            text: "cake".to_string(),
            pattern: "%cake%".to_string(),
            phrase: false,
            exclude: false,
            is_extension: false,
            extension: None,
        },
        GeneralSearchToken {
            text: "3".to_string(),
            pattern: "%3%".to_string(),
            phrase: false,
            exclude: false,
            is_extension: false,
            extension: None,
        },
    ];
    let groups = vec![tokens];

    push_general_search_clause(&mut builder, true, false, false, &groups);

    let sql = builder.sql();
    // Each token clause must be wrapped, otherwise the token's internal
    // `file OR tags OR folder` alternatives are re-associated by SQLite's
    // operator precedence and `word1 word2` behaves as `word1 OR word2`.
    assert!(
        sql.as_str().contains(") AND ("),
        "expected parenthesised token clauses, got: {}",
        sql.as_str()
    );
}

#[test]
fn push_general_search_clause_with_or_groups_uses_or_between_groups() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let group_a = vec![GeneralSearchToken {
        text: "rose".to_string(),
        pattern: "%rose%".to_string(),
        phrase: false,
        exclude: false,
        is_extension: false,
        extension: None,
    }];
    let group_b = vec![GeneralSearchToken {
        text: "hus".to_string(),
        pattern: "%.hus".to_string(),
        phrase: false,
        exclude: false,
        is_extension: true,
        extension: Some("hus".to_string()),
    }];
    let groups = vec![group_a, group_b];

    push_general_search_clause(&mut builder, true, false, false, &groups);

    let sql = builder.sql();
    assert!(sql.as_str().contains(" OR "));
    // Each group adds a LIKE placeholder for the file search.
    assert!(sql.as_str().matches("LOWER(d.filename) LIKE").count() >= 2);
    // Group B is an extension token, so it includes the EXISTS subquery on design_files.
    assert!(sql.as_str().contains(
        "EXISTS (SELECT 1 FROM design_files df WHERE df.design_id = d.id AND df.extension ="
    ));
}

#[test]
fn push_general_search_clause_empty_groups_is_noop() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let original = builder.sql().as_str().to_string();
    push_general_search_clause(&mut builder, true, true, true, &[]);
    assert_eq!(builder.sql().as_str(), original.as_str());
}

#[tokio::test]
async fn library_folder_sql_expr_is_passthrough_on_canonical_filepath() {
    let pool = test_pool().await;
    let expr = library_folder_sql_expr("filepath");
    let cases = [
        // Stored filepaths are canonical library-relative paths with no
        // MachineEmbroideryDesigns container, so the expression is a passthrough.
        ("Sig/rose.pes", "Sig/rose.pes"),
        ("A/B/file.pes", "A/B/file.pes"),
        ("rose.pes", "rose.pes"),
        ("Flowers/Roses/my design.pes", "Flowers/Roses/my design.pes"),
    ];
    for (input, expected) in cases {
        let mut builder = QueryBuilder::<Sqlite>::new("SELECT ");
        builder.push(&expr);
        builder.push(" AS folder FROM (SELECT ? AS filepath)");
        let row = builder
            .build()
            .bind(input)
            .fetch_one(&pool)
            .await
            .expect("folder query should run");
        let folder: String = sqlx::Row::get(&row, "folder");
        assert_eq!(folder, expected, "folder for {input}");
    }
}

#[tokio::test]
async fn folder_only_search_does_not_false_match_on_root_container() {
    let pool = test_pool().await;
    sqlx::query("INSERT INTO designs (filename, filepath) VALUES ('rose.pes', 'Sig/rose.pes')")
        .execute(&pool)
        .await
        .expect("seed sig design");
    sqlx::query("INSERT INTO designs (filename, filepath) VALUES ('lily.pes', 'Other/lily.pes')")
        .execute(&pool)
        .await
        .expect("seed other design");

    // "Sig" only appears as a subfolder name; it must not match every design via
    // the "deSigns" substring inside the MachineEmbroideryDesigns container.
    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            q: Some("sig".to_string()),
            search_file_name: Some(false),
            search_tags: Some(false),
            search_folder_name: Some(true),
            page: Some(1),
            page_size: Some(10),
            ..Default::default()
        }),
    )
    .await
    .expect("sig search should succeed");

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].filename, "rose.pes");

    // "design" is a substring of MachineEmbroideryDesigns but names no subfolder
    // here, so a folder-only search must return nothing.
    let none = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            q: Some("design".to_string()),
            search_file_name: Some(false),
            search_tags: Some(false),
            search_folder_name: Some(true),
            page: Some(1),
            page_size: Some(10),
            ..Default::default()
        }),
    )
    .await
    .expect("design search should succeed");
    assert_eq!(none.total, 0);
}

#[tokio::test]
async fn glob_wildcard_search_prefix_suffix_and_extension() {
    let pool = test_pool().await;
    let rows = [
        ("Sig4Rose.pes", "/MachineEmbroideryDesigns/Sig/Sig4Rose.pes"),
        ("Sig4Lily.pes", "/MachineEmbroideryDesigns/Sig/Sig4Lily.pes"),
        (
            "OtherSig4.pes",
            "/MachineEmbroideryDesigns/Sig/OtherSig4.pes",
        ),
        ("RoseSig4", "/MachineEmbroideryDesigns/Sig/RoseSig4"),
        ("rose.hus", "/MachineEmbroideryDesigns/Ext/rose.hus"),
    ];
    for (filename, filepath) in rows {
        sqlx::query("INSERT INTO designs (filename, filepath) VALUES (?, ?)")
            .bind(filename)
            .bind(filepath)
            .execute(&pool)
            .await
            .expect("seed design");
    }

    let run_search = |q: &str| {
        get_designs_page_with_pool(
            &pool,
            Some(GetDesignsPayload {
                q: Some(q.to_string()),
                search_file_name: Some(true),
                search_tags: Some(false),
                search_folder_name: Some(false),
                page: Some(1),
                page_size: Some(10),
                ..Default::default()
            }),
        )
    };

    // Bare term: substring match (Sig4Rose, Sig4Lily, OtherSig4, RoseSig4).
    let all = run_search("Sig4").await.expect("search should succeed");
    assert_eq!(all.total, 4);

    // Trailing '*': starts with "Sig4" -> only Sig4Rose, Sig4Lily.
    let prefix = run_search("Sig4*").await.expect("search should succeed");
    assert_eq!(prefix.total, 2);
    let names: Vec<&str> = prefix.items.iter().map(|i| i.filename.as_str()).collect();
    assert!(names.contains(&"Sig4Rose.pes"));
    assert!(names.contains(&"Sig4Lily.pes"));
    assert!(!names.contains(&"OtherSig4.pes"));

    // Leading '*': ends with "Sig4" -> only RoseSig4.
    let suffix = run_search("*Sig4").await.expect("search should succeed");
    assert_eq!(suffix.total, 1);
    assert_eq!(suffix.items[0].filename, "RoseSig4");

    // '*.hus': ends with the ".hus" extension -> only rose.hus.
    let ext = run_search("*.hus").await.expect("search should succeed");
    assert_eq!(ext.total, 1);
    assert_eq!(ext.items[0].filename, "rose.hus");
}

#[test]
fn push_general_search_clause_and_between_tokens_within_group() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let tokens = vec![
        GeneralSearchToken {
            text: "rose".to_string(),
            pattern: "%rose%".to_string(),
            phrase: false,
            exclude: false,
            is_extension: false,
            extension: None,
        },
        GeneralSearchToken {
            text: "satin".to_string(),
            pattern: "%satin%".to_string(),
            phrase: false,
            exclude: false,
            is_extension: false,
            extension: None,
        },
    ];
    let groups = vec![tokens];

    push_general_search_clause(&mut builder, true, false, false, &groups);

    let sql = builder.sql();
    assert!(sql.as_str().contains(" AND "));
    assert!(sql.as_str().matches("LOWER(d.filename) LIKE").count() >= 2);
}

#[test]
fn push_general_search_clause_compound_filename_queries_design_files_by_pattern() {
    let mut builder = QueryBuilder::<Sqlite>::new("SELECT * FROM designs");
    let tokens = vec![GeneralSearchToken {
        text: "Cake 3.jef".to_string(),
        pattern: "%cake 3.jef%".to_string(),
        phrase: false,
        exclude: false,
        is_extension: false,
        extension: Some("jef".to_string()),
    }];
    let groups = vec![tokens];

    push_general_search_clause(&mut builder, true, false, false, &groups);

    let sql = builder.sql();
    assert!(sql.as_str().contains("EXISTS (SELECT 1 FROM design_files df WHERE df.design_id = d.id AND LOWER(df.filename) LIKE"));
}

#[tokio::test]
async fn search_finds_designs_by_sibling_extension_and_compound_filename() {
    let pool = test_pool().await;

    // Design primary is Cake.pes, but has sibling Cake.jef and master Cake.eof
    let design_id: i64 = sqlx::query_scalar(
        "INSERT INTO designs (filename, filepath) VALUES ('Cake.pes', '/Designs/Cake.pes') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .expect("insert design");

    sqlx::query(
        "INSERT INTO design_files (design_id, filepath, filename, extension, file_type, is_primary) \
         VALUES (?, '/Designs/Cake.pes', 'Cake.pes', 'pes', 'stitch', 1)",
    )
    .bind(design_id)
    .execute(&pool)
    .await
    .expect("insert pes design_file");

    sqlx::query(
        "INSERT INTO design_files (design_id, filepath, filename, extension, file_type, is_primary) \
         VALUES (?, '/Designs/Cake.jef', 'Cake.jef', 'jef', 'stitch', 0)",
    )
    .bind(design_id)
    .execute(&pool)
    .await
    .expect("insert jef design_file");

    sqlx::query(
        "INSERT INTO design_files (design_id, filepath, filename, extension, file_type, is_primary) \
         VALUES (?, '/Designs/Cake.eof', 'Cake.eof', 'eof', 'master', 0)",
    )
    .bind(design_id)
    .execute(&pool)
    .await
    .expect("insert eof design_file");

    let run_search = |q: &str| {
        get_designs_page_with_pool(
            &pool,
            Some(GetDesignsPayload {
                q: Some(q.to_string()),
                search_file_name: Some(true),
                search_tags: Some(false),
                search_folder_name: Some(false),
                page: Some(1),
                page_size: Some(10),
                ..Default::default()
            }),
        )
    };

    // 1. Wildcard extension matches sibling JEF
    let res_wildcard = run_search("*.jef").await.expect("search *.jef");
    assert_eq!(res_wildcard.total, 1);
    assert_eq!(res_wildcard.items[0].filename, "Cake.pes");

    // 2. Dotted extension matches sibling JEF
    let res_dot = run_search(".jef").await.expect("search .jef");
    assert_eq!(res_dot.total, 1);
    assert_eq!(res_dot.items[0].filename, "Cake.pes");

    // 3. Bare unambiguous extension matches sibling JEF
    let res_bare = run_search("jef").await.expect("search jef");
    assert_eq!(res_bare.total, 1);
    assert_eq!(res_bare.items[0].filename, "Cake.pes");

    // 4. Compound filename matches sibling JEF
    let res_compound = run_search("Cake.jef").await.expect("search Cake.jef");
    assert_eq!(res_compound.total, 1);
    assert_eq!(res_compound.items[0].filename, "Cake.pes");

    // 5. Master file extension matches sibling EOF
    let res_master = run_search("*.eof").await.expect("search *.eof");
    assert_eq!(res_master.total, 1);
    assert_eq!(res_master.items[0].filename, "Cake.pes");

    // 6. Non-existent format returns 0
    let res_dst = run_search("*.dst").await.expect("search *.dst");
    assert_eq!(res_dst.total, 0);

    // 7. Ambiguous format ("art") typed bare does not match as an extension
    let res_art = run_search("art").await.expect("search art");
    assert_eq!(res_art.total, 0);
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ recommend_hoop_for_design Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[tokio::test]
async fn recommend_hoop_selects_smallest_fitting_hoop() {
    let pool = test_pool().await;
    sqlx::query("INSERT INTO hoops (name, max_width_mm, max_height_mm) VALUES ('Small', 50, 40)")
        .execute(&pool)
        .await
        .expect("insert small hoop");
    sqlx::query("INSERT INTO hoops (name, max_width_mm, max_height_mm) VALUES ('Large', 200, 200)")
        .execute(&pool)
        .await
        .expect("insert large hoop");

    let result =
        crate::services::design_metadata::recommend_hoop_for_design(&pool, Some(40), Some(35))
            .await
            .expect("hoop recommendation should succeed");

    // Small (50x40) fits 40x35; should be chosen over Large (200x200)
    assert!(result.is_some());
    let name = sqlx::query_scalar::<_, String>("SELECT name FROM hoops WHERE id = ?")
        .bind(result.unwrap())
        .fetch_one(&pool)
        .await
        .expect("hoop name query");
    assert_eq!(name, "Small");
}

#[tokio::test]
async fn recommend_hoop_tries_rotated_orientation() {
    let pool = test_pool().await;
    // 60 wide x 30 tall: fits Small (50x40) rotated (40 wide x 50 tall needed)
    // Actually design 60x30 -> needs 60 wide. Little (70x20) won't fit.
    // To prove rotation: insert hoop that fits when the design is rotated 90Ã‚Â°.
    // Design 60x30 -> rotated 30x60. Need a hoop >= 30 wide, >= 60 tall.
    sqlx::query("INSERT INTO hoops (name, max_width_mm, max_height_mm) VALUES ('Tall', 30, 70)")
        .execute(&pool)
        .await
        .expect("insert tall hoop");

    let result =
        crate::services::design_metadata::recommend_hoop_for_design(&pool, Some(60), Some(30))
            .await
            .expect("hoop recommendation should succeed");

    // Only Tall (30x70) fits either orientation: width=60 fails (30<60),
    // but rotated width=30,height=60 Ã¢â€ â€™ 30>=30 and 70>=60 passes.
    assert!(result.is_some());
    let name = sqlx::query_scalar::<_, String>("SELECT name FROM hoops WHERE id = ?")
        .bind(result.unwrap())
        .fetch_one(&pool)
        .await
        .expect("hoop name query");
    assert_eq!(name, "Tall");
}

#[tokio::test]
async fn recommend_hoop_returns_none_when_no_hoop_fits() {
    let pool = test_pool().await;
    sqlx::query("INSERT INTO hoops (name, max_width_mm, max_height_mm) VALUES ('Tiny', 5, 5)")
        .execute(&pool)
        .await
        .expect("insert tiny hoop");

    // Use dimensions larger than ALL seeded hoops (Hoop A is 126x126),
    // so no hoop fits in either orientation.
    let result =
        crate::services::design_metadata::recommend_hoop_for_design(&pool, Some(300), Some(300))
            .await
            .expect("hoop recommendation should succeed");
    assert!(result.is_none());
}

#[tokio::test]
async fn recommend_hoop_returns_none_when_dimensions_missing() {
    let pool = test_pool().await;
    let result = crate::services::design_metadata::recommend_hoop_for_design(&pool, None, Some(10))
        .await
        .expect("hoop recommendation should succeed");
    assert!(result.is_none());

    let result = crate::services::design_metadata::recommend_hoop_for_design(&pool, Some(10), None)
        .await
        .expect("hoop recommendation should succeed");
    assert!(result.is_none());
}

// Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬ normalize_windows_explorer_target (Windows-only) Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬Ã¢â€â‚¬

#[cfg(target_os = "windows")]
#[test]
fn normalize_windows_explorer_target_strips_verbatim_unc_prefix() {
    let result = crate::paths::normalize_windows_explorer_target(&PathBuf::from(
        r"\\?\UNC\server\share\file.pes",
    ));
    assert_eq!(result.to_string_lossy(), r"\\server\share\file.pes");
}

#[cfg(target_os = "windows")]
#[test]
fn normalize_windows_explorer_target_strips_verbatim_local_prefix() {
    let result =
        crate::paths::normalize_windows_explorer_target(&PathBuf::from(r"\\?\C:\data\file.pes"));
    assert_eq!(result.to_string_lossy(), r"C:\data\file.pes");
}

#[cfg(target_os = "windows")]
#[test]
fn normalize_windows_explorer_target_converts_forward_slashes() {
    let result =
        crate::paths::normalize_windows_explorer_target(&PathBuf::from("C:/data/file.pes"));
    assert_eq!(result.to_string_lossy(), r"C:\data\file.pes");
}

// ---------------------------------------------------------------------------
// push_browse_filters - all filter branches via get_designs_page_with_pool
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_designs_page_with_pool_applies_all_filter_types() {
    let pool = test_pool().await;

    // rose.pes is id 1 (seeded). Add a design matching every filter type.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, designer_id, source_id, hoop_id, is_stitched, image_tags_verified, stitching_tags_verified, rating) \
         VALUES ('flower.pes', 'Folder/flower.pes', 1, 1, 1, 1, 0, 0, 5)",
    )
    .execute(&pool)
    .await
    .expect("seed design");
    let flower_id: i64 = sqlx::query_scalar("SELECT id FROM designs WHERE filename = 'flower.pes'")
        .fetch_one(&pool)
        .await
        .expect("read design id");
    // Flowers (tag 1) is image group, Satin Stitch (tag 2) is stitching group.
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (?, 1), (?, 2)")
        .bind(flower_id)
        .bind(flower_id)
        .execute(&pool)
        .await
        .expect("seed design tags");

    let result = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            q: Some("flower".to_string()),
            search_file_name: Some(true),
            search_tags: Some(true),
            search_folder_name: Some(true),
            unverified_only: Some(true),
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                designer_filters: Some(vec!["Acme Designer".to_string()]),
                image_tag_filters: Some(vec!["Flowers".to_string()]),
                stitching_tag_filters: Some(vec!["Satin Stitch".to_string()]),
                source_filters: Some(vec!["USB Import".to_string()]),
                hoop_size: Some("Hoop A".to_string()),
                min_rating: Some(4),
                stitched_status: Some("yes".to_string()),
                needs_attention: Some("off".to_string()),
                ..Default::default()
            }),
            page: Some(1),
            page_size: Some(50),
            sort_by: Some("filename".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("filtered browse query should succeed");

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].filename, "flower.pes");
}

#[tokio::test]
async fn browse_verification_filters_return_matching_designs() {
    let pool = test_pool().await;

    sqlx::query(
        "INSERT INTO designs (filename, filepath, image_tags_verified, stitching_tags_verified) VALUES \
         ('fully_verified.pes', 'F/fully_verified.pes', 1, 1), \
         ('image_only.pes', 'F/image_only.pes', 1, 0), \
         ('stitching_only.pes', 'F/stitching_only.pes', 0, 1), \
         ('neither_verified.pes', 'F/neither_verified.pes', 0, 0)",
    )
    .execute(&pool)
    .await
    .expect("seed verification test designs");

    // 1. Overall verified
    let verified = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            verification_status: Some("verified".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query verified");
    let verified_names: Vec<String> = verified.items.into_iter().map(|d| d.filename).collect();
    assert_eq!(verified_names, vec!["fully_verified.pes"]);

    // 2. Overall partial
    let partial = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            verification_status: Some("partial".to_string()),
            sort_by: Some("filename".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query partial");
    let partial_names: Vec<String> = partial.items.into_iter().map(|d| d.filename).collect();
    assert_eq!(partial_names, vec!["image_only.pes", "stitching_only.pes"]);

    // 3. Granular image verified
    let img_verified = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                image_tag_verification: Some("verified".to_string()),
                ..Default::default()
            }),
            sort_by: Some("filename".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query image verified");
    let img_verified_names: Vec<String> =
        img_verified.items.into_iter().map(|d| d.filename).collect();
    assert_eq!(
        img_verified_names,
        vec!["fully_verified.pes", "image_only.pes"]
    );

    // 4. Granular stitching verified
    let stitch_verified = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                stitching_tag_verification: Some("verified".to_string()),
                ..Default::default()
            }),
            sort_by: Some("filename".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query stitching verified");
    let stitch_verified_names: Vec<String> = stitch_verified
        .items
        .into_iter()
        .map(|d| d.filename)
        .collect();
    assert_eq!(
        stitch_verified_names,
        vec!["fully_verified.pes", "stitching_only.pes"]
    );
}

#[tokio::test]
async fn browse_needs_attention_filter_returns_only_designs_without_preview() {
    let pool = test_pool().await;

    // A design WITH a stored preview must be excluded by the filter.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, image_data, image_type, date_added, is_master_only) \
         VALUES ('with_preview.pes', 'Folder/with_preview.pes', X'89504E47', '2d', DATE('now'), 0)",
    )
    .execute(&pool)
    .await
    .expect("seed design with preview");

    // A stitch design WITHOUT a preview (cannot be drawn).
    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, is_master_only) \
         VALUES ('no_preview.pes', 'Folder/no_preview.pes', DATE('now'), 0)",
    )
    .execute(&pool)
    .await
    .expect("seed design without preview");

    // A master-only design without associated stitch file.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, is_master_only) \
         VALUES ('master_only.art', 'Folder/master_only.art', DATE('now'), 1)",
    )
    .execute(&pool)
    .await
    .expect("seed master-only design");

    // A stitch design that failed preview generation because it exceeds hoop boundaries.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, is_master_only, preview_error) \
         VALUES ('oversized.pes', 'Folder/oversized.pes', DATE('now'), 0, 'design_exceeds_hoop')",
    )
    .execute(&pool)
    .await
    .expect("seed oversized design");

    // 1. "all" mode matches rose.pes (no preview), no_preview.pes, master_only.art, and oversized.pes.
    let result_all = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                needs_attention: Some("all".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("browse needs-attention all query should succeed");

    assert_eq!(result_all.total, 4);
    let filenames_all: Vec<&str> = result_all
        .items
        .iter()
        .map(|item| item.filename.as_str())
        .collect();
    assert!(filenames_all.contains(&"rose.pes"));
    assert!(filenames_all.contains(&"no_preview.pes"));
    assert!(filenames_all.contains(&"master_only.art"));
    assert!(filenames_all.contains(&"oversized.pes"));
    assert!(!filenames_all.contains(&"with_preview.pes"));

    // 2. "cannot_draw" mode matches stitch designs with missing previews (rose.pes, no_preview.pes, and oversized.pes).
    let result_cannot_draw = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                needs_attention: Some("cannot_draw".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("browse needs-attention cannot_draw query should succeed");

    assert_eq!(result_cannot_draw.total, 3);
    let filenames_cannot_draw: Vec<&str> = result_cannot_draw
        .items
        .iter()
        .map(|item| item.filename.as_str())
        .collect();
    assert!(filenames_cannot_draw.contains(&"rose.pes"));
    assert!(filenames_cannot_draw.contains(&"no_preview.pes"));
    assert!(filenames_cannot_draw.contains(&"oversized.pes"));
    assert!(!filenames_cannot_draw.contains(&"master_only.art"));
    assert!(!filenames_cannot_draw.contains(&"with_preview.pes"));

    // 3. "master_only" mode matches only is_master_only = 1.
    let result_master_only = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                needs_attention: Some("master_only".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("browse needs-attention master_only query should succeed");

    assert_eq!(result_master_only.total, 1);
    assert_eq!(result_master_only.items[0].filename, "master_only.art");

    // 4. "exceeds_hoop" mode matches only designs with preview_error = 'design_exceeds_hoop'.
    let result_exceeds_hoop = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                needs_attention: Some("exceeds_hoop".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("browse needs-attention exceeds_hoop query should succeed");

    assert_eq!(result_exceeds_hoop.total, 1);
    assert_eq!(result_exceeds_hoop.items[0].filename, "oversized.pes");
}

#[tokio::test]
async fn browse_needs_attention_master_only_uses_index_search_and_cannot_draw_uses_partial_index() {
    let pool = test_pool().await;

    sqlx::query("CREATE INDEX IF NOT EXISTS ix_designs_is_master_only ON designs(is_master_only)")
        .execute(&pool)
        .await
        .expect("create ix_designs_is_master_only");
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS ix_designs_image_data_null ON designs(id) WHERE image_data IS NULL",
    )
    .execute(&pool)
    .await
    .expect("create ix_designs_image_data_null");
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS ix_designs_filename ON designs(filename COLLATE NOCASE)",
    )
    .execute(&pool)
    .await
    .expect("create ix_designs_filename");

    // Verify `master_only` COUNT and page queries both SEARCH via `ix_designs_is_master_only`
    // rather than scanning the full `designs` table.
    let master_payload = GetDesignsPayload {
        additional_filters: Some(BrowseAdditionalFiltersPayload {
            needs_attention: Some("master_only".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };

    let mut count_qb = sqlx::QueryBuilder::<sqlx::Sqlite>::new(
        "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM designs d",
    );
    push_browse_filters(&mut count_qb, &master_payload);
    let count_plan: Vec<(i64, i64, i64, String)> = count_qb
        .build_query_as()
        .fetch_all(&pool)
        .await
        .expect("explain master_only count");
    assert!(
        count_plan.iter().any(|(_, _, _, detail)| {
            detail.contains("SEARCH") && detail.contains("ix_designs_is_master_only")
        }),
        "master_only COUNT should SEARCH via ix_designs_is_master_only, got: {count_plan:?}"
    );

    let sort_clause = browse_sort_clause(None, None);
    let mut page_qb =
        sqlx::QueryBuilder::<sqlx::Sqlite>::new("EXPLAIN QUERY PLAN SELECT d.id FROM designs d");
    push_browse_filters(&mut page_qb, &master_payload);
    page_qb.push(" ORDER BY ");
    page_qb.push(sort_clause.as_str());
    page_qb.push(" LIMIT 50 OFFSET 0");
    let page_plan: Vec<(i64, i64, i64, String)> = page_qb
        .build_query_as()
        .fetch_all(&pool)
        .await
        .expect("explain master_only page");
    assert!(
        page_plan.iter().any(|(_, _, _, detail)| {
            detail.contains("SEARCH") && detail.contains("ix_designs_is_master_only")
        }),
        "master_only page query should SEARCH via ix_designs_is_master_only, got: {page_plan:?}"
    );

    // Verify `cannot_draw` still uses the partial index `ix_designs_image_data_null`
    // instead of scanning all `is_master_only = 0` rows.
    let cannot_draw_payload = GetDesignsPayload {
        additional_filters: Some(BrowseAdditionalFiltersPayload {
            needs_attention: Some("cannot_draw".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut cannot_draw_qb = sqlx::QueryBuilder::<sqlx::Sqlite>::new(
        "EXPLAIN QUERY PLAN SELECT COUNT(*) FROM designs d",
    );
    push_browse_filters(&mut cannot_draw_qb, &cannot_draw_payload);
    let cannot_draw_plan: Vec<(i64, i64, i64, String)> = cannot_draw_qb
        .build_query_as()
        .fetch_all(&pool)
        .await
        .expect("explain cannot_draw count");
    assert!(
        cannot_draw_plan
            .iter()
            .any(|(_, _, _, detail)| detail.contains("ix_designs_image_data_null")),
        "cannot_draw should use ix_designs_image_data_null, got: {cannot_draw_plan:?}"
    );
}

// ---------------------------------------------------------------------------
// classify_tag_ids
// ---------------------------------------------------------------------------

#[tokio::test]
async fn classify_tag_ids_splits_image_and_stitching_tags() {
    let pool = test_pool().await;
    // Flowers (id 1) is the image group, Satin Stitch (id 2) is stitching.
    let (image_ids, stitching_ids) = classify_tag_ids(&pool, &[1, 2])
        .await
        .expect("classify tag ids");
    assert_eq!(image_ids, vec![1]);
    assert_eq!(stitching_ids, vec![2]);
}

// ---------------------------------------------------------------------------
// Tauri command wrapper tests (via tauri::test::mock_app)
// ---------------------------------------------------------------------------

/// Build a minimal AppState backed by an in-memory SQLite pool.
fn command_app_state(pool: SqlitePool) -> AppState {
    let tmp_dir = std::env::temp_dir().join("designs-route-command-test");
    std::fs::create_dir_all(&tmp_dir).ok();
    AppState {
        db: crate::PoolHolder::new(pool),
        database_status: std::sync::RwLock::new(crate::DatabaseStatus {
            status: crate::DatabaseStatusKind::Connected,
            configured_data_root: Some(tmp_dir.clone().to_string_lossy().to_string()),
            database_path: Some(
                tmp_dir
                    .join("Database")
                    .join("test.db")
                    .to_string_lossy()
                    .to_string(),
            ),
            embroidery_dir: Some(
                tmp_dir
                    .join("MachineEmbroideryDesigns")
                    .to_string_lossy()
                    .to_string(),
            ),
            data_root_missing: false,
            error_message: None,
        }),
        paths: crate::paths::AppPaths {
            mode: crate::paths::ExecutionMode::Installed,
            data_root: tmp_dir.clone(),
            embroidery_designs_dir: tmp_dir.join("MachineEmbroideryDesigns"),
            database_dir: tmp_dir.join("Database"),
            database_path: tmp_dir.join("Database").join("test.db"),
            log_dir: tmp_dir.join("logs"),
        },
        log_guard: crate::logging::LogGuard::dummy_for_test(),
        shutdown_requested: AtomicBool::new(false),
        maintenance_running: AtomicBool::new(false),
        migration_running: AtomicBool::new(false),
        migration_cancel_requested: std::sync::Arc::new(AtomicBool::new(false)),
        restore_in_progress: AtomicBool::new(false),
        tasks: crate::TaskCoordinator::default(),
    }
}

#[tokio::test]
async fn command_get_projects_for_browse_returns_seeded_projects() {
    let pool = test_pool().await;
    let app = tauri::test::mock_app();
    app.manage(command_app_state(pool));
    let state = app.state::<AppState>();
    let projects = get_projects_for_browse(state).await.expect("get projects");
    assert_eq!(projects.len(), 2); // Summer Quilt + Gift Ideas
}

#[tokio::test]
async fn command_get_tags_for_browse_returns_seeded_tags() {
    let pool = test_pool().await;
    let app = tauri::test::mock_app();
    app.manage(command_app_state(pool));
    let state = app.state::<AppState>();
    let tags = get_tags_for_browse(state).await.expect("get tags");
    assert_eq!(tags.len(), 2); // Flowers + Satin Stitch
}

#[tokio::test]
async fn command_bulk_add_designs_to_project_adds_designs() {
    let pool = test_pool().await;
    let app = tauri::test::mock_app();
    app.manage(command_app_state(pool.clone()));
    let state = app.state::<AppState>();
    let result = bulk_add_designs_to_project(state, 1, vec![1])
        .await
        .expect("bulk add");
    assert_eq!(result.project_id, 1);
    assert_eq!(result.requested_count, 1);
    assert_eq!(result.added_count, 1);
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM project_designs WHERE project_id = 1 AND design_id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("count links");
    assert_eq!(count, 1);
}

#[tokio::test]
async fn command_get_design_previews_for_browse_returns_data_urls() {
    let pool = test_pool().await;
    let app = tauri::test::mock_app();
    app.manage(command_app_state(pool));
    let state = app.state::<AppState>();
    let previews = get_design_previews_for_browse(state, vec![1])
        .await
        .expect("get previews");
    assert_eq!(previews.len(), 1);
    assert_eq!(previews[0].id, 1);
    assert!(previews[0].data_url.is_none()); // rose.pes has no image data
}

#[tokio::test]
async fn command_bulk_verify_designs_marks_designs_verified() {
    let pool = test_pool().await;
    let app = tauri::test::mock_app();
    app.manage(command_app_state(pool.clone()));
    let state = app.state::<AppState>();
    let result = bulk_verify_designs(state, vec![1])
        .await
        .expect("bulk verify");
    assert_eq!(result.requested_count, 1);
    assert_eq!(result.verified_count, 1);
    let verified: i64 = sqlx::query_scalar(
        "SELECT image_tags_verified + stitching_tags_verified FROM designs WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("read verification flags");
    assert_eq!(verified, 2);
}

#[tokio::test]
async fn browse_dimension_filters_apply_correctly() {
    let pool = test_pool().await;

    // Seed 3 designs with specific dimensions and one with NULL dimensions.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, width_mm, height_mm) \
         VALUES ('small.pes', 'Folder/small.pes', 45.0, 40.0), \
                ('medium.pes', 'Folder/medium.pes', 100.0, 80.0), \
                ('large.pes', 'Folder/large.pes', 200.0, 150.0), \
                ('unknown_dim.pes', 'Folder/unknown_dim.pes', NULL, NULL)",
    )
    .execute(&pool)
    .await
    .expect("seed dimension designs");

    // 1. Filter with min_width only: width >= 100
    let res = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                min_width: Some(100.0),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("query min_width");
    let filenames: Vec<_> = res.items.iter().map(|i| i.filename.as_str()).collect();
    assert!(filenames.contains(&"medium.pes"));
    assert!(filenames.contains(&"large.pes"));
    assert!(!filenames.contains(&"small.pes"));
    assert!(!filenames.contains(&"unknown_dim.pes"));

    // 2. Filter with max_height only: height <= 80 (0 to 80mm)
    let res = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                max_height: Some(80.0),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("query max_height");
    let filenames: Vec<_> = res.items.iter().map(|i| i.filename.as_str()).collect();
    assert!(filenames.contains(&"small.pes"));
    assert!(filenames.contains(&"medium.pes"));
    assert!(!filenames.contains(&"large.pes"));
    assert!(!filenames.contains(&"unknown_dim.pes"));

    // 3. Filter with both width and height bounds
    let res = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            additional_filters: Some(BrowseAdditionalFiltersPayload {
                min_width: Some(50.0),
                max_width: Some(150.0),
                min_height: Some(50.0),
                max_height: Some(100.0),
                ..Default::default()
            }),
            ..Default::default()
        }),
    )
    .await
    .expect("query bounding box");
    assert_eq!(res.items.len(), 1);
    assert_eq!(res.items[0].filename, "medium.pes");
}

#[tokio::test]
async fn browse_sort_by_date_updated_returns_ordered_results() {
    let pool = test_pool().await;

    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, date_updated) \
         VALUES ('design_a.pes', 'design_a.pes', '2026-01-01 10:00:00', '2026-01-01 10:00:00')",
    )
    .execute(&pool)
    .await
    .expect("seed design a");

    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, date_updated) \
         VALUES ('design_b.pes', 'design_b.pes', '2026-01-02 10:00:00', '2026-03-01 10:00:00')",
    )
    .execute(&pool)
    .await
    .expect("seed design b");

    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, date_updated) \
         VALUES ('design_c.pes', 'design_c.pes', '2026-01-03 10:00:00', '2026-02-01 10:00:00')",
    )
    .execute(&pool)
    .await
    .expect("seed design c");

    // Ascending: design_a (Jan), design_c (Feb), design_b (Mar)
    let res_asc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("date_updated".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query sort asc");

    let asc_names: Vec<_> = res_asc.items.iter().map(|d| d.filename.as_str()).collect();
    let pos_a = asc_names.iter().position(|&x| x == "design_a.pes").unwrap();
    let pos_c = asc_names.iter().position(|&x| x == "design_c.pes").unwrap();
    let pos_b = asc_names.iter().position(|&x| x == "design_b.pes").unwrap();
    assert!(pos_a < pos_c);
    assert!(pos_c < pos_b);

    // Descending: design_b (Mar), design_c (Feb), design_a (Jan)
    let res_desc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("date_updated".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query sort desc");

    let desc_names: Vec<_> = res_desc.items.iter().map(|d| d.filename.as_str()).collect();
    let pos_desc_b = desc_names
        .iter()
        .position(|&x| x == "design_b.pes")
        .unwrap();
    let pos_desc_c = desc_names
        .iter()
        .position(|&x| x == "design_c.pes")
        .unwrap();
    let pos_desc_a = desc_names
        .iter()
        .position(|&x| x == "design_a.pes")
        .unwrap();
    assert!(pos_desc_b < pos_desc_c);
    assert!(pos_desc_c < pos_desc_a);
}

#[tokio::test]
async fn metadata_mutations_stamp_date_updated() {
    let pool = test_pool().await;

    let insert_res = sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, date_updated) \
         VALUES ('stamp_test.pes', 'stamp_test.pes', '2026-01-01 00:00:00', '2026-01-01 00:00:00')",
    )
    .execute(&pool)
    .await
    .expect("seed design");
    let design_id = insert_res.last_insert_rowid();

    // Updating rating stamps date_updated to now (> 2026-01-01)
    set_design_rating_with_pool(&pool, design_id, Some(4))
        .await
        .expect("set rating");

    let updated_stamp: Option<String> =
        sqlx::query_scalar("SELECT date_updated FROM designs WHERE id = ?")
            .bind(design_id)
            .fetch_one(&pool)
            .await
            .expect("fetch date_updated");

    let stamp = updated_stamp.expect("date_updated must be set");
    assert!(stamp.as_str() > "2026-01-01 00:00:00");
}

#[tokio::test]
async fn browse_sort_by_folder_groups_by_directory_and_sorts_filename_asc() {
    let pool = test_pool().await;

    // Seed designs across folders with differing filename order
    sqlx::query(
        "INSERT INTO designs (filename, filepath) \
         VALUES ('zebra_b.pes', 'Animals/Zebra/zebra_b.pes'), \
                ('grizzly.pes', 'Animals/Bears/grizzly.pes'), \
                ('black_bear.pes', 'Animals/Bears/black_bear.pes'), \
                ('rose.pes', 'Flowers/Roses/rose.pes')",
    )
    .execute(&pool)
    .await
    .expect("seed designs");

    // Ascending: Animals/Bears/ (black_bear then grizzly), Animals/Zebra/, Flowers/Roses/
    let res_asc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("folder".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query sort folder asc");

    let asc_names: Vec<_> = res_asc.items.iter().map(|d| d.filename.as_str()).collect();
    let pos_black_bear = asc_names
        .iter()
        .position(|&x| x == "black_bear.pes")
        .unwrap();
    let pos_grizzly = asc_names.iter().position(|&x| x == "grizzly.pes").unwrap();
    let pos_zebra = asc_names.iter().position(|&x| x == "zebra_b.pes").unwrap();
    let pos_rose = asc_names.iter().position(|&x| x == "rose.pes").unwrap();

    // Folder Animals/Bears precedes Animals/Zebra precedes Flowers/Roses
    assert!(pos_black_bear < pos_zebra);
    assert!(pos_grizzly < pos_zebra);
    assert!(pos_zebra < pos_rose);
    // Inside Animals/Bears, black_bear precedes grizzly (filename ASC)
    assert!(pos_black_bear < pos_grizzly);

    // Descending: Flowers/Roses/, Animals/Zebra/, Animals/Bears/ (black_bear then grizzly!)
    let res_desc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("folder".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("query sort folder desc");

    let desc_names: Vec<_> = res_desc.items.iter().map(|d| d.filename.as_str()).collect();
    let d_pos_black_bear = desc_names
        .iter()
        .position(|&x| x == "black_bear.pes")
        .unwrap();
    let d_pos_grizzly = desc_names.iter().position(|&x| x == "grizzly.pes").unwrap();
    let d_pos_zebra = desc_names.iter().position(|&x| x == "zebra_b.pes").unwrap();
    let d_pos_rose = desc_names.iter().position(|&x| x == "rose.pes").unwrap();

    // Folders in reverse order: Flowers/Roses precedes Animals/Zebra precedes Animals/Bears
    assert!(d_pos_rose < d_pos_zebra);
    assert!(d_pos_zebra < d_pos_black_bear);
    assert!(d_pos_zebra < d_pos_grizzly);
    // Crucial: inside Animals/Bears, secondary sort is STILL filename ASC!
    assert!(d_pos_black_bear < d_pos_grizzly);
}

#[tokio::test]
async fn browse_sort_secondary_tiebreakers_order_name_dates_rating_and_stitched() {
    let pool = test_pool().await;
    sqlx::query("DELETE FROM designs")
        .execute(&pool)
        .await
        .expect("clear default seeded designs");

    // Seed designs that tie on name, date_added, date_updated, rating, and is_stitched
    // across distinct folders and filenames. Insert in deliberately unsorted order so
    // id ASC alone would fail every assertion.
    sqlx::query(
        "INSERT INTO designs (filename, filepath, date_added, date_updated, rating, is_stitched) \
         VALUES \
            ('heart.pes', 'Zeta/heart.pes', '2026-06-01 10:00:00', '2026-06-02 10:00:00', 5, 1), \
            ('heart.pes', 'Alpha/heart.pes', '2026-06-01 10:00:00', '2026-06-02 10:00:00', 5, 1), \
            ('bear.pes', 'Beta/bear.pes', '2026-06-01 10:00:00', '2026-06-02 10:00:00', 5, 1), \
            ('ant.pes', 'Beta/ant.pes', '2026-06-01 10:00:00', '2026-06-02 10:00:00', 5, 1), \
            ('star.pes', 'Alpha/star.pes', '2026-06-01 10:00:00', '2026-06-02 10:00:00', 3, 0)",
    )
    .execute(&pool)
    .await
    .expect("seed designs");

    // 1. Name ASC: ant, bear, heart (Alpha before Zeta), star
    let name_asc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("name".to_string()),
            sort_dir: Some("asc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("name asc");
    let paths: Vec<_> = name_asc.items.iter().map(|d| d.filepath.as_str()).collect();
    assert_eq!(
        paths,
        vec![
            "Beta/ant.pes",
            "Beta/bear.pes",
            "Alpha/heart.pes",
            "Zeta/heart.pes",
            "Alpha/star.pes",
        ]
    );

    // 2. Name DESC: star, heart (still Alpha before Zeta!), bear, ant
    let name_desc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("name".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("name desc");
    let paths: Vec<_> = name_desc
        .items
        .iter()
        .map(|d| d.filepath.as_str())
        .collect();
    assert_eq!(
        paths,
        vec![
            "Alpha/star.pes",
            "Alpha/heart.pes",
            "Zeta/heart.pes",
            "Beta/bear.pes",
            "Beta/ant.pes",
        ]
    );

    // 3. Date Added (all tied) -> Folder ASC -> Name ASC
    for dir in ["asc", "desc"] {
        let res = get_designs_page_with_pool(
            &pool,
            Some(GetDesignsPayload {
                sort_by: Some("date_added".to_string()),
                sort_dir: Some(dir.to_string()),
                ..Default::default()
            }),
        )
        .await
        .expect("date_added sort");
        let paths: Vec<_> = res.items.iter().map(|d| d.filepath.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "Alpha/heart.pes",
                "Alpha/star.pes",
                "Beta/ant.pes",
                "Beta/bear.pes",
                "Zeta/heart.pes",
            ],
            "date_added {dir} should break ties by Folder ASC then Name ASC"
        );
    }

    // 4. Date Updated (all tied) -> Folder ASC -> Name ASC
    for dir in ["asc", "desc"] {
        let res = get_designs_page_with_pool(
            &pool,
            Some(GetDesignsPayload {
                sort_by: Some("date_updated".to_string()),
                sort_dir: Some(dir.to_string()),
                ..Default::default()
            }),
        )
        .await
        .expect("date_updated sort");
        let paths: Vec<_> = res.items.iter().map(|d| d.filepath.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "Alpha/heart.pes",
                "Alpha/star.pes",
                "Beta/ant.pes",
                "Beta/bear.pes",
                "Zeta/heart.pes",
            ],
            "date_updated {dir} should break ties by Folder ASC then Name ASC"
        );
    }

    // 5. Rating DESC: 5-star designs ordered by Name ASC -> Folder ASC, then 3-star
    let rating_desc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("rating".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("rating desc");
    let paths: Vec<_> = rating_desc
        .items
        .iter()
        .map(|d| d.filepath.as_str())
        .collect();
    assert_eq!(
        paths,
        vec![
            "Beta/ant.pes",
            "Beta/bear.pes",
            "Alpha/heart.pes",
            "Zeta/heart.pes",
            "Alpha/star.pes",
        ]
    );

    // 6. Stitched DESC: stitched (1) first grouped by Folder ASC -> Name ASC, then unstitched (0)
    let stitched_desc = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            sort_by: Some("stitched".to_string()),
            sort_dir: Some("desc".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("stitched desc");
    let paths: Vec<_> = stitched_desc
        .items
        .iter()
        .map(|d| d.filepath.as_str())
        .collect();
    assert_eq!(
        paths,
        vec![
            "Alpha/heart.pes",
            "Beta/ant.pes",
            "Beta/bear.pes",
            "Zeta/heart.pes",
            "Alpha/star.pes",
        ]
    );
}

#[tokio::test]
async fn oversized_non_pes_designs_do_not_produce_hoop_exceeded_preview_error() {
    let pool = test_pool().await;

    // Create a synthetic DST design buffer with dimensions of ~230mm
    // (exceeding standard hoops like 100x100mm and 130x180mm).
    let mut data = vec![0u8; 512];
    for _ in 0..20 {
        data.push(0x05);
        data.push(0x05);
        data.push(0x04);
    }
    data.push(0x00);
    data.push(0x00);
    data.push(0xF3);

    // Reading the pattern succeeds and accurately records the oversized bounds.
    let pattern =
        crate::readers::dst_reader::read_dst(&data).expect("DstReader must parse oversized design");
    let (min_x, _min_y, max_x, _max_y) = pattern.bounds();
    let width_mm = ((max_x - min_x).abs()) / 10.0;
    assert!(width_mm > 200.0, "Expected width > 200mm, got {width_mm}");

    // In reference data, no hoop fits 230mm width, so recommend_hoop returns None.
    let recommended_hoop = crate::services::design_metadata::recommend_hoop_for_design(
        &pool,
        Some(width_mm.round() as i64),
        Some(10),
    )
    .await
    .expect("hoop recommendation query");
    assert!(
        recommended_hoop.is_none(),
        "Expected no fitting hoop for oversized design"
    );

    // Rendering preview PNG succeeds completely.
    let rendered = crate::png_writer::render_pattern_to_png(
        &pattern,
        &crate::png_writer::RenderSettings::default(),
    );
    assert!(
        rendered.is_ok(),
        "Preview rendering must succeed for oversized non-PES designs"
    );
    assert!(!rendered.unwrap().is_empty());
}

#[tokio::test]
async fn scan_folder_for_stitch_files_returns_error_when_design_missing() {
    let pool = test_pool().await;
    let result = scan_folder_for_stitch_files_with_pool(&pool, 99999).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("not found"));
}

#[tokio::test]
#[serial]
async fn scan_folder_for_stitch_files_pairs_stitch_file_and_preserves_tags() {
    let tmp = std::env::temp_dir().join(format!(
        "pair-test-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let base_dir = tmp.join("MachineEmbroideryDesigns");
    let flowers_dir = base_dir.join("Flowers");
    std::fs::create_dir_all(&flowers_dir).expect("create test dirs");

    // Copy real stitch file Bean.pes as Daisy.pes
    let candidates = [
        "dev_data/MachineEmbroideryDesigns/Test Designs/Bean.pes",
        "tests/Test Assets/Bean.pes",
    ];
    let fixture = candidates
        .iter()
        .map(std::path::Path::new)
        .find(|p| p.exists());
    let pes_target = flowers_dir.join("Daisy.pes");
    if let Some(f) = fixture {
        std::fs::copy(f, &pes_target).expect("copy Bean.pes fixture");
    } else {
        std::fs::write(&pes_target, b"test-pes-content").expect("write dummy pes");
    }
    // Write Daisy.eof
    let eof_target = flowers_dir.join("Daisy.eof");
    std::fs::write(&eof_target, b"test-eof-content").expect("write dummy eof");

    let db_path = tmp.join("test.db");
    let prior_db_url = std::env::var("DATABASE_URL").ok();
    std::env::set_var("DATABASE_URL", format!("sqlite://{}", db_path.display()));

    let pool = test_pool().await;

    // Seed master-only design with tag
    let insert_res = sqlx::query(
        "INSERT INTO designs (filename, filepath, master_filepath, is_master_only, notes) \
         VALUES ('Daisy.eof', 'Flowers/Daisy.eof', 'Flowers/Daisy.eof', 1, 'My test notes')",
    )
    .execute(&pool)
    .await
    .expect("insert master design");
    let design_id = insert_res.last_insert_rowid();

    // Assign tag 1 ('Flowers') to this master design
    sqlx::query("INSERT INTO design_tags (design_id, tag_id) VALUES (?, 1)")
        .bind(design_id)
        .execute(&pool)
        .await
        .expect("insert tag");

    let result = scan_folder_for_stitch_files_with_pool(&pool, design_id).await;
    assert!(
        result.is_ok(),
        "Folder scan should succeed: {:?}",
        result.err()
    );

    let summary = result.unwrap();
    assert_eq!(summary.folder, "Flowers");
    assert!(summary.scanned_count >= 1);
    assert_eq!(summary.paired_count, 1);
    assert!(summary.current_design_paired);
    assert!(summary.message.contains("Linked 1 master design"));

    // Verify row in database is upgraded in-place
    let (filename, filepath, master_filepath, is_master_only, notes, stitch_count) =
        sqlx::query_as::<_, (String, String, Option<String>, bool, Option<String>, Option<i64>)>(
            "SELECT filename, filepath, master_filepath, is_master_only, notes, stitch_count FROM designs WHERE id = ?",
        )
        .bind(design_id)
        .fetch_one(&pool)
        .await
        .expect("query upgraded design");

    assert_eq!(filename, "Daisy.pes");
    assert_eq!(filepath, "Flowers/Daisy.pes");
    assert_eq!(master_filepath.as_deref(), Some("Flowers/Daisy.eof"));
    assert!(!is_master_only);
    assert_eq!(notes.as_deref(), Some("My test notes"));
    assert!(stitch_count.is_some());

    // Verify tag 1 is still preserved in design_tags
    let tag_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM design_tags WHERE design_id = ? AND tag_id = 1")
            .bind(design_id)
            .fetch_one(&pool)
            .await
            .expect("query tag count");
    assert_eq!(
        tag_count, 1,
        "Original tag must be preserved on upgraded design"
    );

    if let Some(val) = prior_db_url {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
#[serial]
async fn scan_folder_for_stitch_files_reports_zero_when_no_stitch_files_found() {
    let tmp = std::env::temp_dir().join(format!(
        "pair-empty-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let base_dir = tmp.join("MachineEmbroideryDesigns");
    let empty_dir = base_dir.join("SoloMasters");
    std::fs::create_dir_all(&empty_dir).expect("create test dirs");

    let eof_target = empty_dir.join("Orphan.eof");
    std::fs::write(&eof_target, b"test-eof-content").expect("write dummy eof");

    let db_path = tmp.join("test.db");
    let prior_db_url = std::env::var("DATABASE_URL").ok();
    std::env::set_var("DATABASE_URL", format!("sqlite://{}", db_path.display()));

    let pool = test_pool().await;

    let insert_res = sqlx::query(
        "INSERT INTO designs (filename, filepath, master_filepath, is_master_only) \
         VALUES ('Orphan.eof', 'SoloMasters/Orphan.eof', 'SoloMasters/Orphan.eof', 1)",
    )
    .execute(&pool)
    .await
    .expect("insert master design");
    let design_id = insert_res.last_insert_rowid();

    let result = scan_folder_for_stitch_files_with_pool(&pool, design_id).await;
    assert!(result.is_ok());

    let summary = result.unwrap();
    assert_eq!(summary.folder, "SoloMasters");
    assert_eq!(summary.paired_count, 0);
    assert!(!summary.current_design_paired);
    assert!(summary.message.contains("No matching stitch files found"));

    if let Some(val) = prior_db_url {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
#[serial]
async fn scan_folder_for_stitch_files_pairs_multiple_stitch_formats_without_loss() {
    let tmp = std::env::temp_dir().join(format!(
        "pair-multi-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let base_dir = tmp.join("MachineEmbroideryDesigns");
    let flowers_dir = base_dir.join("Flowers");
    std::fs::create_dir_all(&flowers_dir).expect("create test dirs");

    let candidates = [
        "dev_data/MachineEmbroideryDesigns/Test Designs/Bean.pes",
        "tests/Test Assets/Bean.pes",
    ];
    let fixture = candidates
        .iter()
        .map(std::path::Path::new)
        .find(|p| p.exists());

    // Write Daisy.pes
    let pes_target = flowers_dir.join("Daisy.pes");
    if let Some(f) = fixture {
        std::fs::copy(f, &pes_target).expect("copy Bean.pes fixture");
    } else {
        std::fs::write(&pes_target, b"test-pes-content").expect("write dummy pes");
    }

    // Write Daisy.jef
    let jef_target = flowers_dir.join("Daisy.jef");
    std::fs::write(&jef_target, b"test-jef-content").expect("write dummy jef");

    // Write Daisy.eof
    let eof_target = flowers_dir.join("Daisy.eof");
    std::fs::write(&eof_target, b"test-eof-content").expect("write dummy eof");

    let db_path = tmp.join("test.db");
    let prior_db_url = std::env::var("DATABASE_URL").ok();
    std::env::set_var("DATABASE_URL", format!("sqlite://{}", db_path.display()));

    let pool = test_pool().await;

    // Create settings table and set preferred format to jef
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, description TEXT)",
    )
    .execute(&pool)
    .await
    .expect("create settings table");

    sqlx::query(
        "INSERT INTO settings (key, value) VALUES ('import.preferred_stitch_format', 'jef')",
    )
    .execute(&pool)
    .await
    .expect("set preferred format");

    let insert_res = sqlx::query(
        "INSERT INTO designs (filename, filepath, master_filepath, is_master_only, notes) \
         VALUES ('Daisy.eof', 'Flowers/Daisy.eof', 'Flowers/Daisy.eof', 1, 'Multi format notes')",
    )
    .execute(&pool)
    .await
    .expect("insert master design");
    let design_id = insert_res.last_insert_rowid();

    let result = scan_folder_for_stitch_files_with_pool(&pool, design_id).await;
    assert!(
        result.is_ok(),
        "Folder scan should succeed: {:?}",
        result.err()
    );

    let summary = result.unwrap();
    assert_eq!(summary.paired_count, 1);
    assert!(summary.current_design_paired);

    // Verify designs row upgraded to preferred format (Daisy.jef)
    let (filename, filepath, master_filepath, is_master_only) =
        sqlx::query_as::<_, (String, String, Option<String>, bool)>(
            "SELECT filename, filepath, master_filepath, is_master_only FROM designs WHERE id = ?",
        )
        .bind(design_id)
        .fetch_one(&pool)
        .await
        .expect("query design");

    assert_eq!(filename, "Daisy.jef");
    assert_eq!(filepath, "Flowers/Daisy.jef");
    assert_eq!(master_filepath.as_deref(), Some("Flowers/Daisy.eof"));
    assert!(!is_master_only);

    // Verify design_files has 3 entries: eof, jef, pes
    let files: Vec<(String, String, String, bool)> = sqlx::query_as(
        "SELECT filepath, extension, file_type, is_primary FROM design_files WHERE design_id = ? ORDER BY extension",
    )
    .bind(design_id)
    .fetch_all(&pool)
    .await
    .expect("query design_files");

    assert_eq!(files.len(), 3, "All 3 formats must be in design_files");
    assert_eq!(files[0].1, "eof");
    assert_eq!(files[0].2, "master");
    assert_eq!(files[1].1, "jef");
    assert_eq!(files[1].2, "stitch");
    assert!(files[1].3, "preferred jef should be primary");
    assert_eq!(files[2].1, "pes");
    assert_eq!(files[2].2, "stitch");
    assert!(!files[2].3, "pes should be secondary");

    // Verify get_design_detail returns files in prioritized order: master -> preferred (jef) -> others (pes)
    let detail = get_design_detail_with_pool(&pool, design_id)
        .await
        .expect("get detail")
        .expect("detail exists");

    assert_eq!(detail.files.len(), 3);
    assert_eq!(detail.files[0].extension, "eof");
    assert_eq!(detail.files[1].extension, "jef");
    assert_eq!(detail.files[2].extension, "pes");

    // Verify open_design_file_in_editor_with_pool succeeds with launch suppressed
    let prior_disable = std::env::var("EMBROIDERY_DISABLE_EXTERNAL_OPEN").ok();
    std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", "true");
    let launch_res = open_design_file_in_editor_with_pool(&pool, detail.files[0].id).await;
    if let Some(val) = prior_disable {
        std::env::set_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN", val);
    } else {
        std::env::remove_var("EMBROIDERY_DISABLE_EXTERNAL_OPEN");
    }
    assert!(
        launch_res.is_ok(),
        "Launch should succeed in suppressed test mode"
    );
    assert!(launch_res.unwrap().suppressed);

    if let Some(val) = prior_db_url {
        std::env::set_var("DATABASE_URL", val);
    } else {
        std::env::remove_var("DATABASE_URL");
    }
    let _ = std::fs::remove_dir_all(&tmp);
}

#[tokio::test]
async fn browse_query_plans_use_covering_indexes_without_table_scans_or_temp_btrees() {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("connect in-memory sqlite");

    crate::database::migrations::run_migrations(&pool)
        .await
        .expect("run migrations");

    // Seed enough rows so ANALYZE records meaningful table/index statistics.
    for i in 1..=30 {
        sqlx::query(
            "INSERT INTO designs (filename, filepath, image_tags_verified, stitching_tags_verified) \
             VALUES (?, ?, ?, ?)",
        )
        .bind(format!("design_{i:02}.pes"))
        .bind(format!("Folder_{}/design_{i:02}.pes", i % 5))
        .bind(if i % 4 == 0 { 1 } else { 0 })
        .bind(if i % 3 == 0 { 1 } else { 0 })
        .execute(&pool)
        .await
        .expect("seed design");
    }
    sqlx::query("ANALYZE designs")
        .execute(&pool)
        .await
        .expect("analyze designs");

    async fn explain_details(pool: &sqlx::SqlitePool, sql: &str) -> Vec<String> {
        let rows: Vec<(i64, i64, i64, String)> =
            sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")))
                .fetch_all(pool)
                .await
                .unwrap_or_else(|e| panic!("EXPLAIN failed for `{sql}`: {e}"));
        rows.into_iter().map(|r| r.3).collect()
    }

    // 1. Default name sort (ASC and DESC) must use covering filename indexes with no temp B-tree.
    let name_sort = super::browse_query::browse_sort_clause(None, None);
    assert_eq!(
        name_sort,
        "d.filename COLLATE NOCASE ASC, SUBSTR(d.filepath, 1, LENGTH(d.filepath) - LENGTH(d.filename)) COLLATE NOCASE ASC, d.id ASC"
    );
    for (dir, expected_idx) in [
        ("asc", "ix_designs_filename"),
        ("desc", "ix_designs_filename_desc"),
    ] {
        let dir_name_sort = super::browse_query::browse_sort_clause(Some("name"), Some(dir));
        let plan = explain_details(
            &pool,
            &format!("SELECT d.id FROM designs d ORDER BY {dir_name_sort} LIMIT 50 OFFSET 0"),
        )
        .await;
        let joined = plan.join(" | ");
        assert!(
            joined.contains(&format!("COVERING INDEX {expected_idx}")),
            "expected covering index {expected_idx} for name {dir}, got: {joined}"
        );
        assert!(
            !joined.contains("TEMP B-TREE"),
            "name sort {dir} must not use TEMP B-TREE, got: {joined}"
        );
    }

    // 2. Folder sort ASC & DESC (including with unverified filter and folder-name text search)
    //    must use covering folder indexes with no table-heap lookups and no temp B-tree.
    for (dir, expected_idx) in [
        ("asc", "ix_designs_folder_asc"),
        ("desc", "ix_designs_folder_desc"),
    ] {
        let folder_sort = super::browse_query::browse_sort_clause(Some("folder"), Some(dir));
        for where_sql in [
            "",
            " WHERE (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
            " WHERE (((LOWER(d.filepath) LIKE '%folder_1%')))",
            " WHERE (((LOWER(d.filepath) LIKE '%folder_1%'))) AND (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
        ] {
            let plan = explain_details(
                &pool,
                &format!(
                    "SELECT d.id FROM designs d{where_sql} ORDER BY {folder_sort} LIMIT 50 OFFSET 0"
                ),
            )
            .await;
            let joined = plan.join(" | ");
            assert!(
                joined.contains(&format!("COVERING INDEX {expected_idx}")),
                "expected covering index {expected_idx} for folder {dir} ({where_sql}), got: {joined}"
            );
            assert!(
                !joined.contains("TEMP B-TREE"),
                "folder sort {dir} ({where_sql}) must not use TEMP B-TREE, got: {joined}"
            );
        }
    }

    // 3. Name sort with filename/folder search + unverified filter must use covering filename index.
    for where_sql in [
        " WHERE (((LOWER(d.filename) LIKE '%design_0%'))) AND (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
        " WHERE (((LOWER(d.filepath) LIKE '%folder_1%'))) AND (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
    ] {
        let plan = explain_details(
            &pool,
            &format!("SELECT d.id FROM designs d{where_sql} ORDER BY {name_sort} LIMIT 50 OFFSET 0"),
        )
        .await;
        let joined = plan.join(" | ");
        assert!(
            joined.contains("COVERING INDEX ix_designs_filename"),
            "expected covering filename index for name sort ({where_sql}), got: {joined}"
        );
        assert!(
            !joined.contains("TEMP B-TREE"),
            "name sort ({where_sql}) must not use TEMP B-TREE, got: {joined}"
        );
    }

    // 4. COUNT(*) queries (unfiltered, unverified, and folder/filename text search + unverified)
    //    must use covering indexes (never a full table scan `SCAN d`).
    for sql in [
        "SELECT COUNT(*) FROM designs d",
        "SELECT COUNT(*) FROM designs d WHERE (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
        "SELECT COUNT(*) FROM designs d WHERE (((LOWER(d.filepath) LIKE '%folder_1%'))) AND (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
        "SELECT COUNT(*) FROM designs d WHERE (((LOWER(d.filename) LIKE '%design_0%'))) AND (d.image_tags_verified = 0 OR d.stitching_tags_verified = 0)",
    ] {
        let plan = explain_details(&pool, sql).await;
        let joined = plan.join(" | ");
        assert!(
            joined.contains("COVERING INDEX"),
            "expected COVERING INDEX for `{sql}`, got: {joined}"
        );
    }
}

#[test]
fn push_general_search_clause_collapses_file_into_folder_for_unanchored_terms_only() {
    use super::browse_query::{parse_general_search_groups, push_general_search_clause};

    // Unanchored bare term with file + folder + tags collapses redundant filename LIKE
    // into filepath LIKE so SQLite uses the compact `ix_designs_filepath_lower` index.
    let mut qb = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM designs d WHERE ");
    let groups = parse_general_search_groups("transport");
    push_general_search_clause(&mut qb, true, true, true, &groups);
    let sql_str = qb.sql();
    let sql = sql_str.as_str();
    assert!(
        sql.contains("LOWER(d.filepath) LIKE"),
        "expected filepath LIKE in `{sql}`"
    );
    assert!(
        !sql.contains("LOWER(d.filename) LIKE"),
        "expected redundant filename LIKE to be collapsed into filepath LIKE in `{sql}`"
    );

    // Prefix-anchored glob (`Sig4*`) must keep filename LIKE because `filepath`
    // starts with the folder path rather than the filename.
    let mut qb_prefix = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM designs d WHERE ");
    let prefix_groups = parse_general_search_groups("Sig4*");
    push_general_search_clause(&mut qb_prefix, true, false, true, &prefix_groups);
    let prefix_sql_str = qb_prefix.sql();
    let prefix_sql = prefix_sql_str.as_str();
    assert!(
        prefix_sql.contains("LOWER(d.filename) LIKE"),
        "expected prefix-anchored glob to retain filename LIKE in `{prefix_sql}`"
    );
    assert!(
        prefix_sql.contains("LOWER(d.filepath) LIKE"),
        "expected prefix-anchored glob to retain filepath LIKE in `{prefix_sql}`"
    );

    // Extension token (`*.pes`) must keep the filename + design_files branch.
    let mut qb_ext = QueryBuilder::<Sqlite>::new("SELECT COUNT(*) FROM designs d WHERE ");
    let ext_groups = parse_general_search_groups("*.pes");
    push_general_search_clause(&mut qb_ext, true, false, true, &ext_groups);
    let ext_sql_str = qb_ext.sql();
    let ext_sql = ext_sql_str.as_str();
    assert!(
        ext_sql.contains("LOWER(d.filename) LIKE") && ext_sql.contains("design_files"),
        "expected extension search to retain filename and design_files lookup in `{ext_sql}`"
    );
}

#[tokio::test]
async fn get_designs_page_with_cancellation_aborts_superseded_and_restores_connection() {
    use super::browse::{get_designs_page_with_cancellation, SEARCH_CANCELLED_PREFIX};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("connect in-memory sqlite");
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("run migrations");

    sqlx::query("INSERT INTO designs (filename, filepath) VALUES (?, ?)")
        .bind("train.pes")
        .bind("Transport/train.pes")
        .execute(&pool)
        .await
        .expect("seed design");

    let generation = Arc::new(AtomicU64::new(5));

    // 1. Superseded generation aborts immediately with SEARCH_CANCELLED prefix.
    let cancelled =
        get_designs_page_with_cancellation(&pool, None, Some((Arc::clone(&generation), 4))).await;
    let err = cancelled.expect_err("superseded generation must return cancellation error");
    assert!(
        err.starts_with(SEARCH_CANCELLED_PREFIX),
        "expected SEARCH_CANCELLED prefix, got: {err}"
    );

    // 2. Matching generation succeeds and removes its progress handler on return.
    let ok_page =
        get_designs_page_with_cancellation(&pool, None, Some((Arc::clone(&generation), 5)))
            .await
            .expect("matching generation should succeed");
    assert_eq!(ok_page.total, 1);
    assert_eq!(ok_page.items[0].filename, "train.pes");

    // 3. Advance generation and run an uncancelled query on the same single-connection
    //    pool — if the progress handler had leaked onto the connection, this would fail
    //    with SQLITE_INTERRUPT.
    generation.fetch_add(1, Ordering::SeqCst);
    let follow_up = get_designs_page_with_pool(&pool, None)
        .await
        .expect("pooled connection must have progress handler removed after browse query");
    assert_eq!(follow_up.total, 1);
}

#[tokio::test]
async fn set_and_bulk_archive_updates_flag_date_updated_and_browse_filters() {
    let pool = test_pool().await;

    // Seed two additional designs so we have 3 total (id 1 = rose.pes from test_pool)
    sqlx::query(
        "INSERT INTO designs (filename, filepath) VALUES ('tulip.pes', 'Folder/tulip.pes'), ('daisy.pes', 'Folder/daisy.pes')",
    )
    .execute(&pool)
    .await
    .expect("seed extra designs");

    // Initially all 3 are active
    let active_before = get_designs_page_with_pool(&pool, None)
        .await
        .expect("default active browse");
    assert_eq!(active_before.total, 3);
    assert!(active_before.items.iter().all(|i| !i.is_archived));

    // Archive design 1 individually
    let single = set_design_archived_with_pool(&pool, 1, true)
        .await
        .expect("archive design 1");
    assert!(single.is_archived);
    assert_eq!(single.design_id, 1);

    let date_updated: Option<String> =
        sqlx::query_scalar("SELECT date_updated FROM designs WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("read date_updated");
    assert!(date_updated.is_some(), "archiving must stamp date_updated");

    // Default browse ("active" / None) hides archived design 1
    let active_after_single = get_designs_page_with_pool(&pool, None)
        .await
        .expect("active browse after single archive");
    assert_eq!(active_after_single.total, 2);
    assert!(!active_after_single.items.iter().any(|i| i.id == 1));

    // "archived" returns only design 1 with is_archived = true
    let archived_only = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            archive_status: Some("archived".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("archived only browse");
    assert_eq!(archived_only.total, 1);
    assert_eq!(archived_only.items[0].id, 1);
    assert!(archived_only.items[0].is_archived);

    // "all" returns all 3 designs
    let all_designs = get_designs_page_with_pool(
        &pool,
        Some(GetDesignsPayload {
            archive_status: Some("all".to_string()),
            ..Default::default()
        }),
    )
    .await
    .expect("all browse");
    assert_eq!(all_designs.total, 3);

    // Detail view exposes is_archived = true
    let detail = get_design_detail_with_pool(&pool, 1)
        .await
        .expect("detail query")
        .expect("design exists");
    assert!(detail.is_archived);

    // Bulk archive designs 2 and 3 (with duplicate ID to test dedup)
    let bulk_arch = bulk_set_designs_archived_with_pool(&pool, &[2, 3, 2], true)
        .await
        .expect("bulk archive");
    assert_eq!(bulk_arch.requested_count, 2);
    assert_eq!(bulk_arch.updated_count, 2);
    assert!(bulk_arch.is_archived);

    // All 3 are now archived
    let active_none = get_designs_page_with_pool(&pool, None)
        .await
        .expect("active browse when all archived");
    assert_eq!(active_none.total, 0);

    // Bulk unarchive design 1 and 2
    let bulk_unarch = bulk_set_designs_archived_with_pool(&pool, &[1, 2], false)
        .await
        .expect("bulk unarchive");
    assert_eq!(bulk_unarch.updated_count, 2);
    assert!(!bulk_unarch.is_archived);

    let active_ids = get_design_ids_with_pool(&pool, None)
        .await
        .expect("active ids");
    assert_eq!(active_ids.ids.len(), 2);
    assert!(!active_ids.ids.contains(&3));

    // Cap enforcement (> 200 rejected)
    let over_cap: Vec<i64> = (1..=201).collect();
    let err = bulk_set_designs_archived_with_pool(&pool, &over_cap, true)
        .await
        .expect_err("should reject > 200 designs");
    assert!(err.contains("200"));
}
