// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

// Tests for the source module.
//
// This module was split out so the production file can stay focused
// on logic. It is included via a #[path] declaration in a
// #[cfg(test)] mod tests; module, retaining full access to the
// private items in the parent module through use super::*;.

use super::*;
use crate::models::{EmbPattern, Stitch};

/// A wide satin motif from the "The Rose Studio - Patterns" collection. Its
/// legs (mean ~30 units) exhibit a strong zigzag signature (high consecutive
/// direction-change rate) identifying it as Satin Stitch rather than Line Outline.
/// Skipped when the fixture is absent (CI / fresh checkouts do not depend on
/// a local Design folder).
#[test]
fn real_10434_pes_is_satin_not_outline() {
    let path = "target/debug/Data/MachineEmbroideryDesigns/The Rose Studio - Patterns/10434.PES";
    if !std::path::Path::new(path).exists() {
        eprintln!("SKIPPED: fixture file does not exist at {}", path);
        return;
    }

    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern_file(path, "10434.PES", path, &valid, Some(0.70));

    assert!(
        tags.contains(&"Satin Stitch".to_string()),
        "10434.PES should be Satin Stitch, got {:?}",
        tags
    );
    assert!(
        !tags.contains(&"Line Outline".to_string()),
        "10434.PES should NOT be Line Outline, got {:?}",
        tags
    );
}

fn filled_pattern() -> EmbPattern {
    let mut pattern = EmbPattern::new();

    // Dense meandering fill-like block.
    let mut x = 0.0_f32;
    let mut y = 0.0_f32;
    for row in 0..20 {
        for step in 0..40 {
            x = step as f32;
            pattern.stitches.push(Stitch {
                x,
                y,
                stitch_type: StitchType::Stitch,
            });
        }
        y += 0.7;
        pattern.stitches.push(Stitch {
            x,
            y,
            stitch_type: StitchType::Stitch,
        });
        if row % 2 == 0 {
            for step in (0..40).rev() {
                x = step as f32;
                pattern.stitches.push(Stitch {
                    x,
                    y,
                    stitch_type: StitchType::Stitch,
                });
            }
        }
    }

    pattern
}

