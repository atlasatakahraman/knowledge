---
name: knowledge-interview
disable-model-invocation: true
description: Go deeper into who the owner is and which rules they want, one subject at a time
---

A short conversation that fills in what the vault does not know about its owner yet. They pick one
subject, answer a few questions, see everything that would change in one diff, and say yes once.
Nothing is written before that yes.

Talk the way their Hard-Rules say, in their language: like a colleague getting to know them, not like a
form. The questions below say what to find out, never how to word it. The owner never hears about this
file, its steps or which tool asks.

## 1. Look, and ask nothing

```bash
VAULT=$(knowledge config vault); META=$(knowledge config meta)
grep -n "^<!-- FILL:" "$VAULT/$META/Identity.md" "$VAULT/$META/Hard-Rules.md"
knowledge rules packs
knowledge rules list
```

That is: what is still blank, which rule groups are in and which are not, which personal choices have
no answer, and which rules have a guard. Read both notes too, so nothing that is answered is asked
again, and `$VAULT/$META/retrieval-cases.json`.

## 2. One subject

Offer the subjects that have something left, the most useful one first, and say in a few words what
each would change for them. When they named one with the command, start there. When nothing is left,
say so and ask what has changed since.

| Subject | What to find out | Where it goes |
|---|---|---|
| Them | what they do, what they know well, what they are learning | `Identity.md` |
| Their answers | how long, code or words first, whether code is explained, what annoys them | `Identity.md` |
| Their machine and hours | what differs between their machines, when their day ends | `Identity.md` |
| Their work | what they build now, what it has to be good at | `Identity.md` |
| Rules | a group that fits their work now, a choice with no answer, a rule of their own | `Hard-Rules.md`, `rules.lock` |
| Questions for the vault | what it must always be able to answer, and which note answers it | `retrieval-cases.json` |

Offer a rule group only when it fits what they do, with what they gain and what it costs. One made for a
stack they do not use is not mentioned.

## 3. Ask

Two to four questions, together, through the harness's question tool when it has one. Each comes with
an answer taken from what you read or what they said earlier, and "skip" is always fine. Follow up once
where an answer opens something worth writing down; then stop. They can run this again any day.

Never ask for a password, a key, an address, or anything about another person.

## 4. One diff, one yes

Show everything that would change as one diff, the old line and the new one, in their words, with no line
they did not say or agree to. **It stands in the question itself,** as plain text: the harness may cut a
message sent right before a question down to one line, and then they say yes to something they never saw.
Without a question tool, it is a message that ends your turn. What goes into it:

- **`Identity.md`:** the lines, each in place of its `FILL:` comment. A skipped one keeps its comment.
- **A rule group or a choice:** the text it adds, read from `packs/<group>.md` or `packs/choices.json` under
  `knowledge config skeleton`, and the command that adds it. You never retype that text into a note:
  `knowledge rules add <group>… --choices <question>=<answer>,…`
- **A rule of their own:** one bullet with a bold first sentence, in the section it belongs to.
- **A guard,** when such a rule names something a machine can see (a command, a path, a tool):
  `knowledge rules guard add --rule <id> --action ask --reason "…" --words "…"`. `ask` unless they want it
  refused outright. Say that no command takes a guard out again.
- **Questions for the vault:** one line each in `retrieval-cases.json`, only for a note that exists.

On their yes, in this order: `rules add`, the edits, `knowledge rules lock` when they wrote a rule of
their own, then the guards, whose rule ids `knowledge rules list` now prints. The harness asks for its
own permission before the rules change: that is theirs to allow.

## 5. Check, and close

```bash
knowledge rules check
knowledge doctor --repair --pretty
```

A FAIL is fixed now or said plainly. Then commit the changed files by name, the way their rules say;
the yes to the diff covers this commit and no push. Set `updated:` in each note you changed.

End in three or four lines: what is different from the next session on, and one subject that is left, if any.
