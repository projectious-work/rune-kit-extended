# QR codes and barcodes to scan

## In short

Applications can show QR codes and the usual barcodes, for tickets, parcels and articles. They are made on the device;
nothing is sent anywhere.

## What changes

| Topic | Before | After |
|---|---|---|
| QR code | Not available | Any text, in four levels of protection against damage |
| Barcodes | Not available | Code 128, Code 39, EAN-13, EAN-8 and UPC-A |

## What it looks like

![Three codes](design/codes.png)

## What you decide

| Point | What it means |
|---|---|
| Always dark on light | Also in a dark theme, because many scanners need it. |
| Only showing | Reading codes with the camera is not part of it. |
| Our own code instead of a foreign library | The library makes the codes itself. They were compared with two other programs. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Codes are correct in all sizes. | `BAR-001`, `BAR-003` |
| A wrong check digit is refused, not printed. | `BAR-004` |
| A text that is too long is refused, not cut. | `BAR-002` |

## The contract in prose

The application gives a text and gets a code or a reason why it is not possible, such as a letter that the kind does
not know. The check digit of an article number is added if it is missing.

The code is drawn with sharp edges and the light zone around it that scanners need. A name says what the code is for;
the text below it is shown for barcodes and, if wanted, for QR codes. On a narrow window the code gets smaller in
steps that stay sharp.

An application switches the codes on with the feature `special-inputs`.
