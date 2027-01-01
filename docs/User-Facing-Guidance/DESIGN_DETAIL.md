# Design Detail

Double-click any design card in [Browse](#/designs) to open its detail page. Here you can inspect full technical metadata, update tags and notes, open the design file in your embroidery software, or print a summary sheet.

---

## Inspect design preview and true scale (1:1)

- **Preview image**: Shows the rendered embroidery design with thread paths and colours.
- **Actual Size (1:1)**: Click **Actual Size (1:1)** above the image to display the design at its true physical dimensions in millimetres. This makes it easy to assess stitch density and column widths on small designs or alphabet glyphs. Click **Fit to Frame** to return to container-fitting zoom.
- **Generate 3D Preview**: Click to render a realistic 3D thread simulation preview.

---

## Update ratings, notes, and metadata

1. **Rating**: Click the stars (1 to 5) to rate the design, or click **clear** to remove a rating.
2. **Stitched status**: Click **Mark as Stitched** (or **Mark as Not Stitched**) to track designs you have completed.
3. **Notes**: Type in the **Notes** box and click **Save**.
4. **Designer & Source**: Change the assigned designer, source, or hoop, then click **Save**.
5. **Archive status**: Click **Archive design** (or **Unarchive design**) at the bottom of the right-hand column to hide or restore the design in the default Browse view without touching files on disk. Archived designs display an **Archived** badge next to the filename.

---

## Edit and verify tags

1. In the **Tags** card, click **Choose tags…**.
2. Drag the tag window by its title bar if you want to move it aside and inspect the design preview underneath (double-click the title bar to re-centre it), or drag its edges or bottom-right corner to resize it (your preferred size is remembered; double-click any resize edge or corner to reset).
3. Tick or untick checkboxes to change **Image tags** and **Stitching tags**, or type in the search box to filter or create a new tag.
4. Click **Done**.

Saving tags automatically marks the design as human-verified, protecting it from being altered by automated batch tagging.

---

## Open design or show in Explorer

- **Open in Editor**: Click **Open in Editor** to launch the stitch file with your computer's default embroidery software.
- **Multiple formats & badges**: When a design folder contains multiple machine stitch formats (such as `.pes` and `.jef`) alongside digitising master files (such as `.eof`), clickable badges are shown for each format:
  - Hover over any badge to see its individual stitch count.
  - Click any format badge to launch that specific file directly in your default software.
  - Badges are ordered with your master format first (e.g. `Master (EOF)`), followed by stitch formats prioritised according to your preferred stitch format setting in [Admin → Settings](#/admin/system/settings).
- **Show in Explorer**: Click **Show in Explorer** to reveal the design file and its sibling formats in Windows File Explorer.

---

## Print a design worksheet

1. Click **Print View** in the top navigation strip.
2. A clean, printable summary opens showing the design image, dimensions, stitch count, thread colours, and notes.
3. Click **Print** (or press <kbd>Ctrl+P</kbd>) to print to your printer or PDF.

---

## If something goes wrong

| Problem | What to do |
|---|---|
| Open in Editor does not open your software | Configure Windows file associations: right-click the stitch file in Windows File Explorer, choose **Open with… → Choose another app**, select your embroidery software, and tick **Always use this app**. |
| The design shows "File missing on disk" | The stitch file has been moved or deleted outside the app. Reconnect the storage drive, or remove orphaned records in [System → Library Discrepancies](#/admin/system/orphans). |

---

## Related guides

- [Search and Filtering](SEARCH_AND_FILTERING.md)
- [Bulk Tagging Guide](BROWSE_BULK_ACTIONS.md)
- [Colour Counts](COLOUR_COUNTS.md)
- [Projects](PROJECTS.md)
