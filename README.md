# Go beyond your stack  

**Build learning paths in an unfamiliar stack**

This repo contains the info to get you started with this challenge and submit your solution.

Questions go to the [#hackathon-2026](https://proxify.slack.com/archives/C0CM2646JDD) channel in the network Slack.

## Your distance and stacks

Your distance (close, medium, or far) and available stacks are on your dashboard in the Proxify Hackathons app. Pick one stack for your solution and start building with it.

## In this repo

- **`README.md`**: the one you and your agents are reading now.
- **`skills.json`:** the skill graph, a simplified version of Proxify's skill taxonomy.
- **`.worklog/README.md`:** the work log template.
- **`STACK_TIERS.md`:** the stack tiers table, showing the stacks in each distance for every home stack.

Clone this repo, then copy these files into your own new repository and build there. You can't push to this one. Your first commit in your own repository comes after kick-off.

## What you need

You need git and a coding agent signed in with your own account.

**Never keep a secret.** No keys, tokens or `.env` values in your repo, your logs or the data your service stores.

## The five core capabilities of your solution

All five core capabilities must be shown working on screen in your demo.

| Capability | It must |
|---|---|
| Skill profile | Store skills, levels, experience and goal (a role, a project or a new stack) of users. |
| Gap analysis | List the skills missing for the goal, starting from the skill graph. Additional skills can be added or removed. |
| Learning path | Show the path to achieve the missing skills. |
| Progress check | Tell when a step is done, what comes next, and what happens if the path changes. |
| Agent feature | Show how the use of LLM/agent changes the experience. |

Judges score every entry the same way. Your video must show the five core capabilities working. Then we score how idiomatic your code is in the stack you built in, and how well your agent feature works, including when an LLM call fails.

## Extensions

Done with the five core capabilities? Go further with features of your own, and show each one in your video. Extensions don't add points, but if two shortlisted entries are tied, the one with more extensions wins.

## Interface and running it

- Any interface works: API, command line or UI.
- Your README explains how to run it locally.

## Submission checklist

| Item | What we need |
|---|---|
| Repository | A link to your code in your own public repository. |
| README | Names the stack you built in and explains how to run the service locally. |
| Stack | The stack you built in, entered in the submission form. |
| Demo video | Up to 3 minutes, screen recording only. All five core capabilities running on screen. Host it anywhere (YouTube, Vimeo, Loom) and send the link. |
| Decision log | Your main decisions and why you made them. Use the template, keep it under 200 lines, and be kind to the humans that will read it. |
| Agent files | Your agent configuration as it lives in your repo (for example AGENTS.md, hooks, plugins, a `.claude` folder), plus any session logs your tool keeps. There's no set format. Remove paths, emails and account IDs from your logs before you submit. |
| Git history | Keep it as it is: don't squash, rebase or force-push. |

If your tool keeps no session logs, you can still submit your solution. The downside is that your agentic engineering practice will not be reviewed.

## Where to submit

Submit using the challenge page in the Proxify Hackathons app, **before Wed 9 Dec, 09:00 CET**. Results come on Mon 14 Dec, 12:00 CET.

## Rules reminder

- Solo.
- No client code or client data in your repo, your video or your examples.
- Your first commit comes after kick-off. Public templates, generators, libraries, plugins, and skills are fine; your own earlier code isn't, unless it's a public plugin or skill you wrote that other people already use.
- Build in one of the stacks that was assigned based on your distance tier. Solutions built in a different stack are discarded.
- Deadline: Wed 9 Dec, 09:00 CET.
## Run Rust Roadmap locally

Rust Roadmap is a local browser app for learning Rust in short sessions. Choose a goal when you create a profile: learn Rust fundamentals, build a command-line tool, or build a to-do API. Each goal produces its own graph-derived gaps and lesson path. Each lesson supports written tutor feedback or offline multiple choice. Install Rust and Cargo, then run this command from the repository root.

The first release is designed for developers coming from TypeScript and Node.js. You can record your experience and skill levels in the profile.

```text
cargo run
```

Open <http://127.0.0.1:3000>. The app creates `.roadmap.sqlite3` for local profiles and progress. Windows builds require a C compiler for the bundled SQLite library. Use the MSVC Rust toolchain with Visual Studio Build Tools and the Desktop development with C++ workload.

Use **Profile and gaps** to change your goal, record experience, and add, skip, or restore skills. Changing goals keeps your completed lessons and skill edits. Return to an unfinished question from the roadmap. You can work through any goal in the browser, and the [standalone Cargo project](learner/README.md) lets you run the CLI and API examples locally.

### Exploratory CLI

The exploratory CLI uses the same goal graph as the browser and saves its progress in a separate local profile file.

```text
cargo run --bin rust-roadmap -- goal api
cargo run --bin rust-roadmap -- gaps
cargo run --bin rust-roadmap -- practice 10002 "I think assignment copies the string."
```

### Enable the learning agent

Copy `.env.example` to `.env`, then set `LLM_API_KEY`, `LLM_MODEL`, and `LLM_CHAT_URL` for your provider. The tutor uses an OpenAI-compatible Chat Completions endpoint. You can also supply these settings as environment variables.

The app stores profiles and progress locally. When you ask the tutor to grade an answer, it sends the exercise, answer, and starting stack to the configured provider. Follow-up questions also send the current attempt and recent discussion. Tutor calls leave out your profile name and stored experience. When grading is unavailable, the lesson preserves your written answer and switches to its prepared check. You can also switch modes manually in Practice.

**Optional practice** groups prepared lessons by subject and level. With the tutor online, pick a topic and level to generate a lesson with its own duration estimate. Saving the packet makes its examples and graded questions available offline.

Use **Ask the tutor** on a lesson for another example or a related question. The conversation is saved with that lesson and can be reviewed offline. Asking a follow-up does not change graded progress.

### Product roadmap

Add a starting-stack picker as more languages are supported. Give each new starting stack its own skill carryovers, lesson comparisons, and tutor context.
