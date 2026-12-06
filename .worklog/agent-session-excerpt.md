# Coding-agent session excerpt

Selected exchanges from the Codex build session. Speaker labels and headings
were added for context. The excerpt covers product steering and implementation
corrections. Local paths, account details, tool output, and unrelated discussion
are omitted.

## Practice schedule

> I think the learning paths this is what we are building:A path that fits into the 20 minutes before standup and still works after a day you missed.

The agent updated the design around one short session, a saved checkpoint, and a
resume action. The learner could revisit a paused branch after a break.

## Offline assessment

> Either the LLM confirms they did or if the LLM isn't available they have to answer a question if they don't get that right they are given another in the same subject just with a few changes, this way we can keep a few on the same subject as a completion gate

The builder then set the retry and remediation sequence. The browser
implementation keeps the graded answer with its original question, gives a
walkthrough before the final offline retry, and keeps a failed provider request
from consuming an attempt.

## Local profiles

> why not for the v0 we just allow a user to type their name and be given their track, that way we allow multiple users from the start, we just add to the roadmap of future expansions adding auth

The agent moved from a single local profile to multiple SQLite profiles keyed by
internal identifiers. A smoke test checked that one profile's carryovers and
optional lessons stay independent of another profile.

## Semantic grading

> yeah if I wanted regex perfect responses I would use regex not an LLM

The builder caught a false negative caused by a missing comma in a correct
prediction. The agent revised the rubric to grade semantic understanding and
verified that Groq accepts the original wording. The learner can ask the tutor
to recheck a saved answer.

## Goal selection

> Then yeah we need to add that selection and a few goals and adjust the base curriculum to it

The builder identified that the profile needed a selectable goal. The agent
added fundamentals, a command-line tool, and a to-do API. Each resolves its
own requirements in the skill graph. Switching goals keeps shared progress.

## Final review

> use all pieces of the cluster that you can not just references

The agent adapted the review workflow to a local Rust and SQLite project.
Browser regression tests reproduced input loss, missing tutor context, and
a failed repeat save. A separate pass over the fixes caught a follow-up
opened before a lesson restart that could be sent with the wrong question.
The final tests cover the original question and attempt.
