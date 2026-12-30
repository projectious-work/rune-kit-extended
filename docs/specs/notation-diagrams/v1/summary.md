# Commutative diagrams and proof trees

## In short

Users see commutative diagrams and proofs as in a printed book, with formulas as labels. They can walk through the parts, hear
them in words, and see one way through a diagram stand out.

## What changes

| Topic | Before | After |
|---|---|---|
| Commutative diagrams | Not possible | Objects on a grid, arrows with their usual signs, arrows between arrows |
| Proofs | Only as text | A tree of statements with lines and the names of the rules |
| Formulas in drawings | Not possible | Any kind of drawing can use them in its texts |

## What it looks like

![One way through a diagram](design/pullback.png)

![A proof in the sequent calculus](design/proof.png)

![From statements to a drawing](diagrams/flow.toml)

## What you decide

| Point | What it means |
|---|---|
| Formulas are asked for | Texts between dollar signs become formulas only if the application says so. |
| Nothing is checked for truth | The library draws a diagram or a proof; it does not tell whether it is right. |
| Limits | 200 objects and 500 arrows; 2,000 statements and 200 levels. More are refused. |

## Terms and idea explained

- **Commutative diagram:** objects and maps between them, where all ways between two objects give the same result.
- **Proof tree:** each statement stands below those that it follows from, with a line between them.
- **Premise:** a statement that another one follows from.

Example: Mia reads a lesson on pullbacks. She presses "Over X", then "Over Y", and sees that both ways end in Z.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show diagrams or proofs | Turn on the features `drawings` and `math`, and give the arrows or steps. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Labels keep clear of names and arrows wherever there is room. | `NDG-024` |
| Nothing in a proof covers anything else. | `NDG-040` |
| A voice says what the signs of an arrow mean. | `NDG-026` |
| Bad data are refused with a reason. | `NDG-020`, `NDG-030` |

## The contract in prose

The application gives each object a column and a row, and each arrow its ends, its label and its look. The library makes
room for the labels, leads arrows around objects and puts two arrows between the same objects beside each other.

For a proof the application names the premises of each statement and the rule. The library places the tree. Every
statement, object and arrow can be selected and is read out in words.
