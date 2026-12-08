# Rust Roadmap practice project

Install Rust and Cargo with [Rustup](https://rustup.rs/). On Windows, the MSVC toolchain needs Visual Studio Build Tools with the Desktop development with C++ workload.

From this directory, run:

```text
rustc --version
cargo --version
cargo run
```

The starter prints `Hello, Rust!`. Change the text in `src/main.rs` and run it again. You can work through the browser lessons without running the starter.

## Try the command-line tool

```text
cargo run --example task_cli -- "Read a Rust lesson"
cargo run --example task_cli
```

The first command prints the task title. The second prints a usage message to standard error and returns a failure status.

## Build up to the API

1. Define a `Task` struct with a `String` title. Create one in `main` and print its title.
2. Pass a `String` to a function by value and observe what happens when you try to use the original afterward. Change the parameter to a reference and call it with `&title`.
3. Write `validate_title` returning a `Result`, and check a normal title and a whitespace-only title.
4. Use the optional `api` feature for the HTTP example. Start with a GET handler returning an empty JSON array, add a POST handler that validates a title, then connect both routes to one in-memory task list.

The worked capstone in `examples/todo_api.rs` can help when you get stuck. Run it with:

```text
cargo run --example todo_api --features api
```

Open `http://127.0.0.1:3001/tasks` to see the initial empty list. From another PowerShell window:

```powershell
Invoke-RestMethod http://127.0.0.1:3001/tasks -Method Post -ContentType 'application/json' -Body '{"title":"Read a Rust lesson"}'
Invoke-RestMethod http://127.0.0.1:3001/tasks
```

Repeat the POST with a whitespace-only title and look for HTTP 400. The list should still contain one task. Restarting the example clears its in-memory list.
