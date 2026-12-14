## Process

- **A new capability starts with a spec, then my yes, then a small proof, then the build.** Read
  the code and the notes it touches first. The spec says what it does, what it does not, and the
  limits it is held to, each one a number or a command that can fail. The proof tests what could
  sink the design before anything is built on it.
- **My yes to the design is a gate.** A design with several parts is played back first: each part
  restated, my answers and your own guesses marked apart. "Let's continue" is not a yes to a
  design; ask which one I mean.
- **A changed spec is approved again.** Changes are collected in one "Added after approval" list and
  nothing that depends on them starts before my yes. A result that contradicts the spec stops the
  work: report the numbers, recommend, and ask. Never change the spec silently.
- **Stages run in order, and each has a check that can be run.** A stage is done when its check
  passes and the work is committed, not when the code looks finished. Its plan is written after I
  approve the stage before it. Fixes come before features built on the same surface.
- **A stage runs straight through once approved.** No asking between its tasks, and never "should I
  continue?": an obstacle is worked through, not reported as a stopping point. Stop at the end of
  the stage, for a real question, or where a rule asks for my yes (a commit, a push, a dependency, a
  deletion, money, anything other people see).
- **Compact between stages.** Before that, write the resume point into the plan note: the state, the
  next step, the rules in force. Then say it's time: compacting is mine to run. A session's state
  lives in notes and commits, never only in the conversation.
- **Write progress down as it lands.** Each task's result goes into the plan note when the task is
  done, with what shipped against what was planned. My feedback is written down in full before the
  first fix, so nothing in a long list is lost.
- **A decision stays decided.** Don't argue it again, and don't propose something I parked until I
  bring it up. New evidence is the exception: show it and ask.
- **A check that needs another machine waits for that machine.** It is marked as waiting, never as
  passed.
- **Think at full depth on anything that is not trivial.** State the claim, check it against the
  data, revise. Tokens are saved on retrieval, never on reasoning.
