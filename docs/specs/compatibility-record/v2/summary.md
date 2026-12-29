# The compatibility file also names the theme

## In short

A small file says for each version of the library what it works with, for example which version of Rune. If the library offers
the look of projectious.work, the file now also says which version of that theme belongs to it.

## What changes

| Topic | Before | After |
|---|---|---|
| Entry for the theme | None | Package, address and exact version, if the library uses the theme |
| Everything else in the file | As it is | Unchanged |

## What it looks like

It is a text file with a few lines more: package, address, version and commit of the theme.

```toml
[theme]
package = "rune-theme-projectious"
git = "https://github.com/projectious-work/rune-theme-projectious"
tag = "v0.2.0"
rev = "0123456789abcdef0123456789abcdef01234567"
```

## What you decide

| Point | What it means |
|---|---|
| The entry | Whoever builds an application reads there which version of the theme to take. |
| Commit and version name | The commit counts, because a version name can be moved to other content. The name alone was rejected for that reason; it stands beside the commit for people. |
| A remaining risk | The check opens no connection. If the version name belongs to another commit, only a person notices it, at the release. |

## Promises

| Promise | Kept by |
|---|---|
| The file names the version that is really used. | `CRC-028` |
| At a release, the file names the released version of the theme. | `CRC-029` |
| Programs that read the file today can still read it. | `CRC-002` |

## The contract in prose

The file lists the version of the library, of Rune, of the tools and the computers it was tried on. A check compares the
versions, addresses and parts in it with the settings of the library, so that they cannot go out of date unnoticed. For the theme
it compares package, address and commit. People review the rest: what was tried on which computer, and whether the version name of
the theme belongs to the commit. The entry for the theme is missing as long as the library does not use the theme.
