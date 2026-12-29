# Look at images one by one or in comparison

## In short

Users go through several images, and compare two images with a line that they drag over them.

## What changes

| Topic | Before | After |
|---|---|---|
| Several images | One after the other in a list | One large image, buttons, a swipe and a strip of small ones |
| Before and after | Two images side by side | One image over the other with a line between them |

## What it looks like

![The page Images](design/images.png)

![The same page on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| No movement by itself | The carousel never goes on alone. |
| The first image gives the shape | If the second image of a comparison has another shape, it is cut at the edges, and a sentence says so. |

## Terms explained

- **Carousel:** several images of which one shows, with ways to the next one.

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Load the images and give each a description. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Each image has words for those who cannot see it. | `MVW-001` |
| Nothing moves by itself. | `MVW-012` |
| Everything works with the keyboard. | `MVW-011`, `MVW-013` |

## The contract in prose

The application gives a list of images. Each has an identity, a description and, if wanted, a title. It is ready, on its way
or failed with a reason, and the component shows either. Buttons, arrow keys, a swipe or the strip of small images lead to
another one; the application is told which, so that it can load it.

The comparison lays the second image over the first. A line divides them; it follows the pointer, a finger and the arrow
keys.
