#[path = "advanced.rs"]
mod advanced;
#[path = "cargo_lessons.rs"]
mod cargo_lessons;
#[path = "depth.rs"]
pub mod depth;

#[cfg(test)]
mod tests {
    use rust_roadmap::graph::*;

    #[test]
    fn catalog_tracks_use_distinct_graph_skills_and_advisory_prerequisites() {
        let graph = Graph::load().unwrap();
        for (_, lessons) in super::depth::TRACKS.iter().take(8) {
            let [basic, advanced, expert] = lessons else {
                panic!("a core subject requires three lessons");
            };
            let basic_id = lesson_skill(basic).unwrap();
            let advanced_id = lesson_skill(advanced).unwrap();
            let expert_id = lesson_skill(expert).unwrap();
            assert_eq!(graph.prerequisites(advanced_id), [basic_id]);
            assert_eq!(graph.prerequisites(expert_id), [advanced_id]);
            assert!(Goal::ALL
                .into_iter()
                .all(|goal| !graph.required(goal).contains(&expert_id)));
            assert_eq!(optional_slug(advanced_id), Some(*advanced));
            assert_eq!(optional_slug(expert_id), Some(*expert));
        }
    }
}
#[path = "electives.rs"]
mod electives;

pub const OWNERSHIP: &str = "ownership";

pub fn prepared(slug: &str) -> Option<(Lesson<'static>, Material<'static>)> {
    Some(match slug {
        "git" => (
            Lesson { slug: "git", group: "Optional practice", title: "Git checkpoints", outcome: "Use Git to save small milestones during your Rust project.", level: Level::Basic, minutes: 10 },
            Material { explanation: "<p>Use <code>git status</code> to see what changed. <code>git add</code> selects the files for the next snapshot. <code>git commit</code> records those staged changes in history.</p>", walkthrough: "Read the command or request, then identify the result it produces.", reading: "https://git-scm.com/book/en/v2/Git-Basics-Recording-Changes-to-the-Repository", questions: &[
                Question { code: "git status", prompt: "What does this command show?", options: ["Which files changed and what is staged.", "Only published branches.", "The source of your program."], correct: 0, explanation: "Status reports the working tree and staging area." },
                Question { code: "git add src/main.rs", prompt: "What happens to this file?", options: ["It is uploaded to GitHub.", "Its current changes are staged.", "The file is deleted."], correct: 1, explanation: "Adding prepares changes for the next commit." },
                Question { code: "git commit -m \"Add validation\"", prompt: "What is created?", options: ["A branch on GitHub.", "A Rust executable.", "A commit containing staged changes."], correct: 2, explanation: "Commit records staged content in local history." },
                Question { code: "git log --oneline", prompt: "What does this command show?", options: ["A short view of commit history.", "The running Rust processes.", "Only staged lines."], correct: 0, explanation: "The command lists commits and short messages." },
            ] },
        ),
        "postman" => (
            Lesson { slug: "postman", group: "Optional practice", title: "Test an API with Postman", outcome: "Send requests and check HTTP responses.", level: Level::Basic, minutes: 10 },
            Material { explanation: "<p>Create a request with a method and URL. For a JSON POST, choose a JSON body and send a title. Check the status first, then the response body. Test an invalid request as well as a successful one.</p>", walkthrough: "Read the command or request, then identify the result it produces.", reading: "https://learning.postman.com/docs/sending-requests/requests/", questions: &[
                Question { code: "GET http://127.0.0.1:3001/tasks", prompt: "What should you inspect after sending the request?", options: ["The status and JSON task list.", "The server's source files.", "The operating system log only."], correct: 0, explanation: "The response status and body show whether the request succeeded and what it returned." },
                Question { code: "POST /tasks\nContent-Type: application/json", prompt: "What body can create a task?", options: ["No body.", "A JSON object with a title string.", "A raw Boolean."], correct: 1, explanation: "The API expects a JSON object with the title field." },
                Question { code: "POST /tasks\n{\"title\":\" \"}", prompt: "What status should the validation test expect?", options: ["201 Created.", "301 Moved Permanently.", "400 Bad Request."], correct: 2, explanation: "A blank title is a client input error." },
                Question { code: "POST valid task → 201\nGET /tasks → ?", prompt: "What confirms the feature works across both requests?", options: ["The GET body contains the task created by POST.", "The GET returns no JSON.", "The two requests use identical HTTP methods."], correct: 0, explanation: "Reading the created task verifies the shared state and both handlers." },
            ] },
        ),
        _ => return cargo_lessons::prepared(slug).or_else(|| electives::prepared(slug)).or_else(|| depth::prepared(slug)),
    })
}

pub struct Material<'a> {
    pub explanation: &'a str,
    pub walkthrough: &'a str,
    pub reading: &'a str,
    pub questions: &'a [Question<'a>; 4],
}

