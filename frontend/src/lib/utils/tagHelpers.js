// SPDX-FileCopyrightText: 2026 Julie Stenning
// SPDX-License-Identifier: GPL-3.0-or-later

export function splitTagsByGroup(tags) {
  const allTags = Array.isArray(tags) ? tags : [];
  return {
    image: allTags.filter((tag) => {
      const group = String(tag?.tag_group || tag?.tagGroup || "");
      return group === "image";
    }),
    stitching: allTags.filter((tag) => {
      const group = String(tag?.tag_group || tag?.tagGroup || "");
      return group === "stitching";
    }),
    unclassified: allTags.filter((tag) => {
      const group = String(tag?.tag_group || tag?.tagGroup || "");
      return group !== "image" && group !== "stitching";
    }),
  };
}

/**
 * Validate a tag description before creating or renaming a tag.
 * Returns a user-facing error message if invalid, or null if valid.
 *
 * @param {string} value
 * @returns {string | null}
 */
export function validateTagDescription(value) {
  const trimmed = String(value ?? "").trim();
  if (!trimmed) {
    return "Enter a tag name.";
  }
  if (trimmed.includes(",") || trimmed.includes(";")) {
    return "Tag names cannot contain commas (,) or semicolons (;) because auto-tagging uses them to separate tags. Use '&' or 'and' instead.";
  }
  return null;
}
