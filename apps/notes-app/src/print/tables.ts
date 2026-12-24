/** Characters across an A4 sheet at the size a note prints in (`styles.css`). */
const ACROSS = 74;
const SIZE_PT = 11;
const SMALLEST_PT = 6.5;
/** A longer word than this is an address or an identifier, and may break. */
const WORD = 14;
/** A table of at most this many rows is not split between two sheets. */
const TOGETHER = 12;
/** What a cell's own padding costs, in characters. */
const PADDING = 2;

/**
 * Make every table fit the paper.
 *
 * On screen a wide table scrolls. On paper what does not fit is cut, and WebKit
 * first shrinks the whole note to make room for it. Letting every cell break
 * anywhere fits any table and starves the short columns down to a letter a line.
 * So each column is told how wide its longest word is, and only a table that is
 * still too wide gets a smaller type; one that would become unreadable stops
 * there and breaks its words.
 */
export function fitTables(sheet: HTMLElement): void {
  for (const table of sheet.querySelectorAll("table")) {
    const words: number[] = [];
    for (const row of table.rows) {
      [...row.cells].forEach((cell, i) => {
        const longest = Math.max(...(cell.textContent ?? "").split(/\s+/).map((w) => w.length));
        words[i] = Math.max(words[i] ?? 1, Math.min(longest, WORD));
      });
    }
    if (table.rows.length <= TOGETHER) table.style.breakInside = "avoid";
    const across = words.reduce((sum, w) => sum + w + PADDING, 0);
    const size = Math.min(SIZE_PT, (SIZE_PT * ACROSS) / across);
    table.style.fontSize = `${Math.max(size, SMALLEST_PT)}pt`;
    if (size < SMALLEST_PT) continue;
    [...(table.rows[0]?.cells ?? [])].forEach((cell, i) => {
      cell.style.minWidth = `${(words[i] ?? 1) + PADDING}ch`;
    });
  }
}