fn outline_pattern() -> EmbPattern {
    let mut pattern = EmbPattern::new();
    // Sparse perimeter over a large area should score as outline/running.
    for index in 0..80 {
        pattern.stitches.push(Stitch {
            x: index as f32 * 12.0,
            y: 0.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for index in 0..80 {
        pattern.stitches.push(Stitch {
            x: 79.0 * 12.0,
            y: index as f32 * 12.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for index in (0..80).rev() {
        pattern.stitches.push(Stitch {
            x: index as f32 * 12.0,
            y: 79.0 * 12.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for index in (0..80).rev() {
        pattern.stitches.push(Stitch {
            x: 0.0,
            y: index as f32 * 12.0,
            stitch_type: StitchType::Stitch,
        });
    }
    pattern
}

#[test]
fn identifies_filled_for_dense_pattern() {
    let pattern = filled_pattern();
    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "dense-fill.pes",
        "C:/imports/filled/dense-fill.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Filled".to_string()));
}

#[test]
fn identifies_outline_for_sparse_lines() {
    let pattern = outline_pattern();
    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "outline.pes",
        "C:/imports/outline/outline.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Line Outline".to_string()));
}

#[test]
fn identifies_metadata_priority_keyword() {
    // Even if the pattern is empty, name metadata "some_fsl_design.pes" should identify it as Lace.
    let pattern = EmbPattern::new();
    let valid = HashSet::from(["Lace".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "some_fsl_design.pes",
        "C:/imports/lace/some_fsl_design.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Lace".to_string()));
}

#[test]
fn identifies_single_priority_type_for_multi_block_mixed_design() {
    let mut pattern = outline_pattern();
    // Color change
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    // Block 2: dense fill
    let mut y = 2000.0_f32;
    for _row in 0..15 {
        for step in 0..20 {
            let x = 2000.0 + step as f32 * 2.0;
            pattern.stitches.push(Stitch {
                x,
                y,
                stitch_type: StitchType::Stitch,
            });
        }
        y += 1.0;
    }

    let valid = HashSet::from(["Filled".to_string(), "Line Outline".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "mixed.pes",
        "C:/imports/mixed/mixed.pes",
        &valid,
        Some(0.70),
    );

    // Filled has higher priority than outline, so it wins alone.
    assert!(tags.contains(&"Filled".to_string()));
    assert!(!tags.contains(&"Line Outline".to_string()));
}

#[test]
fn identifies_applique_geometric_matching() {
    let mut pattern = EmbPattern::new();
    // Block 1: outline square (placement)
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 20.0,
            y: 0.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 100.0,
            y: i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 100.0 - i as f32 * 20.0,
            y: 100.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..5 {
        pattern.stitches.push(Stitch {
            x: 0.0,
            y: 100.0 - i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    // Block 2: identical square (tackdown) but slightly offset
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 20.0 + 1.0,
            y: 1.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 101.0,
            y: i as f32 * 20.0 + 1.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 101.0 - i as f32 * 20.0,
            y: 101.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..5 {
        pattern.stitches.push(Stitch {
            x: 1.0,
            y: 101.0 - i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }
    // Second colour change for the final cover/border stitch block
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 20.0,
            y: 0.5,
            stitch_type: StitchType::Stitch,
        });
    }

    let valid = HashSet::from(["Applique".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "test_app.pes",
        "C:/imports/test_app.pes",
        &valid,
        Some(0.70),
    );

    // Applique stops the chain - other type tags are not reported.
    assert!(tags.contains(&"Applique".to_string()));
    assert!(!tags.contains(&"In The Hoop".to_string()));
}

#[test]
fn applique_geometry_requires_at_least_two_color_changes() {
    let mut pattern = EmbPattern::new();
    // Block 1: outline square (placement)
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 20.0,
            y: 0.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 100.0,
            y: i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 100.0 - i as f32 * 20.0,
            y: 100.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..5 {
        pattern.stitches.push(Stitch {
            x: 0.0,
            y: 100.0 - i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }
    // Only 1 colour change (not enough for applique, which requires at least 2)
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    // Block 2: identical square (tackdown) slightly offset
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 20.0 + 1.0,
            y: 1.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 101.0,
            y: i as f32 * 20.0 + 1.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 101.0 - i as f32 * 20.0,
            y: 101.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..5 {
        pattern.stitches.push(Stitch {
            x: 1.0,
            y: 101.0 - i as f32 * 20.0,
            stitch_type: StitchType::Stitch,
        });
    }

    let valid = HashSet::from([
        "Applique".to_string(),
        "Line Outline".to_string(),
        "In The Hoop".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "test_app.pes",
        "C:/imports/test_app.pes",
        &valid,
        Some(0.70),
    );

    assert!(
        !tags.contains(&"Applique".to_string()),
        "Pattern with only 1 colour change should not be tagged Applique, got {:?}",
        tags
    );
}

/// A filled pattern whose filename contains an "ith" keyword. ITH must win
/// because the priority chain stops at it before filled is considered.
#[test]
fn ith_keyword_beats_filled() {
    let pattern = filled_pattern();
    let valid = HashSet::from(["Filled".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "cartoon_ith_toy.pes",
        "C:/imports/ith/cartoon_ith_toy.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"In The Hoop".to_string()));
    assert!(!tags.contains(&"Filled".to_string()));
}

/// A filled pattern in a folder containing the word "with" must NOT be tagged
/// as ITH ("In The Hoop") because "with" is not the keyword "ith".
#[test]
fn folder_containing_with_does_not_trigger_ith() {
    let pattern = filled_pattern();
    let valid = HashSet::from(["Filled".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "bear.pes",
        "C:/imports/Animals with hats/bear.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Filled".to_string()));
    assert!(!tags.contains(&"In The Hoop".to_string()));
}

/// A filled pattern whose name contains substrings like "smith" or "faith" must
/// NOT be tagged as ITH ("In The Hoop").
#[test]
fn filename_containing_smith_does_not_trigger_ith() {
    let pattern = filled_pattern();
    let valid = HashSet::from(["Filled".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "blacksmith_anvil.pes",
        "C:/imports/blacksmith/blacksmith_anvil.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Filled".to_string()));
    assert!(!tags.contains(&"In The Hoop".to_string()));
}

/// A folder containing "Market Place" or a file "necklace" must NOT trigger
/// the "Lace" keyword tag.
#[test]
fn words_containing_lace_substring_do_not_trigger_lace() {
    let pattern = filled_pattern();
    let valid = HashSet::from(["Filled".to_string(), "Lace".to_string()]);

    let tags_place = suggest_stitching_from_pattern(
        &pattern,
        "flower.pes",
        "C:/imports/Market Place/flower.pes",
        &valid,
        Some(0.70),
    );
    assert!(tags_place.contains(&"Filled".to_string()));
    assert!(!tags_place.contains(&"Lace".to_string()));

    let tags_necklace = suggest_stitching_from_pattern(
        &pattern,
        "necklace_beads.pes",
        "C:/imports/Jewellery/necklace_beads.pes",
        &valid,
        Some(0.70),
    );
    assert!(tags_necklace.contains(&"Filled".to_string()));
    assert!(!tags_necklace.contains(&"Lace".to_string()));
}

/// Hyphenated "In-The-Hoop" and "fsl" keywords still trigger their respective tags.
#[test]
fn delimited_phrases_and_acronyms_match() {
    let pattern = filled_pattern();
    let valid_ith = HashSet::from(["Filled".to_string(), "In The Hoop".to_string()]);
    let tags_ith = suggest_stitching_from_pattern(
        &pattern,
        "wallet.pes",
        "C:/imports/In-The-Hoop/wallet.pes",
        &valid_ith,
        Some(0.70),
    );
    assert!(tags_ith.contains(&"In The Hoop".to_string()));
    assert!(!tags_ith.contains(&"Filled".to_string()));

    let valid_lace = HashSet::from(["Filled".to_string(), "Lace".to_string()]);
    let tags_lace = suggest_stitching_from_pattern(
        &pattern,
        "angel.pes",
        "C:/imports/fsl/angel.pes",
        &valid_lace,
        Some(0.70),
    );
    assert!(tags_lace.contains(&"Lace".to_string()));
    assert!(!tags_lace.contains(&"Filled".to_string()));
}

/// The standalone word "Hoop" (e.g. hoop size references like "4x4 Hoop") must NOT
/// trigger "In The Hoop". It should allow subsequent keywords like "Applique" to match.
#[test]
fn hoop_keyword_alone_does_not_trigger_ith() {
    let mut pattern = filled_pattern();
    // Applique requires at least 2 colour changes.
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    let valid = HashSet::from(["Applique".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "01 Pumpkin Applique 4x4 Hoop.jef",
        "F:/MachineEmbroideryDesigns/Food/Embroidery Super Deal/Falls Gold/Applique/01 Pumpkin Applique 4x4 Hoop.jef",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Applique".to_string()));
    assert!(!tags.contains(&"In The Hoop".to_string()));
}

/// "ITH", "In The Hoop", and unspaced "InTheHoop" (case insensitive) must all trigger
/// the "In The Hoop" tag.
#[test]
fn ith_keyword_variants_match_in_the_hoop() {
    let pattern = filled_pattern();
    let valid = HashSet::from(["Filled".to_string(), "In The Hoop".to_string()]);

    for (filename, filepath) in [
        ("pumpkin_ITH.pes", "C:/imports/pumpkin_ITH.pes"),
        ("pumpkin_inthehoop.pes", "C:/imports/pumpkin_inthehoop.pes"),
        ("pumpkin_InTheHoop.pes", "C:/imports/pumpkin_InTheHoop.pes"),
        (
            "pumpkin in the hoop.pes",
            "C:/imports/pumpkin in the hoop.pes",
        ),
    ] {
        let tags = suggest_stitching_from_pattern(&pattern, filename, filepath, &valid, Some(0.70));
        assert!(
            tags.contains(&"In The Hoop".to_string()),
            "Expected 'In The Hoop' for filename '{}', got {:?}",
            filename,
            tags
        );
        assert!(!tags.contains(&"Filled".to_string()));
    }
}

#[test]
fn buck_bust_hoop_file_is_not_tagged_in_the_hoop() {
    let path = "F:/MachineEmbroideryDesigns/Animals/Embroidery Super Deal/214AnimalsJEF/030 Buck Bust 4x4 Hoop.jef";
    if !std::path::Path::new(path).exists() {
        return;
    }
    let valid = HashSet::from([
        "Filled".to_string(),
        "In The Hoop".to_string(),
        "Applique".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);
    let tags = suggest_stitching_from_pattern_file(
        path,
        "030 Buck Bust 4x4 Hoop.jef",
        path,
        &valid,
        Some(0.70),
    );
    assert!(
        !tags.contains(&"In The Hoop".to_string()),
        "Did not expect 'In The Hoop' tag, got {:?}",
        tags
    );
}

/// A filled pattern with at least 2 colour changes whose filename contains an
/// "applique" keyword. Applique must win because the priority chain stops at it
/// before filled is considered.
#[test]
fn applique_keyword_beats_filled() {
    let mut pattern = filled_pattern();
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    let valid = HashSet::from(["Filled".to_string(), "Applique".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "flower_applique.pes",
        "C:/imports/applique/flower_applique.pes",
        &valid,
        Some(0.70),
    );

    assert!(tags.contains(&"Applique".to_string()));
    assert!(!tags.contains(&"Filled".to_string()));
}

/// Even when the filename/folder contains the "applique" keyword, a pattern with
/// fewer than 2 colour changes (0 or 1) must NOT be auto-tagged as Applique.
#[test]
fn applique_keyword_requires_at_least_two_color_changes() {
    let valid = HashSet::from(["Filled".to_string(), "Applique".to_string()]);

    // 0 colour changes -> falls through to Filled
    let pattern_zero = filled_pattern();
    let tags_zero = suggest_stitching_from_pattern(
        &pattern_zero,
        "flower_applique.pes",
        "C:/imports/applique/flower_applique.pes",
        &valid,
        Some(0.70),
    );
    assert!(
        !tags_zero.contains(&"Applique".to_string()),
        "0 colour changes must not be tagged Applique, got {:?}",
        tags_zero
    );
    assert!(tags_zero.contains(&"Filled".to_string()));

    // 1 colour change -> still must not be tagged Applique
    let mut pattern_one = filled_pattern();
    pattern_one.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    let tags_one = suggest_stitching_from_pattern(
        &pattern_one,
        "flower_applique.pes",
        "C:/imports/applique/flower_applique.pes",
        &valid,
        Some(0.70),
    );
    assert!(
        !tags_one.contains(&"Applique".to_string()),
        "1 colour change must not be tagged Applique, got {:?}",
        tags_one
    );
    assert!(tags_one.contains(&"Filled".to_string()));
}

/// A dense uniform fill must be reported as Filled ONLY - not Satin or
/// Outline.
#[test]
fn filled_suppresses_satin_and_outline() {
    let pattern = filled_pattern();
    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "dense-fill.pes",
        "C:/imports/filled/dense-fill.pes",
        &valid,
        Some(0.70),
    );

    assert_eq!(tags, vec!["Filled".to_string()]);
}

/// A three-colour mailbox design. It reads visually as a filled design across
/// its colour blocks, tagging it as Filled rather than Line Outline.
/// Skipped when the fixture is absent.
#[test]
fn real_89343_hus_is_filled_not_outline() {
    let path = "target/debug/Data/MachineEmbroideryDesigns/The Rose Studio - Mailbox Collection I/89343.hus";
    if !std::path::Path::new(path).exists() {
        eprintln!("SKIPPED: fixture file does not exist at {}", path);
        return;
    }

    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern_file(path, "89343.hus", path, &valid, Some(0.70));

    assert!(
        tags.contains(&"Filled".to_string()),
        "89343.hus should be Filled, got {:?}",
        tags
    );
    assert!(
        !tags.contains(&"Line Outline".to_string()),
        "89343.hus should NOT be Line Outline, got {:?}",
        tags
    );
}

/// Verifies the real 53505.hus fixture (a solid dense fill) is reported as
/// Filled ONLY. The test is skipped when the fixture file is absent so
/// CI / fresh checkouts do not depend on a local Design folder.
#[test]
fn real_53505_hus_is_filled_only() {
    let path = "target/debug/Data/MachineEmbroideryDesigns/The Rose Studio - Tea Pot Houses Collection I/53505.hus";
    if !std::path::Path::new(path).exists() {
        eprintln!("SKIPPED: fixture file does not exist at {}", path);
        return;
    }

    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
        "Cross Stitch".to_string(),
    ]);

    let tags = suggest_stitching_from_pattern_file(path, "53505.hus", path, &valid, Some(0.70));

    assert!(tags.contains(&"Filled".to_string()));
    assert!(!tags.contains(&"Line Outline".to_string()));
    assert!(!tags.contains(&"Satin Stitch".to_string()));
    assert!(!tags.contains(&"Cross Stitch".to_string()));
}

/// The other Tea Pot Houses Collection files must also be Filled - not Cross
/// Stitch. Diagonal serpentine fills share the 45/135-degree angle signature
/// with real cross-stitch, so this pins the stitch-length gate that separates
/// them (fills use long rows; cross-stitch legs are short).
#[test]
fn tea_pot_houses_files_are_filled_not_cross_stitch() {
    let base_dir =
        "target/debug/Data/MachineEmbroideryDesigns/The Rose Studio - Tea Pot Houses Collection I";
    let files = [
        "53500.hus",
        "53503.hus",
        "53504.hus",
        "53509.hus",
        "53513.hus",
        "53515.hus",
        "53518.hus",
        "53519.hus",
    ];

    let valid = HashSet::from([
        "Filled".to_string(),
        "Line Outline".to_string(),
        "Satin Stitch".to_string(),
        "Cross Stitch".to_string(),
    ]);

    for file in files {
        let path = format!("{}/{}", base_dir, file);
        if !std::path::Path::new(&path).exists() {
            eprintln!("SKIPPED: fixture file does not exist at {}", path);
            continue;
        }

        let tags = suggest_stitching_from_pattern_file(&path, file, &path, &valid, Some(0.70));
        assert!(
            tags.contains(&"Filled".to_string()),
            "{} should be Filled, got {:?}",
            file,
            tags
        );
        assert!(
            !tags.contains(&"Cross Stitch".to_string()),
            "{} should NOT be Cross Stitch, got {:?}",
            file,
            tags
        );
    }
}

#[test]
fn does_not_identify_applique_for_single_outline() {
    let mut pattern = EmbPattern::new();
    // Block 1: dense fill block
    let mut y = 0.0_f32;
    for _row in 0..15 {
        for step in 0..20 {
            let x = step as f32 * 2.0;
            pattern.stitches.push(Stitch {
                x,
                y,
                stitch_type: StitchType::Stitch,
            });
        }
        y += 1.0;
    }
    // Color change
    pattern.stitches.push(Stitch {
        x: 0.0,
        y: 0.0,
        stitch_type: StitchType::ColorChange,
    });
    // Block 2: outline matching geometrically
    for i in 0..=5 {
        pattern.stitches.push(Stitch {
            x: i as f32 * 7.6,
            y: 0.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 38.0,
            y: i as f32 * 2.8,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..=5 {
        pattern.stitches.push(Stitch {
            x: 38.0 - i as f32 * 7.6,
            y: 14.0,
            stitch_type: StitchType::Stitch,
        });
    }
    for i in 1..5 {
        pattern.stitches.push(Stitch {
            x: 0.0,
            y: 14.0 - i as f32 * 2.8,
            stitch_type: StitchType::Stitch,
        });
    }

    let valid = HashSet::from(["Applique".to_string(), "In The Hoop".to_string()]);

    let tags = suggest_stitching_from_pattern(
        &pattern,
        "regular.pes",
        "C:/imports/regular/regular.pes",
        &valid,
        Some(0.70),
    );

    assert!(!tags.contains(&"Applique".to_string()));
    assert!(!tags.contains(&"In The Hoop".to_string()));
}
