# chemical-notation: acceptance journeys (feature, v1)

## Journeys

1. **Data sheet.** A table shows the formula of each substance in a cell; a page shows its structure from SMILES. The
   user copies the formula into a mail (`CHN-001`, `CHN-010`, `CHN-050`, `CHN-051`).
2. **Lesson.** A pupil turns on all carbon atoms of a molecule and turns them off again (`CHN-020`, `CHN-051`).
3. **Reaction on a phone.** A scheme of four substances stands in one line in a wide window and below each other at 360
   points (`CHN-030`, `CHN-052`).
4. **Own text.** The user writes a molecule with an unknown element. The page says where the fault is, and the last
   drawing stays (`CHN-003`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CHN-001` to `CHN-041` | test | `src/model/chemistry/tests.rs`; `CHN-015` in `chn030`, `CHN-030` in `chn031` |
| `CHN-012`, `CHN-013` | analysis | 1,709 molecules and writings compared with RDKit during development: none wrong, 53 double bonds in rings counted by `unshown` |
| `CHN-050` to `CHN-056` | test | `tests/chemistry.rs` |
| `CHN-020`, `CHN-030`, `CHN-052` | inspection | the page `chemistry` of the gallery, light and dark, at 1,200 and 360 points; formulas beside the output of LaTeX with mhchem and chemfig |
