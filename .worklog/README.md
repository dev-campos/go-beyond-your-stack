# Work log

## About the build

| Item | Decision |
| --- | --- |
| Stack | Rust |
| Interface | Browser UI served by Rust. Exploratory CLI prototype. |
| Coding agent | Codex, `gpt-6.2-sol`. |
| Tutor LLM | Groq, `openai/gpt-oss-20b`. The environment template uses Groq's Chat Completions endpoint. |
| Extensions | Skill carryover checks, lesson tutor chat, generated offline packets, prepared electives by level, Rust references, and runnable Playground examples. |

## Linking decisions to Git

Use one `Decision: Dn` trailer per applicable decision. Find the original commit and follow-up changes with `git log --grep="Decision: Dn$" --oneline`. The entries record choices made during the build. Later decisions can supersede earlier scope, such as D18 expanding the path described in D9.

## Decisions

### D1. Keep planning independent of tutor calls

- **Context** Predictable gap edits and progress during provider outages.
- **Options considered** LLM-generated plans or deterministic planning from the starter graph.
- **Choice** Use the graph for planning and give the tutor only the current exercise and relevant learner context.
- **Why** Progress works offline. The tutor personalizes feedback on a real answer.
- **Agent role** The builder redirected the agent from code review toward selective context loading and the Practice teaching loop.
- **Commits** `aeb6cf5`.
- **Looking back** The CLI prototype passed a simulated outage and returned live Groq feedback. Its opening sentence misread the learner's answer even though it explained the move correctly. Check feedback accuracy before using it to grade completion.

### D2. Design for resumable 20-minute sessions

- **Context** Practice previously took about an hour. The challenge suggested a session that fits before standup and survives a missed day.
- **Options considered** Hour-long lessons or short sessions with saved checkpoints.
- **Choice** Teach one outcome at a time, open each lesson with a brief explanation, and resume at a saved checkpoint. Keep concept questions available while learners are away from their development machine or troubleshooting setup.
- **Why** A learner can make progress in short blocks without replaying a lesson after a break.
- **Agent role** The builder chose the 20-minute challenge prompt and kept the Practice sequence.
- **Commits** `aeb6cf5`.

### D3. Gate completion with online and offline feedback

- **Context** Completion should reflect understanding during tutor outages as well as normal use.
- **Options considered** Self-reported completion, running learner code in the app, or tutor assessment with locally graded questions.
- **Choice** Explain each miss. After three misses, provide a walkthrough and a fourth question. After the fourth miss, offer a fresh round on a later day, with a reference link for offline practice or targeted coaching when the tutor is available.
- **Why** The learner gets useful feedback in both modes without an in-app code runner.
- **Agent role** The builder rejected self-confirmation and specified the retry and remediation sequence.
- **Commits** `aeb6cf5`, `d521e20`.
- **Looking back** Verified that a simulated provider outage preserves the written answer and allows local grading. Live tests confirmed that equivalent wording passes and feedback addresses the reasoning behind the answer.

### D4. Advise on prerequisites without locking lessons

- **Context** Learners may get stuck on one branch and be ready for another.
- **Options considered** Strict sequencing or a branching roadmap with recommendations.
- **Choice** Keep lessons open, show unmet prerequisites, and preserve paused checkpoints.
- **Why** Learners can use their time on another topic while they work through a difficult concept.
- **Agent role** The builder corrected the initial sequence-based proposal and separated navigation from assessment.
- **Commits** `aeb6cf5`.
- **Looking back** Verify that learners can return to a paused prerequisite after trying a dependent lesson.

### D5. Show confirmed carryovers on the roadmap

- **Context** Home-stack experience may transfer, but a tool name does not establish a specific skill.
- **Options considered** Infer from the profile, require placement before showing the roadmap, or offer optional guided placement afterward.
- **Choice** Show the roadmap first. Offer an optional three-question check for transferable skills rated independent. Use written answers online and multiple choice offline. Mark confirmed carryovers on visible cards.
- **Why** Learners can start immediately and initiate a carryover check from a relevant card when it helps.
- **Agent role** The builder chose visible carryover cards and requested online guidance with an offline question set.
- **Commits** `2c6e07e`.
- **Looking back** Check that confirming carryover updates gaps while preserving the distinction from gate completion.

### D6. Use grouped cards and dedicated lesson pages

- **Context** The demo needs readable progress and enough space for code and tutor feedback.
- **Options considered** CLI or browser. For the browser, node graph or grouped cards, and modals or dedicated pages.
- **Choice** Use the browser for the learning experience and keep the early CLI as a prototype. Serve grouped roadmap cards from Rust. Give placement its own page and each lesson a dedicated page with practice, tutor chat, and references. Lead with an unfinished session or the next recommended lesson.
- **Why** The roadmap stays easy to scan, while the lesson has room for code and conversation.
- **Agent role** The agent prototyped a CLI. The builder chose a visual layer, grouped cards, and dedicated pages.
- **Commits** `aeb6cf5`.
- **Looking back** Verify that refreshing either page restores the right conversation and checkpoint.