pub fn material(slug: &str) -> Option<Material<'static>> {
    Some(match slug {
        "setup" => Material {
            explanation: "<p>A Rust program is source code that the Rust compiler turns into an executable. Cargo is the project tool. It reads <code>Cargo.toml</code> for project information and, for a basic executable, builds the code in <code>src/main.rs</code>. <code>cargo run</code> builds the executable and then runs it.</p>
                <pre><code>fn main() {
    println!(&quot;Hello, Rust!&quot;);
}</code></pre>
                <dl><dt><code>fn main()</code></dt><dd><code>fn</code> declares a function, a named block of code. Rust starts this executable by calling the function named <code>main</code>. Empty parentheses mean it takes no arguments.</dd>
                <dt><code>{ … }</code></dt><dd>The braces contain the function body, the instructions that run when the function is called.</dd>
                <dt><code>println!(…);</code></dt><dd>Prints text followed by a newline, much like <code>console.log()</code>. The <code>!</code> tells you this is a macro. For now, you can read the line as ‘print this message.’ The semicolon ends the statement.</dd></dl>
                <p>To try it on your machine, <a href='https://rustup.rs/'>install Rust and Cargo</a>, open the repository's <code>learner</code> directory, and run <code>cargo run</code>. Replace the message in <code>src/main.rs</code> and run it again. You can also answer the questions here from the examples.</p>",
            walkthrough: "Start in the folder containing Cargo.toml. Cargo builds the package and, with cargo run, launches the executable. Read the lines in main to predict what the program prints.",
            reading: "https://doc.rust-lang.org/book/ch01-02-hello-world.html",
            questions: &SETUP_QUESTIONS,
        },
        "bindings" => Material {
            explanation: "<p><code>let</code> binds a name to a value. A binding is immutable by default, like a TypeScript <code>const</code> for a number. Write <code>let mut</code> when you need to assign a new value. Rust often infers the type from the value.</p>
                <pre><code>fn next(count: i32) -> i32 {
    count + 1
}

fn main() {
    let total = next(2);
    println!(&quot;{total}&quot;);
}</code></pre>
                <p><code>count: i32</code> names a parameter and says that it takes a 32-bit signed integer. <code>-&gt; i32</code> declares the return type. The last expression, <code>count + 1</code>, returns its value because it has no trailing semicolon. <code>next(2)</code> calls the function and binds the returned value to <code>total</code>.</p>
                <p>A struct groups related fields into a named type, like a TypeScript object type with a concrete Rust definition. For example, <code>struct Task { done: bool }</code> defines a type with one field. <code>Task { done: false }</code> creates a value and <code>task.done</code> reads its field.</p>",
            walkthrough: "Start at main, find the function call, substitute the argument for the parameter, and evaluate the final expression. Then follow the returned value back to the binding in main.",
            reading: "https://doc.rust-lang.org/book/ch03-03-how-functions-work.html",
            questions: &BINDINGS_QUESTIONS,
        },
        OWNERSHIP => Material {
            explanation: "<p>In JavaScript, two variables can refer to the same object. In Rust, assigning an owned <code>String</code> to another binding transfers ownership. The new binding is responsible for the string, and Rust releases it when that owner goes out of scope.</p>
                <p><code>String::from</code> creates an owned string. Passing it to a function that takes a <code>String</code> by value can also move it. A reference written with <code>&amp;</code> borrows the string, which lets another part of the program read it while the original binding retains ownership.</p>
                <p>Read each example one line at a time. Write down which name owns the string after each line, then check whether the final line uses an owner, a reference, or a name whose value has moved.</p>",
            walkthrough: "First find the binding that owns the string. Then find each line that transfers ownership. Finally, check whether any later line uses a binding whose value has moved.",
            reading: "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
            questions: &QUESTIONS,
        },
        "cli" => Material {
            explanation: r#"<p>A command-line tool receives values as arguments after its name. With Cargo, the first <code>--</code> separates Cargo's options from values passed to the program. Quotes keep a title with spaces together as one argument.</p>
                <pre><code>cargo run --example task_cli -- "Read chapter one"</code></pre>
                <p><code>std::env::args().nth(1)</code> reads the first user argument. Index zero is typically the program name. Rust returns <code>Some(title)</code> if a title was passed and <code>None</code> otherwise. Use <code>println!</code> for normal output and <code>eprintln!</code> for a usage error. An unsuccessful exit code tells other programs that the invocation failed.</p>
                <p>Try the command in the <code>learner</code> directory, then try it without a title. Predict which stream receives a message and whether the command succeeds. You can also reason through the example without running it.</p>"#,
            walkthrough: "Separate Cargo's options from arguments after --. Check how many user arguments are present, then follow the matching output and exit status.",
            reading: "https://doc.rust-lang.org/std/env/fn.args.html",
            questions: &CLI_QUESTIONS,
        },
        _ => return advanced::material(slug),
    })
}

