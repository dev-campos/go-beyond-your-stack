use super::{page, profile, Result};
use tiny_http::ResponseBox;
use url::Url;

const REFERENCES: &[(&str, &str, &str, &str)] = &[
    (
        "setup",
        "Build and run your first program",
        "https://doc.rust-lang.org/book/ch01-02-hello-world.html",
        "How Cargo, the compiler, and main fit together.",
    ),
    (
        "bindings",
        "Functions and return values",
        "https://doc.rust-lang.org/book/ch03-03-how-functions-work.html",
        "Parameters, return types, and the final expression.",
    ),
    (
        "bindings",
        "Define and use a struct",
        "https://doc.rust-lang.org/book/ch05-01-defining-structs.html",
        "Create a Task and access its fields.",
    ),
    (
        "ownership",
        "Understanding ownership",
        "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
        "When values move and what that means for the old binding.",
    ),
    (
        "ownership",
        "E0382 · Use of a moved value",
        "https://doc.rust-lang.org/error_codes/E0382.html",
        "Find where ownership moved, then consider whether you only need a borrow.",
    ),
    (
        "borrowing",
        "References and borrowing",
        "https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html",
        "Read or change a value without taking ownership.",
    ),
    (
        "borrowing",
        "E0502 · Conflicting borrows",
        "https://doc.rust-lang.org/error_codes/E0502.html",
        "Check where the shared borrow is still used before borrowing mutably.",
    ),
    (
        "errors",
        "Recoverable errors with Result",
        "https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html",
        "Decide how to handle failure or return it with ?.",
    ),
    (
        "errors",
        "E0308 · Mismatched types",
        "https://doc.rust-lang.org/error_codes/E0308.html",
        "Compare the types Rust expected and found before changing the expression.",
    ),
    (
        "handler",
        "Axum JSON responses",
        "https://docs.rs/axum/0.8.9/axum/struct.Json.html#response-example",
        "See how a handler returns JSON over HTTP.",
    ),
    (
        "create",
        "Axum JSON request bodies",
        "https://docs.rs/axum/0.8.9/axum/struct.Json.html#extractor-example",
        "Use a typed request body and return JSON after validation.",
    ),
    (
        "list",
        "Axum application state",
        "https://docs.rs/axum/0.8.9/axum/extract/struct.State.html",
        "Share the task list across both handlers.",
    ),
    (
        "iterators",
        "Closures and iterators",
        "https://doc.rust-lang.org/book/ch13-02-iterators.html",
        "Understand lazy transformations and what collect does.",
    ),
    (
        "patterns",
        "Enums and match",
        "https://doc.rust-lang.org/book/ch06-02-match.html",
        "Handle each possible variant of a Rust enum.",
    ),
    (
        "modules",
        "Packages, crates, and modules",
        "https://doc.rust-lang.org/book/ch07-02-defining-modules-to-control-scope-and-privacy.html",
        "Find where mod, pub, and use fit in a small project.",
    ),
    (
        "cargo-targets",
        "The Cargo manifest",
        "https://doc.rust-lang.org/cargo/reference/manifest.html",
        "Look up package settings such as edition, dependencies, and default-run.",
    ),
    (
        "cargo-targets",
        "Cargo package layout",
        "https://doc.rust-lang.org/cargo/guide/project-layout.html",
        "See where Cargo discovers binaries and examples.",
    ),
    (
        "cargo-workspaces",
        "Cargo workspaces",
        "https://doc.rust-lang.org/cargo/reference/workspaces.html",
        "See how member packages share a lockfile and output directory.",
    ),
    (
        "cargo-workspaces",
        "Cargo configuration",
        "https://doc.rust-lang.org/cargo/reference/config.html#buildtarget-dir",
        "Look up how target-dir controls the build output directory.",
    ),
];

const SNIPPETS: &[(&str, &str)] = &[
    ("setup", "fn main() {\n    println!(\"Hello, Rust!\");\n}\n"),
    ("bindings", "fn double(n: i32) -> i32 {\n    n * 2\n}\n\nfn main() {\n    let result = double(3);\n    println!(\"{result}\");\n}\n"),
    ("ownership", "fn main() {\n    let first = String::from(\"ready\");\n    let second = first;\n    println!(\"{first}\");\n    println!(\"{second}\");\n}\n"),
    ("borrowing", "fn finish(done: &mut bool) {\n    *done = true;\n}\n\nfn main() {\n    let mut done = false;\n    finish(&mut done);\n    println!(\"{done}\");\n}\n"),
    ("errors", "fn main() {\n    match \"three\".parse::<u32>() {\n        Ok(value) => println!(\"Parsed {value}\"),\n        Err(error) => println!(\"Could not parse: {error}\"),\n    }\n}\n"),
];

fn list(slug: Option<&str>) -> String {
    let mut entries = String::new();
    for (key, title, url, summary) in REFERENCES {
        if slug.is_none_or(|slug| slug == *key) {
            entries.push_str(&format!("<li><a href='{url}' target='_blank' rel='noopener noreferrer'>{title}</a><p>{summary}</p></li>"));
        }
    }
    if entries.is_empty() {
        entries
    } else {
        format!("<ul class='reference-list'>{entries}</ul>")
    }
}

pub fn playground(slug: &str) -> Option<String> {
    let (_, code) = SNIPPETS.iter().find(|(key, _)| *key == slug)?;
    let mut url = Url::parse("https://play.rust-lang.org/").expect("static Playground URL");
    url.query_pairs_mut()
        .append_pair("version", "stable")
        .append_pair("mode", "debug")
        .append_pair("edition", "2021")
        .append_pair("code", code);
    Some(url.into())
}

pub fn panel(id: i64, slug: &str, reading: &str) -> String {
    let references = list(Some(slug));
    let references = if references.is_empty() {
        format!("<p><a href='{}' target='_blank' rel='noopener noreferrer'>Open the lesson reference</a></p>", super::escape(reading))
    } else {
        references
    };
    format!("<section class='panel narrow anchor-panel' id='lesson-reference'><h2>Read more</h2>{references}<a href='/profiles/{id}/reference'>Browse the Rust reference</a></section>")
}

pub fn index(id: i64) -> Result<ResponseBox> {
    Ok(page(200, "Rust reference", format!("{}<section class='intro narrow'><h1>Rust reference</h1>
        <p>Find the Rust Book chapters, compiler errors, and API docs used in the course.</p></section>
        <section class='panel narrow'>{}</section>", profile::Nav::Reference.render(id), list(None))))
}
