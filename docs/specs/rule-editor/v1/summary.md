# An editor for rules: when, if, then

## In short

Users write rules in the form of a sentence: when something happens, if conditions hold, then do this, otherwise that. They can try a rule
with an example before it is used.

## What changes

| Topic | Before | After |
|---|---|---|
| Conditions | Only for the columns of a table | For any values that the application names |
| Rules | Each application builds its own editor | One editor for triggers, conditions, actions and branches |

## What it looks like

![A rule after a trial run](design/trial.png)

![A step on its way](design/carried.png)

![On a phone, in German](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| A condition on something that is gone never holds | A rule rather does too little than too much. |
| The library runs no rules | The application runs them and computes the trial run. |
| At most 100 steps in 5 levels | More are refused. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Joint security test | not started | None |
| Trial on a real phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Name triggers, actions and values, store the rules, and run them. |

## Promises

| Promise | Kept by |
|---|---|
| A rule never loses what it names, also when that is gone. | `RUL-035`, `RUL-045` |
| A trial run carries nothing out. | `RUL-052` |
| Everything works by keyboard. | `RUL-011`, `RUL-043` |

## The contract in prose

The application lists what can happen, what can be done, and which values are known. A rule names one trigger, conditions, and steps for both
cases. A step is an action or a branch with conditions of its own.

The editor proposes each change as a whole new rule. The application takes it over or not, and the editor shows what the application has.
