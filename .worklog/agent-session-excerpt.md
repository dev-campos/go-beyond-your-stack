# Coding-agent session excerpt

Selected exchanges from the Codex build session. Speaker labels and headings
were added for context. The excerpt covers product steering and implementation
corrections. Local paths, account details, tool output, and unrelated discussion
are omitted.

## Practice schedule

> I think the learning paths this is what we are building:A path that fits into the 20 minutes before standup and still works after a day you missed.

The 20-minute target shaped the core lessons. Each lesson shows an estimate,
and longer electives have their own estimates. A learner can leave a lesson,
try another branch, and return to the saved checkpoint.

## Offline assessment

> Either the LLM confirms they did or if the LLM isn't available they have to answer a question if they don't get that right they are given another in the same subject just with a few changes, this way we can keep a few on the same subject as a completion gate

The builder then set the retry and remediation sequence. The browser
implementation keeps graded answers with their questions and offers a
walkthrough after three misses. A failed provider request preserves the written
answer and opens a locally graded check for the same question without using
an attempt.

## Local profiles

> why not for the v0 we just allow a user to type their name and be given their track, that way we allow multiple users from the start, we just add to the roadmap of future expansions adding auth

The browser app stores multiple named profiles in one local SQLite database.
The profile switcher has no sign-in. An HTTP regression test verifies that a
generated lesson can only be saved through its owning profile.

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
own requirements in the skill graph. Switching goals refreshes the skills
shown for rating while keeping saved ratings, edits, and lesson progress.

## Review and regression tests

> use all pieces of the cluster that you can not just references

The agent adapted the review workflow to Rust and SQLite and followed up on
built-in Codex review findings. HTTP regression tests cover preserving a
written answer through a tutor outage, saving a packet twice, and using the
original attempt when a learner submits a tutor follow-up from an older tab
after restarting a lesson.

## Generated lesson formatting

> the ``` is not converting to code block is the biggest issue

The builder shared an iterator example that displayed literal backticks. The
agent used the same code-block and inline-code rendering for the preview and
saved lesson, including existing packets. Retrying now clears the previous
error, and a successful request opens the save preview. Saved packets appear
under **Generated lessons** on the roadmap and Optional practice.