### D7. Practice in a standalone Cargo project

- **Context** A TypeScript and Node.js developer needs practice with the real Rust toolchain.
- **Options considered** In-browser code execution or a standalone local project. A novel capstone or a familiar to-do API.
- **Choice** Offer a bare-bones Cargo project and setup guide as optional hands-on practice. Increase exercise complexity toward an in-memory to-do API. Let learners complete the path in the browser by passing comprehension gates.
- **Why** Learners practice installing and running Rust in a familiar problem domain.
- **Agent role** The builder chose the standalone project and asked for increasing complexity as the learner progresses.
- **Commits** `2c6e07e`.
- **Looking back** Verify setup in a clean environment and check the capstone timing.

### D8. Persist local learner profiles in SQLite

- **Context** Learners need their conversations, attempts, and progress to survive restarts.
- **Options considered** A local JSON file, an embedded SQLite database, or a local Postgres server.
- **Choice** Store multiple local profiles in SQLite. Learners enter a display name to start the default roadmap and select an existing profile to return. Keep curriculum in versioned files and defer authentication.
- **Why** Attempts and progress persist across restarts. The roadmap derives completion from passing attempts. The profile picker handles multiple learners on one local instance.
- **Agent role** The builder raised Postgres, confirmed SQLite, then proposed multiple named local profiles for the prototype.
- **Commits** `aeb6cf5`.
- **Looking back** Verify that switching profiles keeps conversations and progress independent and that restarting restores the selected profile's checkpoint.

### D9. Start with one authored path in the browser

- **Context** The build needs a complete learning experience with a browser interface, durable progress, and live and offline tutor flows.
- **Options considered** Author both a Rust API path and a Rust CLI path, or complete one to-do API path with an editable roadmap.
- **Choice** Ship the to-do API path. Demonstrate path changes through gap edits and confirmed carryovers.
- **Why** One complete path gives learners a usable project and leaves time to verify progress and tutor behavior end to end.
- **Agent role** The builder prioritized a complete browser experience with SQLite and a working tutor and agreed to cut the second path.
- **Commits** `aeb6cf5`.
- **Looking back** Verify every core capability against the one path.

### D10. Let learners ask the tutor to go deeper

- **Context** A short core path should leave room for learners who want more practice or have questions beyond the authored lessons.
- **Options considered** Limit the tutor to guided lessons, add generated sections to the roadmap, or let learners save follow-up topics for chat.
- **Choice** Keep the core path short. In each lesson, the tutor can explain an answer, give another example, or suggest an exercise. Learners can reopen saved conversations from that lesson.
- **Why** Learners can deepen their understanding while the core path stays short and usable offline.
- **Agent role** The builder confirmed the short curriculum and added the requirement for deeper practice and new topics.
- **Commits** `ab4afa4`.
- **Looking back** Verified that asking a follow-up preserves the checkpoint and saved replies remain visible offline.

### D11. Offer custom skill packets alongside the core path

- **Context** Some learners want niche skills beyond the authored to-do API path.
- **Options considered** Catalog-only skill additions or a prepared catalog plus tutor-generated custom packets.
- **Choice** Offer a prepared catalog in either mode and custom packet generation when the tutor is online. Show the preview on success and clear stale errors on retry. Format saved and previewed code as code blocks, and list saved packets under Generated lessons with persistent progress.
- **Why** Learners can explore a specific interest and resume it offline without expanding the required curriculum for everyone.
- **Agent role** The builder asked for complete packets for custom skills online and a prefilled set offline.
- **Commits** `2c6e07e`, `d9e844d`.
- **Looking back** Verified a live packet during development. Regression tests cover errors, successful preview responses, escaping generated markup, formatted code, and repeat saves.

### D12. Map the Rust course onto the starter graph

- **Context** The starter graph has reusable web skills and no Rust nodes. Several Rust topics can be learned in parallel.
- **Options considered** Follow the starter format as a single chain, or preserve the starter graph and add course-specific prerequisite links.
- **Choice** Preserve the starter graph and add Rust skills in `rust-skills.json`. Use API, REST API, and JSON for transferable knowledge. Keep learning prerequisites separate from taxonomy parent links.
- **Why** The learning path can branch after the fundamentals and keeps prior web experience visible without assuming it covers Rust-specific skills.
- **Agent role** The builder approved the lessons. The agent inspected the starter graph and proposed the IDs and dependencies.
- **Commits** `2c6e07e`.
- **Looking back** Verify reachability, carryovers, and retained checkpoints when gaps change.

### D13. Build one browser lesson first