#[derive(Clone, Copy, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    #[default]
    Basic,
    Advanced,
    Expert,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Basic, Self::Advanced, Self::Expert];

    pub fn value(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Advanced => "advanced",
            Self::Expert => "expert",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::Advanced => "Advanced",
            Self::Expert => "Expert",
        }
    }
}

pub struct Lesson<'a> {
    pub slug: &'a str,
    pub group: &'static str,
    pub title: &'a str,
    pub outcome: &'a str,
    pub level: Level,
    pub minutes: u16,
}

pub const LESSONS: [Lesson; 9] = [
    Lesson {
        slug: "setup",
        group: "Rust fundamentals",
        title: "Cargo and your first program",
        outcome: "Read and make sense of a minimal Rust program.",
        level: Level::Basic,
        minutes: 15,
    },
    Lesson {
        slug: "bindings",
        group: "Rust fundamentals",
        title: "Bindings, functions, and structs",
        outcome: "Define a Task and call a function that uses it.",
        level: Level::Basic,
        minutes: 15,
    },
    Lesson {
        slug: OWNERSHIP,
        group: "Rust fundamentals",
        title: "Ownership and moves",
        outcome: "Predict what happens when you assign or pass a String.",
        level: Level::Basic,
        minutes: 15,
    },
    Lesson {
        slug: "borrowing",
        group: "Rust fundamentals",
        title: "Borrowing and mutation",
        outcome: "Read or change a task without taking ownership.",
        level: Level::Basic,
        minutes: 20,
    },
    Lesson {
        slug: "errors",
        group: "Rust fundamentals",
        title: "Option, Result, and tests",
        outcome: "Handle missing input and verify a validation rule.",
        level: Level::Basic,
        minutes: 20,
    },
    Lesson {
        slug: "handler",
        group: "Build the API",
        title: "Your first HTTP handler",
        outcome: "Trace an HTTP request and return an empty JSON list.",
        level: Level::Basic,
        minutes: 15,
    },
    Lesson {
        slug: "cli",
        group: "Build the CLI",
        title: "Read command-line arguments",
        outcome: "Accept a task title and report missing input with a usage message.",
        level: Level::Basic,
        minutes: 20,
    },
    Lesson {
        slug: "create",
        group: "Build the API",
        title: "Create a task",
        outcome: "Validate a title and return a success or client error.",
        level: Level::Basic,
        minutes: 20,
    },
    Lesson {
        slug: "list",
        group: "Build the API",
        title: "List stored tasks",
        outcome: "Connect both handlers to shared in-memory state.",
        level: Level::Basic,
        minutes: 20,
    },
];

pub struct Question<'a> {
    pub code: &'a str,
    pub prompt: &'a str,
    pub options: [&'a str; 3],
    pub correct: usize,
    pub explanation: &'a str,
}

const CLI_QUESTIONS: [Question; 4] = [
    Question {
        code: "cargo run --example task_cli -- \"Read chapter one\"",
        prompt: "What does the program receive as its first user argument?",
        options: ["Read chapter one as one argument.", "task_cli as the title.", "Read, chapter, and one as three arguments."],
        correct: 0,
        explanation: "The separator passes everything after it to the program. The quotes group the title into one shell argument.",
    },
    Question {
        code: "cargo run --example task_cli\n\nlet title = std::env::args().nth(1);",
        prompt: "What is title if the command has no user arguments?",
        options: ["Some(\"task_cli\").", "None.", "Some of an empty string."],
        correct: 1,
        explanation: "Index zero represents the program invocation. There is no argument at index one, so nth returns None.",
    },
    Question {
        code: "eprintln!(\"Usage: task_cli <title>\");\nreturn std::process::ExitCode::FAILURE;",
        prompt: "What does this branch tell a user or script?",
        options: ["It prints an ordinary result to stdout and succeeds.", "It runs silently and succeeds.", "It writes usage to stderr and reports failure."],
        correct: 2,
        explanation: "The usage message goes to stderr. The failure exit code lets the caller detect an unsuccessful invocation.",
    },
    Question {
        code: "cargo run --example task_cli -- \"Buy milk\"\n\nprintln!(\"Task: {title}\");",
        prompt: "Assuming the title passes validation, what does the program print?",
        options: ["Task: Buy milk", "Usage: task_cli <title>", "Task: Buy"],
        correct: 0,
        explanation: "The shell passes the quoted title as one argument. The program formats the full value into the normal output.",
    },
];

