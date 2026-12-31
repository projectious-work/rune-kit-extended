# Phones and tablets can become supported

## In short

A small file says what each version of the library works with. Until now it could only call phones and tablets "being tried". Now they can
be listed as supported, but only after the example gallery ran on a real device.

## What changes

| Topic | Before | After |
|---|---|---|
| Phones and tablets | Always "investigated" | "Supported" after a run on a device |
| Everything else in the file | As it is | Unchanged |

## What it looks like

It is a text file with one entry for each kind of computer or device.

```toml
target = "aarch64-apple-ios"
tier = "investigated"
level = "build"
```

## What you decide

| Point | What it means |
|---|---|
| A real device | A simulator on a computer does not count. Without a phone or tablet to try, mobile stays "investigated". |

## Promises

| Promise | Kept by |
|---|---|
| Nobody reads "supported" about a phone that was never tried. | `CRC-014` |
| Programs that read the file today can still read it. | `CRC-002` |

## The contract in prose

The file lists for each system how far it was tried: it builds, its tests pass, or it was used and looked at. For a phone or tablet the
last step means the gallery on a real device. Only then may the entry say "supported". A check compares both and stops a wrong entry.
