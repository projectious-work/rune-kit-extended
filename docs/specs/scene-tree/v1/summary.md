# Say what belongs together in a scene

## In short

Developers build a world from parts that belong to others: the hook to the arm, the arm to the crane. If the crane turns, everything on it turns too. A part can be handed from one to another, such as a load from the truck to the hook, and stays where it is.

## What changes

| Topic | Before | After |
|---|---|---|
| Parts of a whole | The application computes each place | It moves the whole, and the parts follow |
| Changing what a part belongs to | Not offered | One call, without a jump |
| What views draw | A list that each application builds | One finished frame with all places, also between two steps |
| Repeating a figure or a building | By own code | Copy and put in, or read from a file |

## What it looks like

The hook follows the crane:

```rust
let mut tree = Tree::new();
let crane = tree.insert(None, Node::new("crane").at([10.0, 0.0, 0.0]))?;
let hook = tree.insert(Some(crane), Node::new("hook").at([0.0, 5.0, 2.0]))?;
tree.set_place(crane, Place3::default().at([20.0, 0.0, 0.0]))?;
let at = tree.matrix(hook).map(|m| m.origin()); // 20, 5, 2
```

The tree draws nothing. The playground of the scene gallery shows it.

## What you decide

| Point | What it means |
|---|---|
| The tree knows no meshes, lights or sounds | Each node carries what the application wants; the renderer and other parts look there. |
| One world direction for all | y is up, and figures and cars look along z, as in glTF files. |
| At most a million parts and 256 levels | Larger worlds are loaded in pieces. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with parts that belong together | Switch on `tree`, keep the tree in the model and draw its frames. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| What is handed over does not jump. | `STG-011` |
| Views never see a half-finished step. | `STG-020` |
| A file with a broken tree changes nothing. | `STG-030` |
| The same run gives the same places at every step. | `STG-032` |

## The contract in prose

A tree holds nodes. Each has a name, a place in relation to its parent, and data of the host. The model changes the tree within its step. After it, a frame tells where every node is in the world; the frame never changes, and views can keep it as long as they like.

Bodies of the physics have places in the world. The tree takes them over and computes the relation to the parent itself. A view that draws more often than the simulation computes asks for a frame between two others.
