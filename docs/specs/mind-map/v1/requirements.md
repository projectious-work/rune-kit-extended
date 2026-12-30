# mind-map: requirements (feature, v1)

Normative, *EARS* style. IDs `MMP-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Arrangement

- **MMP-010** No concept SHALL touch another concept or a bar that does not belong to it, for every map within the limit.
- **MMP-011** The branches SHALL stand around the middle clockwise from the top, in the order of the application. A single
  branch SHALL stand at the right.
- **MMP-020** WHERE one branch of a concept outside the middle has at least five levels and more than all others there, it
  SHALL lead straight on.
- **MMP-012** Concepts SHALL get smaller outwards for three levels, and each SHALL be large enough for its name. A name
  SHALL break only between words, after a hyphen and at soft hyphens. IF a name has more than 60 characters, THEN the
  drawing SHALL cut it with an ellipsis, and its part SHALL keep the whole name.
- **MMP-013** A bar SHALL grow out of both circles with a soft curve and SHALL have one width in between.
- **MMP-015** All concepts directly around one concept SHALL have the same size.

## Look

- **MMP-016** The middle SHALL have the color of text and each of its branches one color of the series. A quiet concept
  and those that hang on it SHALL be pale with an outline in the color of their branch.
- **MMP-019** The color of the middle SHALL run out along the bars that leave it. All other areas SHALL have one color.

## Use

- **MMP-017** Every concept SHALL be a part that can be selected, with its whole name, its second line and the name of the
  concept that it hangs on, as far as that is shown. Parts SHALL be read branch by branch.

## Limits and errors

- **MMP-014** If there is not exactly one concept without a parent, an identity occurs twice, a parent is unknown, concepts
  hang on themselves, or there are more concepts than the limit, then the model SHALL refuse the map with a code.

## Quality

- **MMP-018** A map with as many concepts as the limit allows SHALL be drawn whole.
- **Interaction capability (accessibility):** color never tells anything alone: branches are told apart by their place, and
  quiet concepts by their outline (`MMP-016`).

## Security and data

Names may be personal data. They are held in memory only and drawn as plain text. *Denial of service:* the number of
concepts and the shown length of a name have limits (`MMP-012`, `MMP-014`). No secrets, authentication or cryptography.
