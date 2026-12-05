use super::{Lesson, Level, Material, Question};

pub fn prepared(slug: &str) -> Option<(Lesson<'static>, Material<'static>)> {
    Some(match slug {
        "iterators" => (
            Lesson {
                slug: "iterators",
                group: "Optional practice",
                title: "Iterators and closures",
                outcome: "Transform task data with map, filter, and collect.",
                level: Level::Basic,                minutes: 15,
            },
            Material {
                explanation: "<p>An iterator visits items one at a time. A closure like <code>|n| n * 2</code> takes an argument between pipes and returns the expression after them. You can pass closures to methods like <code>map</code> to transform each item or <code>filter</code> to keep matching items.</p><p>Unlike JavaScript array methods, these Rust iterator adapters are lazy. <code>collect</code> drives the iterator and gathers its output. <code>into_iter</code> yields owned items. Use <code>iter</code> to borrow items from the original collection.</p>",
                walkthrough: "Follow one input at a time. Check whether it passes the filter, then run the map expression on items that remain.",
                reading: "https://doc.rust-lang.org/book/ch13-02-iterators.html",
                questions: &[
                    Question {
                        code: "let values: Vec<_> = vec![2, 4].into_iter().map(|n| n * 3).collect();",
                        prompt: "What does values contain?",
                        options: ["[6, 12]", "[2, 4]", "[3, 3]"],
                        correct: 0,
                        explanation: "Map applies the closure to every input, and collect gathers both results.",
                    },
                    Question {
                        code: "let values: Vec<_> = vec![1, 2, 3].into_iter().filter(|n| *n > 1).collect();",
                        prompt: "What does values contain?",
                        options: ["[1]", "[2, 3]", "[true, true]"],
                        correct: 1,
                        explanation: "Filter borrows each item for the predicate. Values greater than one are kept unchanged.",
                    },
                    Question {
                        code: "let steps = vec![1, 2].into_iter().map(|n| { println!(\"{n}\"); n + 1 });",
                        prompt: "What is printed as this binding is created?",
                        options: ["1 then 2", "2 then 3", "Nothing"],
                        correct: 2,
                        explanation: "Map returns a lazy iterator. The closure runs when something consumes its items.",
                    },
                    Question {
                        code: "let values: Vec<_> = vec![1, 2, 3].into_iter()\n    .filter(|n| *n % 2 == 1).map(|n| n + 10).collect();",
                        prompt: "What does values contain?",
                        options: ["[11, 13]", "[11, 12, 13]", "[12]"],
                        correct: 0,
                        explanation: "The filter keeps 1 and 3. The map adds ten to each of those values.",
                    },
                ],
            },
        ),
        "patterns" => (
            Lesson {
                slug: "patterns",
                group: "Optional practice",
                title: "Enums and pattern matching",
                outcome: "Represent task states and handle their data with match.",
                level: Level::Basic,                minutes: 15,
            },
            Material {
                explanation: "<p>An enum defines the alternatives a value can be. For example, <code>enum Status { Pending, Done(u32) }</code> has a <code>Pending</code> variant and a <code>Done</code> variant carrying a number. Think of a TypeScript discriminated union. Rust stores and identifies the variant for you.</p><p>Each <code>match</code> arm handles a pattern and can bind the data inside a variant. Rust checks that matches account for all possible values. Use <code>_</code> to catch remaining cases when they share the same outcome.</p>",
                walkthrough: "Identify the variant being matched, bind any data in its pattern, and evaluate the matching arm.",
                reading: "https://doc.rust-lang.org/book/ch06-02-match.html",
                questions: &[
                    Question {
                        code: "enum Status { Pending, Done(u32) }\nlet count = match Status::Done(3) {\n    Status::Pending => 0,\n    Status::Done(n) => n,\n};",
                        prompt: "What is count?",
                        options: ["3", "0", "A Status value"],
                        correct: 0,
                        explanation: "The Done arm binds the number stored in the variant to n and returns it.",
                    },
                    Question {
                        code: "enum Status { Pending, Done }\nlet label = match Status::Pending {\n    Status::Done => \"done\",\n};",
                        prompt: "What happens at compile time?",
                        options: ["Rust picks the first arm.", "Rust reports a missing case.", "Rust inserts an empty string."],
                        correct: 1,
                        explanation: "The match must handle Pending even when this expression creates a known variant.",
                    },
                    Question {
                        code: "let points = match Some(4) {\n    Some(n) => n + 1,\n    None => 0,\n};",
                        prompt: "What is points?",
                        options: ["0", "4", "5"],
                        correct: 2,
                        explanation: "Some(n) binds 4. The selected expression then adds one.",
                    },
                    Question {
                        code: "let label = match 3 {\n    1 => \"first\",\n    _ => \"other\",\n};",
                        prompt: "What is label?",
                        options: ["other", "first", "The match cannot compile."],
                        correct: 0,
                        explanation: "The first pattern only matches 1. The wildcard covers every remaining integer.",
                    },
                ],
            },
        ),
        "modules" => (
            Lesson {
                slug: "modules",
                group: "Optional practice",
                title: "Modules and crates",
                outcome: "Organize a small Rust crate and use public items across modules.",
                level: Level::Basic,                minutes: 15,
            },
            Material {
                explanation: "<p>A crate is a compilation unit. A Cargo package can contain crate roots such as <code>src/main.rs</code> for a binary and <code>src/lib.rs</code> for a library. Inside a crate, <code>mod</code> declares a module and <code>pub</code> lets callers outside the module access an item.</p><p>In a crate root, <code>mod tasks;</code> declares a module whose contents can live in <code>src/tasks.rs</code>. A path like <code>tasks::count()</code> calls a public function in that module, or <code>use crate::tasks::count;</code> brings the name into the current scope.</p>",
                walkthrough: "Find the crate root and module declaration. Then check visibility and trace the path to the item.",
                reading: "https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html",
                questions: &[
                    Question {
                        code: "mod tasks {\n    pub fn count() -> u32 { 2 }\n}\nfn main() { println!(\"{}\", tasks::count()); }",
                        prompt: "What is printed?",
                        options: ["2", "tasks::count", "Nothing because count is private."],
                        correct: 0,
                        explanation: "The function is public within its containing module path, so main can call it.",
                    },
                    Question {
                        code: "// src/main.rs\nmod tasks;\nfn main() {}",
                        prompt: "Where can the declared module's source go?",
                        options: ["Cargo.toml", "src/tasks.rs", "src/main/tasks.txt"],
                        correct: 1,
                        explanation: "A module declared at the crate root can use a same-named .rs file under src.",
                    },
                    Question {
                        code: "mod tasks {\n    fn count() -> u32 { 2 }\n}\nfn main() { tasks::count(); }",
                        prompt: "What prevents main from calling count?",
                        options: ["The module has no struct.", "The return type is u32.", "The function is private to its module."],
                        correct: 2,
                        explanation: "Items are private by default. Declaring the function pub allows access here.",
                    },
                    Question {
                        code: "mod tasks {\n    pub fn count() -> u32 { 4 }\n}\nuse crate::tasks::count;\nfn main() { println!(\"{}\", count()); }",
                        prompt: "What is printed?",
                        options: ["4", "count", "Nothing because use runs at runtime."],
                        correct: 0,
                        explanation: "Use brings the function name into scope, so main can call count directly.",
                    },
                ],
            },
        ),
        _ => return None,
    })
}