- **Context** The learner needs a browser preview early enough to try the course and give feedback.
- **Options considered** Implement the entire course first, or build one lesson through the browser, SQLite, and an offline completion gate.
- **Choice** Render the roadmap from Rust with a local HTTP server, support named profiles, and make ownership the first interactive lesson.
- **Why** One working lesson lets the builder evaluate the UI and retry flow before writing the rest of the curriculum.
- **Agent role** The builder asked to see the basic setup before iterating. The agent chose the initial styling and server-side forms.
- **Commits** `aeb6cf5`.
- **Looking back** The builder found ownership too advanced as an entry point and asked for feedback on the original question. The next slice starts with Cargo, functions, and `println!`, locks submitted answers for review, and validates live and offline grading in the browser.

### D14. Let learners switch tutor modes in Practice

- **Context** The learner should be able to demonstrate or use the offline experience on demand.
- **Options considered** Show offline mode only after provider failure, or add a manual toggle.
- **Choice** Put the toggle beside the tutor status and save the mode per profile. Allow completed lessons to be replayed. Show a loading state while the tutor is grading.
- **Why** Switching modes keeps the learner on the same question and makes the offline experience easy to show.
- **Agent role** The builder requested a small toggle for the demo. The agent kept automatic failure recovery available as well.
- **Commits** `d521e20`.
- **Looking back** Verified offline grading with zero provider calls and automatic fallback after an outage. Added a restart action for replaying questions after completion while retaining earned progress.

### D15. Pair practice with runnable examples and targeted references

- **Context** Learners need to try examples and understand compiler output even before installing Rust.
- **Options considered** Embed a terminal, link to the official Rust Playground, or leave all hands-on work in the learner project.
- **Choice** Open authored fundamentals in the Playground. Add contextual docs and prepared electives. Use the live tutor for personalized diagnostic help.
- **Why** Learners can verify a prediction quickly. The full project can still be run locally.
- **Agent role** The builder proposed docs, extra lessons, and browser execution. The agent compared established Rust learning tools and recommended a smaller first integration.
- **Commits** See the `Decision: D15` trailer.
- **Looking back** Verified all five snippets with the Rust compiler, including the intentional E0382 example, and completed each new elective with the tutor offline.

### D16. Keep each lesson focused on one outcome

- **Context** Learners may need a short introduction or want to study the same subject in more depth.
- **Options considered** Fixed core and elective lessons, or alternate lengths for one lesson.
- **Choice** Keep the basic Cargo lesson in the core path. Add separate elective lessons on targets and workspaces, each with its own estimate and checkpoint. Prerequisites guide learners without locking the lessons.
- **Why** A recorded completion corresponds to a defined outcome. Learners can pick an estimate that fits their time.
- **Agent role** The builder chose distinct levels to keep prerequisites and progress clear. The agent authored the electives and added them to the skill graph.
- **Commits** See the `Decision: D16` trailer.
- **Looking back** Lesson estimates are visible on the cards. The tutor can pace its guidance using the time given in chat.

### D17. Offer independent levels across the course
- **Choice** Give each core subject a Basic lesson and two prepared electives with separate checkpoints. For generated electives, the learner chooses the level and the tutor estimates duration from the content.
- **Commits** `712273d`.
### D18. Let each profile choose a learning goal
- **Choice** Resolve fundamentals, CLI, and API paths from separate graph targets. Keep progress on shared lessons when the profile changes goals.
- **Agent role** The builder identified goal selection as part of the rubric. The agent wired the selector to the graph, skill profile, roadmap, and tutor.
- **Commits** See the `Decision: D18` trailer.
### D19. Focus v0 on the TypeScript and Node.js transition
- **Choice** Use TypeScript and Node.js for lesson comparisons and tutor context. Add a starting-stack picker when more stacks have their own carryover rules and examples. See the `Decision: D19` trailer.

### D20. Preserve learner work through failures and retries
- **Choice** Reject oversized forms before writes, retain written answers when the tutor goes offline, anchor follow-ups to the viewed attempt, and make repeated packet saves return the existing lesson.
- **Verification** HTTP regression tests cover a real 503 response from a mock tutor, offline completion, and stale-tab follow-ups. See the `Decision: D20` trailer.

### D21. Act on the built-in Codex review
- **Choice** Keep unfinished transfer gaps visible before completion, resume pending offline checks across days, share goal resolution, and load separate tutor rubrics with either LF or CRLF line endings. See the `Decision: D21` trailer.

### D22. Name the skills learners rate
- **Choice** Rate skills required by the current goal and any skills the learner adds. Refresh the list on a goal change and keep ratings across removals and re-adds. See the `Decision: D22` trailer.

### D23. Make learning actions easier to find
- **Choice** Offer system, light, and dark themes. Use a shared responsive grid and show the current section in the learning navigation. The compact lesson layout places practice, tutor chat, and references directly on the page and supports direct links. See the `Decision: D23` trailer.
