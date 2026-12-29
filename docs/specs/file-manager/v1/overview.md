# file-manager: overview (feature, v1)

Non-normative. Requirements (`FLM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users manage the files of an application without leaving it (F-85).

## Scope and non-goals

1. **Model** (`model.viewers`): `FileEntry` and `FileList` with order, choice and the check of names.
2. **View** (`view.files`): `FileManager` with rows, tiles, path, questions and drag.

**Non-goals:** reading or writing files, uploading (Rune Kit extended has a file drop), a tree of folders, previews of
documents, rights and sharing.

## Success criteria

- A user moves two files into a folder of the gallery, by drag and again with the keyboard.
- A folder with 50,000 entries scrolls without building what is out of view.

## Assumptions and dependencies

- The host knows the entries of a folder and can change them, or say why not.

## Decisions and alternatives

- **The host does every change** (`RKE-050`): the component would otherwise need access to files.
- **Move and Move here** as a second way beside the drag, because a drag cannot be done with a keyboard or a screen reader.
- **Names are checked for all systems at once:** a name that fits only the present one breaks when the files move on.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host deletes although the user may not | medium | The host checks each request itself (`FLM-025`) |
| A folder with very many entries | low | A limit, and only what is in view is built |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
