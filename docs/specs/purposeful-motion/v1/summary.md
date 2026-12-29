# Four quiet movements that help to follow a change

## In short

When something on the screen comes, goes or moves, a short movement can show where. This part gives four such movements that every
new component uses, all with the same speed.

## What changes

| Topic | Before | After |
|---|---|---|
| Something new appears | At once or with Rune's default | It rises a little and fades in |
| A line unfolds | At once | It grows open |
| Something changes its place | Rune's default | It travels there, with the speed of the theme |
| Another content appears in the same place | At once | It fades over |

## What it looks like

![The example Movements: buttons, three steps and their details](design/example.png)

A still picture shows only where the movements start. The example "Movements" on the gallery page
"States and notices" shows them.

## What you decide

| Point | What it means |
|---|---|
| Only four | No decoration such as confetti or glittering borders. |
| At most 0.4 seconds | Nobody has to wait for a movement; buttons work at once. |

## Promises

| Promise | Kept by |
|---|---|
| Whoever asks the computer for less motion sees nothing slide. | `MOT-003` |
| A movement never blocks a button. | `MOT-004` |
| Nothing moves by itself. | `MOT-006` |

## The contract in prose

Each movement answers a question: where did this come from, what belongs to this, where did it go, is this something else? The theme
sets the speed for all of them. If a movement is reversed halfway, it turns around where it is. If the computer asks for less motion,
things change at once or with a short fade.
