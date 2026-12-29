# media-views: requirements (feature, v1)

Normative, *EARS* style. IDs `MVW-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Images

- **MVW-001** Each image SHALL have an identity, a description for assistive technology and an optional title. The library
  SHALL load and decode nothing.
- **MVW-002** An image SHALL show whole. One on its way and one that failed SHALL say so, the latter with the reason of the
  host.

## Carousel

- **MVW-010** The carousel SHALL show one image, its title, its place among the others and a strip of small images. IF the
  shown image leaves the list, THEN the first SHALL show.
- **MVW-011** Buttons, arrow keys, Home and End, a swipe and the strip SHALL show another image. At an end the button that
  leads on SHALL do nothing and keep the focus. The host SHALL be told each new image once.
- **MVW-012** The carousel SHALL NOT move by itself.

## Comparison

- **MVW-013** The line SHALL follow a drag, a press and the arrow keys, from one edge to the other, and SHALL be a slider
  with its share as value. A drag that is called off SHALL put it back.
- **MVW-014** The first image SHALL give the shape. IF the second has another one, THEN a sentence SHALL say so.

## Look and use

- **MVW-020** Distances, colors and type SHALL come from the design layer, texts from `ViewerMessages`. Separate controls
  SHALL stand apart by `space.related`. Everything SHALL fit into 360 points, and WHERE the `Kit` has touch
  sizes, every control SHALL be at least 44 points high and wide.

## Quality

- **Interaction capability (accessibility):** 0 actions need a pointer (`MVW-011`, `MVW-013`).
- **Interaction capability (operability):** 0 images change without an action of the user (`MVW-012`).

## Security and data

The host decodes images and answers for their limits. Titles and descriptions are drawn as plain text.

**Data and class:** images and their texts; class set by the host. They are held in memory only, and debug output holds no
texts. **Secrets, authentication, cryptography:** none.
