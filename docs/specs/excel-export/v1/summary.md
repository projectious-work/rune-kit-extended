# Save a table as an Excel workbook

## In short

Users save a table as an Excel file. Numbers, amounts and dates arrive as real numbers and dates, to calculate and sort
with. The library makes the bytes, the application asks for the place and writes the file.

## What changes

| Topic | Before | After |
|---|---|---|
| Tables in Excel | By way of a CSV file, where Excel guesses each value | A workbook that says what each value is |
| Long numbers | Rounded by Excel | Kept to the last digit, as text |
| Several tables | One file each | One file with a sheet for each |

## What it looks like

![A table with a button for each file](design/export.png)

## What you decide

| Point | What it means |
|---|---|
| Values only | No formulas, colors, pictures or merged cells. The first row is bold and stays in view. |
| More than 15 digits become text | Excel cannot calculate with them. Otherwise it would change digits without a word. |
| Dates before March 1900 become text | Excel counts them wrongly. |
| Reading Excel files is not part of this | Pasting from Excel works already. |
| One more package | `miniz_oxide` packs the file. Its license allows any use. |

## Terms and idea explained

- **Workbook:** an Excel file. It has one or more sheets.

Example: Ada sorts 300 orders by amount and presses Excel. The file has the 300 rows in the same order, and the sum of the
amounts in Excel is the sum in the table.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the export | Show the buttons, call one function and write the file. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No digit of a number changes. | `XLS-010` |
| Text never runs as a formula. | `XLS-012` |
| A table that Excel cannot open is refused as a whole. | `XLS-014` |

## The contract in prose

A sheet has a name, columns with a title and a width, and rows of cells. A cell is empty, text, yes or no, a whole number,
an exact decimal number, a measured number, a date or a time. One function makes a sheet from the rows and columns of a
grid, another a workbook from sheets.

Decimal numbers show as many places as they have. Times are those on the clock of the time zone that the application names,
because Excel knows no zones.

The same sheets always give the same bytes. There is no name of a person, no date of creation and no path in the file.
