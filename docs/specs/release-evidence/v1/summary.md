# Anyone can check a release

## In short

Each release gets files that say what is in it, from which state it was made and where it was tested. A page explains how to check them.
One command makes the files, and another one makes sure that no promise of the library is without a named proof.

## What changes

| Topic | Before | After |
|---|---|---|
| List of parts by others | One list, adapted by hand | One list for each package, made by one command |
| State it was made from | Only in the list of parts | A record with the state, the tools and the tested systems |
| Proof of each promise | Looked up by hand for a part of the library | Checked for the whole library |
| Explanation for users | One sentence in the release text | A page of the documentation |

## What it looks like

![Checking a download](design/check.txt)

## What you decide

| Point | What it means |
|---|---|
| No signature | The sums show a damaged file, not a forged one. A signature would need a key that you keep. |

## Terms and idea explained

- **Bill of materials:** the list of all parts by others that are in a program, with version and license.

Example: Mira's company allows only some licenses. She reads the list of parts of the release and sees them all before she uses it.

## Status

| Step | State | Deviation |
|---|---|---|
| Commands with their tests | done | None |
| Page of the documentation | done | None |
| Files of v1.0.0 | not started | They need the finished release |

## Promises

| Promise | Kept by |
|---|---|
| You see every part by others. | `RLE-010` |
| You see from which state the release was made. | `RLE-011` |
| You can make the same files yourself. | `RLE-014` |
| No promise of the library is without a named proof. | `RLE-001`, `RLE-002` |

## The contract in prose

The release is source code, so the files describe source code. The command makes them only from the state of the tag, and
refuses if the version or a tested system belongs to another release. A trial is possible at any time and is marked as one. The files hold no folder of the computer that made them. What a test is
worth still has to be judged by a person.
