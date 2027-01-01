# Build worlds from tiles

## In short

Developers build the ground and the walls of a game from small pictures of the same size. Maps can be drawn with the free editor Tiled and read from its files.

## What changes

| Topic | Before | After |
|---|---|---|
| Maps | Not offered | Layers of tiles, also from files of Tiled |
| Meaning of tiles | Not offered | Each kind says whether bodies, light and ways pass |
| Edges | Drawn by hand | The fitting picture is chosen by the neighbors |

## What it looks like

A map from a file, and the rectangles for its walls:

```rust
let map = TiledMap::read(&text)?;
for layer in &map.layers {
    let walls = layer.boxes(|tile| map.kinds.kind(tile).solid);
}
```

It draws nothing. The page Cave of the example, shown in `scene-light`, has it at work.

## What you decide

| Point | What it means |
|---|---|
| Only the common form of Tiled is read | Straight cells, a fixed size, no compression, tilesets inside the file. Everything else is named in the error. |
| There is no editor | Tiled is free and widely used. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Developers of games | Switch on `tiles` or `tiled`. In Tiled choose JSON, CSV layers and embedded tilesets. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A map that is not supported says why. | `TLM-021` |
| Walls have no gaps and no double parts. | `TLM-003` |

## The contract in prose

A layer is a list of numbers, row by row. 0 is empty; every other number names a picture and whether it is mirrored or turned. A table says what each picture means. From layer and table come the rectangles for bodies and the costs for ways.

A reader takes the text of a file that the host has opened. It gives layers, tilesets and objects, and it never opens another file.
