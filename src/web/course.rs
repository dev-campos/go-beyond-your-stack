pub const OWNERSHIP: &str = "ownership";

pub struct Material {
    pub explanation: &'static str,
    pub walkthrough: &'static str,
    pub reading: &'static str,
    pub questions: &'static [Question; 4],
}

pub fn material(slug: &str) -> Option<Material> {
    Some(match slug {
        "setup" => Material {
            explanation: "<p>A Rust program is source code that the Rust compiler turns into an executable. Cargo is the project tool. It reads <code>Cargo.toml</code> for project information and, for a basic executable, builds the code in <code>src/main.rs</code>. <code>cargo run</code> builds the executable and then runs it.</p>
                <pre><code>fn main() {
    println!(&quot;Hello, Rust!&quot;);
}</code></pre>
                <dl><dt><code>fn main()</code></dt><dd><code>fn</code> declares a function, a named block of code. Rust starts this executable by calling the function named <code>main</code>. Empty parentheses mean it takes no arguments.</dd>
                <dt><code>{ … }</code></dt><dd>The braces contain the function body, the instructions that run when the function is called.</dd>
                <dt><code>println!(…);</code></dt><dd>Prints text followed by a newline, much like <code>console.log()</code>. The <code>!</code> tells you this is a macro. For now, you can read the line as ‘print this message.’ The semicolon ends the statement.</dd></dl>
                <p>To try it on your machine, install Rust and Cargo, then run <code>cargo new hello-rust</code>, <code>cd hello-rust</code>, and <code>cargo run</code>. Replace the message in <code>src/main.rs</code> and run it again. You can also answer the questions here from the examples.</p>",
            walkthrough: "Find main first. Read its body from top to bottom. For each println! call, read the text between the quotes. Each call ends its output with a new line.",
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
        _ => return None,
    })
}

pub struct Lesson {
    pub slug: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub outcome: &'static str,
    pub minutes: u8,
    pub prerequisite: Option<&'static str>,
}

pub const LESSONS: [Lesson; 8] = [
    Lesson { slug: "setup", group: "Rust fundamentals", title: "Cargo and your first program", outcome: "Read and make sense of a minimal Rust program.", minutes: 10, prerequisite: None },
    Lesson { slug: "bindings", group: "Rust fundamentals", title: "Bindings, functions, and structs", outcome: "Define a Task and call a function that uses it.", minutes: 15, prerequisite: Some("Cargo and your first program") },
    Lesson { slug: OWNERSHIP, group: "Rust fundamentals", title: "Ownership and moves", outcome: "Predict what happens when you assign or pass a String.", minutes: 15, prerequisite: Some("Bindings, functions, and structs") },
    Lesson { slug: "borrowing", group: "Rust fundamentals", title: "Borrowing and mutation", outcome: "Read or change a task without taking ownership.", minutes: 20, prerequisite: Some("Ownership and moves") },
    Lesson { slug: "errors", group: "Rust fundamentals", title: "Option, Result, and tests", outcome: "Handle missing input and verify a validation rule.", minutes: 20, prerequisite: Some("Bindings, functions, and structs") },
    Lesson { slug: "handler", group: "Build the API", title: "Your first HTTP handler", outcome: "Trace an HTTP request and return an empty JSON list.", minutes: 15, prerequisite: Some("Bindings, functions, and structs · REST API · JSON") },
    Lesson { slug: "create", group: "Build the API", title: "Create a task", outcome: "Validate a title and return a success or client error.", minutes: 20, prerequisite: Some("Your first HTTP handler · Option, Result, and tests") },
    Lesson { slug: "list", group: "Build the API", title: "List stored tasks", outcome: "Connect both handlers to shared in-memory state.", minutes: 20, prerequisite: Some("Create a task · Borrowing and mutation") },
];

pub struct Question {
    pub code: &'static str,
    pub prompt: &'static str,
    pub options: [&'static str; 3],
    pub correct: usize,
    pub explanation: &'static str,
}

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