const SETUP_QUESTIONS: [Question; 4] = [
    Question {
        code: "fn main() {\n    println!(\"Ready\");\n}",
        prompt: "What will you see when you run this program, and which line produces it?",
        options: ["The terminal prints Ready from println!.", "The terminal prints main from the function name.", "The terminal prints nothing."],
        correct: 0,
        explanation: "Rust begins by calling main, then executes the println! statement in its body. The statement prints Ready followed by a newline.",
    },
    Question {
        code: "fn main() {\n    println!(\"First\");\n    println!(\"Second\");\n}",
        prompt: "What is the order of the two output lines?",
        options: ["Second, then First.", "First, then Second.", "Both messages appear on the same line."],
        correct: 1,
        explanation: "The two statements run in source order. Each println! adds its own newline.",
    },
    Question {
        code: "fn main() {\n    println!(\"Learning Rust\");\n}",
        prompt: "Which part would you change to print Hello instead?",
        options: ["The name main.", "The exclamation mark.", "The quoted text Learning Rust."],
        correct: 2,
        explanation: "The text in quotes is the data passed to println!. Changing just that text changes the printed message.",
    },
    Question {
        code: "fn main() {}",
        prompt: "What does this program print when it runs?",
        options: ["Nothing, because the function body is empty.", "main, because that is the function name.", "An empty line, because all functions print something."],
        correct: 0,
        explanation: "Rust calls main, whose empty body performs no work. Printing requires a statement such as println!.",
    },
];

const BINDINGS_QUESTIONS: [Question; 4] = [
    Question {
        code: "fn double(n: i32) -> i32 { n * 2 }\nfn main() {\n    let result = double(3);\n    println!(\"{result}\");\n}",
        prompt: "What does this print, and how does the value get into result?",
        options: ["3, because result is the original argument.", "6, because double returns 3 * 2.", "Nothing, because double has no print statement."],
        correct: 1,
        explanation: "The call gives double the argument 3. Its final expression returns 6; main stores that as result and prints it.",
    },
    Question {
        code: "fn main() {\n    let mut count = 1;\n    count = 4;\n    println!(\"{count}\");\n}",
        prompt: "What is printed, and why is the reassignment allowed?",
        options: ["4, because mut makes the binding mutable.", "1, because let bindings always keep their first value.", "The code fails, because assignment requires a function."],
        correct: 0,
        explanation: "The mut keyword allows reassignment. The print statement reads count after the value changes to 4.",
    },
    Question {
        code: "struct Task { done: bool }\nfn main() {\n    let task = Task { done: false };\n    println!(\"{}\", task.done);\n}",
        prompt: "What value does task.done read?",
        options: ["The name of the type, Task.", "The name of the field, done.", "The boolean false."],
        correct: 2,
        explanation: "The struct value stores false in its done field. Dot syntax reads that field.",
    },
    Question {
        code: "fn plus_one(n: i32) -> i32 { n + 1 }\nfn main() {\n    let count = plus_one(8);\n    println!(\"{count}\");\n}",
        prompt: "What value reaches println!?",
        options: ["9", "8", "No value"],
        correct: 0,
        explanation: "The final expression n + 1 returns 9. The call binds that value to count.",
    },
];

pub const QUESTIONS: [Question; 4] = [
    Question {
        code: "let first = String::from(\"ready\");\nlet second = first;\nprintln!(\"{first}\");",
        prompt: "What happens when this code is compiled?",
        options: ["It prints ready.", "The compiler rejects the use of first after the move.", "The move happens only when second is read."],
        correct: 1,
        explanation: "The assignment moves the String into second. Printing first afterward uses a binding whose value has moved.",
    },
    Question {
        code: "fn take(text: String) { println!(\"{text}\"); }\nlet title = String::from(\"learn\");\ntake(title);\nprintln!(\"{title}\");",
        prompt: "Which operation moves the String?",
        options: ["Passing title to take.", "The first println! inside take.", "Neither. Function parameters borrow automatically."],
        correct: 0,
        explanation: "The parameter takes a String by value. Passing title moves it into the function, so the final print cannot use title.",
    },
    Question {
        code: "let title = String::from(\"learn\");\nlet view = &title;\nprintln!(\"{title}: {view}\");",
        prompt: "Why can the final line use both bindings?",
        options: ["The String was cloned.", "The names point to independent owned Strings.", "view borrows the String while title owns it."],
        correct: 2,
        explanation: "The ampersand creates a reference. Ownership stays with title, and both bindings can be read.",
    },
    Question {
        code: "let task = String::from(\"read\");\nlet next = task;\nlet last = next;",
        prompt: "Which binding can you use to print the String now?",
        options: ["task", "last", "next"],
        correct: 1,
        explanation: "Ownership moves from task to next, then from next to last. Only last can still be used to print the String.",
    },
];
