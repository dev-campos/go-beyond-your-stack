use super::{Lesson, Level, Material, Question};

pub fn prepared(slug: &str) -> Option<(Lesson<'static>, Material<'static>)> {
    Some(match slug {
        "cargo-targets" => (
            Lesson {
                slug: "cargo-targets",
                group: "Optional practice",
                title: "Advanced Cargo: manifests and targets",
                outcome: "Read a Cargo package and select which target to run.",
                level: Level::Advanced,                minutes: 30,
            },
            Material {
                explanation: r#"<p><code>Cargo.toml</code> is the package manifest. Its <code>[package]</code> section names the package and sets its version and Rust edition. <code>[dependencies]</code> declares the libraries the package needs. Cargo uses <code>Cargo.lock</code> to record the versions it resolved.</p>
<p>A target is something Cargo can build. For a package named <code>task-demo</code>, Cargo discovers the main binary in <code>src/main.rs</code>, another binary named <code>inspect</code> in <code>src/bin/inspect.rs</code>, and an example named <code>tour</code> in <code>examples/tour.rs</code>.</p>
<pre><code>task-demo/
  Cargo.toml
  src/main.rs
  src/bin/inspect.rs
  examples/tour.rs</code></pre>
<p>Try it in a fresh folder. Run <code>cargo new task-demo</code> and enter <code>task-demo</code>. Copy <code>src/main.rs</code> into the two new paths above and change the printed text in each copy. Run <code>cargo run --bin task-demo</code>, <code>cargo run --bin inspect</code>, and <code>cargo run --example tour</code>. Before each command, predict which file's message will appear.</p>
<p>With both binaries present, plain <code>cargo run</code> needs a default. Add <code>default-run = "task-demo"</code> under <code>[package]</code> and try it again. You can also do this activity by tracing the files and commands on paper.</p>"#,
                walkthrough: "Find the package name, then find where Cargo discovers each target. Match the target type and name to the command.",
                reading: "https://doc.rust-lang.org/cargo/reference/manifest.html",
                questions: &[
                    Question {
                        code: "task-demo/\n  src/main.rs\n  src/bin/inspect.rs\n  examples/tour.rs",
                        prompt: "Which command runs src/bin/inspect.rs?",
                        options: ["cargo run --bin inspect","cargo run --example inspect","cargo run --bin tour"],
                        correct: 0,
                        explanation: "Cargo discovers a binary named inspect under src/bin. Use --bin to select it.",
                    },
                    Question {
                        code: "src/main.rs\nexamples/walkthrough.rs",
                        prompt: "Which command launches the example?",
                        options: ["cargo run --bin walkthrough","cargo run --example walkthrough","cargo run src/main.rs"],
                        correct: 1,
                        explanation: "Cargo discovers walkthrough as an example target under examples/.",
                    },
                    Question {
                        code: "[package]\nname = \"task-demo\"\ndefault-run = \"inspect\"\n\nsrc/main.rs\nsrc/bin/inspect.rs",
                        prompt: "Which binary does plain cargo run select?",
                        options: ["task-demo","Both binaries","inspect"],
                        correct: 2,
                        explanation: "The default-run setting names the binary Cargo uses when the command does not specify one.",
                    },
                    Question {
                        code: "Cargo.toml\nCargo.lock",
                        prompt: "Which file declares a new dependency and its version requirement?",
                        options: ["Cargo.toml","Cargo.lock","src/main.rs"],
                        correct: 0,
                        explanation: "Dependency requirements go in the manifest. Cargo records the resolved versions in Cargo.lock.",
                    },
                ],
            },
        ),
        "cargo-workspaces" => (
            Lesson {
                slug: "cargo-workspaces",
                group: "Optional practice",
                title: "Expert Cargo: workspaces and configuration",
                outcome: "Run a selected package in a workspace and predict where Cargo writes its build output.",
                level: Level::Expert,                minutes: 60,
            },
            Material {
                explanation: r#"<p>A workspace groups packages under one root. Each member keeps its own <code>Cargo.toml</code>. The root manifest's <code>members</code> list declares which packages belong. They share a <code>Cargo.lock</code> and a build output directory.</p>
<p>Create a fresh folder named <code>cargo-study</code>. From that folder, run <code>cargo new task-cli</code> and <code>cargo new task-lab</code>. Use different printed messages in the two generated programs, then add this root <code>Cargo.toml</code>.</p>
<pre><code>[workspace]
members = ["task-cli", "task-lab"]
resolver = "3"</code></pre>
<p>From the root, run <code>cargo check --workspace</code> to check all members. Then use <code>cargo run -p task-cli</code> and <code>cargo run -p task-lab</code>. Predict which member starts for each command. The <code>-p</code> flag chooses a package by its manifest name. Once inside a package, <code>--bin</code> can choose a binary target.</p>
<p>Create <code>.cargo/config.toml</code> at the workspace root with the settings below. Run <code>cargo build -p task-cli</code> again, then look for the new executable in <code>build-output/debug</code>. Run <code>cargo build --release -p task-cli</code> and predict which directory gets the optimized build. Cargo leaves any previous build output where it was.</p>
<pre><code>[build]
target-dir = "build-output"</code></pre>
<p>If you are reading without a terminal, draw the workspace and predict which package each command selects, where the shared lockfile lives, and how the configuration changes the output path.</p>"#,
                walkthrough: "Start at the workspace root. Find the member named by -p, then find its build target. Read .cargo/config.toml for the output location.",
                reading: "https://doc.rust-lang.org/cargo/reference/workspaces.html",
                questions: &[
                    Question {
                        code: "[workspace]\nmembers = [\"task-cli\", \"task-lab\"]\n\ncargo run -p task-lab",
                        prompt: "Which package does Cargo run?",
                        options: ["task-lab","task-cli","Both packages"],
                        correct: 0,
                        explanation: "The -p selector matches the package name task-lab in the workspace.",
                    },
                    Question {
                        code: "cargo-study/\n  Cargo.toml\n  task-cli/Cargo.toml\n  task-lab/Cargo.toml",
                        prompt: "Where is the shared Cargo.lock after a workspace build?",
                        options: ["One copy per member","At the workspace root","In .cargo/config.toml"],
                        correct: 1,
                        explanation: "Cargo uses a shared lockfile at the workspace root for its members.",
                    },
                    Question {
                        code: "# .cargo/config.toml\n[build]\ntarget-dir = \"build-output\"\n\ncargo build --release -p task-cli",
                        prompt: "Where should you look for the optimized executable?",
                        options: ["target/debug","build-output/debug","build-output/release"],
                        correct: 2,
                        explanation: "The configuration changes the output directory. The release profile selects its release subdirectory.",
                    },
                    Question {
                        code: "cargo check --workspace",
                        prompt: "What does this command do from the workspace root?",
                        options: ["Checks the workspace packages.","Runs every binary target.","Checks only the first member."],
                        correct: 0,
                        explanation: "The workspace flag selects all workspace members for checking. Cargo check checks code without launching its binaries.",
                    },
                ],
            },
        ),
        _ => return None,
    })
}
