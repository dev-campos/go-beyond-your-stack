# Rust Roadmap

Rust Roadmap is a local browser app built in Rust for TypeScript and Node.js developers learning Rust. Choose fundamentals, a command-line tool, or a to-do API as your goal. The app uses the skill graph to identify gaps and build a path of short lessons you can resume.

## Run locally

Install Rust and Cargo. On Windows with the MSVC toolchain, install Visual Studio Build Tools with the **Desktop development with C++** workload to compile bundled SQLite. From the repository root, run:

```text
cargo run
```

Open <http://127.0.0.1:3000> and create a named profile. The app listens on the loopback interface and creates `.roadmap.sqlite3` for local profiles and progress. Use `ROADMAP_PORT` and `ROADMAP_DB` in your environment or local `.env` to override those defaults. You can switch between local profiles from the navigation. These profiles share one local app instance and have no sign-in.

## Use the roadmap

- **Profile and gaps** lets you change goals, record experience, rate skills, and add, skip, or restore skills. Changing goals keeps your saved progress and edits. Rate a transferable skill as **Can do it independently** to open its optional carryover check.
- **Roadmap** recommends a next lesson or an unfinished session. Prerequisites appear as advice, and you can try another lesson at any time. A passing answer completes the lesson. You can review submitted answers and restart the questions after completion.
- **Optional practice** groups prepared lessons by subject and level. With the tutor online, enter a topic, choose Basic, Advanced, or Expert, and generate a preview. Select **Save lesson** to add it to **Generated lessons** on both Optional practice and the roadmap. Saved lessons include setup instructions, an exercise, and four questions you can answer offline.
- **Rust reference** collects links to official Rust resources. Selected lessons also include Rust Playground examples. The [standalone Cargo project](learner/README.md) contains runnable CLI and API examples if you want to practice locally.

### Exploratory CLI

The exploratory CLI uses the same goal graph and saves its state separately in `.roadmap.json`.

```text
cargo run --bin rust-roadmap -- goal api
cargo run --bin rust-roadmap -- gaps
cargo run --bin rust-roadmap -- practice 10002 "I think assignment copies the string."
```

### Enable the learning agent

The app works offline by default. To enable the tutor, copy `.env.example` to `.env` and fill in `LLM_API_KEY` and `LLM_MODEL`. The template sets `LLM_CHAT_URL` to Groq's Chat Completions endpoint. For another OpenAI-compatible provider, set `LLM_CHAT_URL` to its full Chat Completions endpoint. You can also supply these as environment variables. Keep `.env` and learner data out of version control.

In a lesson's **Practice** panel, toggle the tutor online or offline when a provider is configured. The online tutor grades the reasoning in written answers. If grading fails, the app saves the written answer and offers a prepared multiple-choice check for that question without using up an attempt.

**Ask the tutor** accepts follow-up questions about the lesson, requests for another example, and compiler diagnostics. Past replies stay available offline, and the discussion leaves graded progress intact.

Browser tutor requests send task-specific context to the configured provider. Grading sends the current exercise and your answer. Follow-ups include the viewed attempt and recent discussion. Generation sends the requested topic, level, and goal. Browser requests omit profile names and stored experience, so avoid adding private information to tutor input.

### Verify the build

```text
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The HTTP regression tests launch isolated app instances with temporary SQLite databases and a mock tutor. They require neither an API key nor the live service.

### Product roadmap

- Let learners ask the tutor to suggest initial skill ratings from their saved experience. Explain each suggestion and let learners edit or confirm it before saving. Keep carryover checks as the way to verify prior knowledge.
- Add a starting-stack picker as more languages are supported. Give each new stack its own skill carryovers, lesson comparisons, and tutor context.
- Add authentication before offering shared hosted profiles.

## Proxify hackathon brief

**Build learning paths in an unfamiliar stack**

The following brief records the challenge and submission requirements from the starter kit.

Questions go to the [#hackathon-2026](https://proxify.slack.com/archives/C0CM2646JDD) channel in the network Slack.

### Your distance and stacks

Your distance (close, medium, or far) and available stacks are on your dashboard in the Proxify Hackathons app. Pick one stack for your solution and start building with it.

### In this repo

- **`README.md`**: the one you and your agents are reading now.
- **`skills.json`:** the skill graph, a simplified version of Proxify's skill taxonomy.
- **`.worklog/README.md`:** the completed work log.
- **`.worklog/agent-session-excerpt.md`:** selected, redacted exchanges from the build.
- **`STACK_TIERS.md`:** the stack tiers table, showing the stacks in each distance for every home stack.

The challenge required participants to build in their own repository, with their first project commit after kick-off.

### What you need

You need git and a coding agent signed in with your own account.

**Never keep a secret.** No keys, tokens or `.env` values in your repo, your logs or the data your service stores.

### The five core capabilities of your solution

All five core capabilities must be shown working on screen in your demo.

| Capability | It must |
|---|---|
| Skill profile | Store skills, levels, experience and goal (a role, a project or a new stack) of users. |
| Gap analysis | List the skills missing for the goal, starting from the skill graph. Additional skills can be added or removed. |
| Learning path | Show the path to achieve the missing skills. |
| Progress check | Tell when a step is done, what comes next, and what happens if the path changes. |
| Agent feature | Show how the use of LLM/agent changes the experience. |

Judges score every entry the same way. Your video must show the five core capabilities working. Then we score how idiomatic your code is in the stack you built in, and how well your agent feature works, including when an LLM call fails.

### Extensions

Done with the five core capabilities? Go further with features of your own, and show each one in your video. Extensions don't add points, but if two shortlisted entries are tied, the one with more extensions wins.

### Interface and running it

- Any interface works: API, command line or UI.
- Your README explains how to run it locally.

### Submission checklist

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

### Where to submit

Submit using the challenge page in the Proxify Hackathons app, **before Wed 9 Dec, 09:00 CET**. Results come on Mon 14 Dec, 12:00 CET.

### Rules reminder

- Solo.
- No client code or client data in your repo, your video or your examples.
- Your first commit comes after kick-off. Public templates, generators, libraries, plugins, and skills are fine; your own earlier code isn't, unless it's a public plugin or skill you wrote that other people already use.
- Build in one of the stacks that was assigned based on your distance tier. Solutions built in a different stack are discarded.
- Deadline: Wed 9 Dec, 09:00 CET.
