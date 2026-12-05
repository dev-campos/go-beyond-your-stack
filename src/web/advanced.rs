use super::{Material, Question};

pub fn material(slug: &str) -> Option<Material<'static>> {
    Some(match slug {
        "borrowing" => Material {
            explanation: "<p>A shared reference <code>&amp;task</code> lets a function read a task while the original function keeps ownership. A mutable reference <code>&amp;mut task</code> lets it change the value in place. Declare the owner with <code>let mut</code> before borrowing it mutably.</p><p>While a mutable borrow is active, it has exclusive access. A shared borrow can coexist with other readers. A borrow can end after its last use, before the variable leaves scope.</p>",
            walkthrough: "Read the example line by line. Follow the input, identify the rule being tested, then predict the result.",
            reading: "https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html",
            questions: &[
                Question {
                    code: "fn size(text: &String) -> usize { text.len() }\nlet title = String::from(\"read\");\nsize(&title);\nprintln!(\"{title}\");",
                    prompt: "Can the last line still use title? Explain.",
                    options: ["Yes. size borrowed the String.", "No. size took ownership.", "No. len consumes its String."],
                    correct: 0,
                    explanation: "Passing &title borrows the value. The owner retains it after size returns.",
                },
                Question {
                    code: "fn finish(done: &mut bool) { *done = true; }\nlet mut done = false;\nfinish(&mut done);",
                    prompt: "What value does done hold afterward?",
                    options: ["false, because a new Boolean was created.", "true, because finish updates the borrowed value.", "No value, because done moved."],
                    correct: 1,
                    explanation: "The dereference *done updates the value behind the mutable reference.",
                },
                Question {
                    code: "let note = String::from(\"hi\");\nlet first = &note;\nlet second = &note;",
                    prompt: "What do first and second do?",
                    options: ["They each own a copy.", "The second takes ownership away from note.", "They both borrow note for reading."],
                    correct: 2,
                    explanation: "Multiple shared references can read the same value.",
                },
                Question {
                    code: "let mut title = String::from(\"read\");\nlet view = &title;\nprintln!(\"{view}\");\ntitle.push('!');",
                    prompt: "Why can title be changed at the end?",
                    options: ["The last use of view happens before the change.", "push clones title first.", "view moves title back."],
                    correct: 0,
                    explanation: "The shared borrow is no longer used when push mutably borrows title.",
                },
            ],
        },
        "errors" => Material {
            explanation: "<p><code>Option&lt;T&gt;</code> represents a value that may be absent. Its cases are <code>Some(value)</code> and <code>None</code>. <code>Result&lt;T, E&gt;</code> represents success or failure with <code>Ok(value)</code> and <code>Err(error)</code>. Unlike a thrown error in JavaScript, the possibility of failure is visible in the return type.</p><p>Use <code>match</code> to handle either outcome. In a function that returns a compatible <code>Result</code>, <code>?</code> returns early on an error. A unit test can check both valid input and the failure you expect from blank input.</p>",
            walkthrough: "Read the example line by line. Follow the input, identify the rule being tested, then predict the result.",
            reading: "https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html",
            questions: &[
                Question {
                    code: "let amount = \"three\".parse::<u32>();",
                    prompt: "Does this expression return Ok or Err? Why?",
                    options: ["Err, because three cannot be parsed as u32.", "Ok with 3.", "None, because the value is missing."],
                    correct: 0,
                    explanation: "Parsing returns a Result. Invalid numeric text produces a parse error.",
                },
                Question {
                    code: "let tasks: Vec<String> = Vec::new();\nlet first = tasks.first();",
                    prompt: "What is first?",
                    options: ["Err, because accessing a vector always returns a Result.", "None, because there is no first element.", "Some with an empty string."],
                    correct: 1,
                    explanation: "first returns an Option. An empty vector has no first element.",
                },
                Question {
                    code: "fn number(text: &str) -> Result<u32, std::num::ParseIntError> {\n    let value = text.parse::<u32>()?;\n    Ok(value + 1)\n}",
                    prompt: "What happens for invalid numeric text?",
                    options: ["The function adds 1 to zero.", "It returns None.", "The function returns the parse error before adding 1."],
                    correct: 2,
                    explanation: "The ? operator returns early on Err; the next line runs only on success.",
                },
                Question {
                    code: "assert!(validate_title(\"   \").is_err());",
                    prompt: "What behavior is this test checking?",
                    options: ["Whitespace-only titles are rejected.", "The title is returned unchanged.", "The successful path produces a task."],
                    correct: 0,
                    explanation: "is_err checks the error branch of Result. This test covers invalid input.",
                },
            ],
        },
        "handler" => Material {
            explanation: "<p>A route connects an HTTP method and path to a handler. The handler is a Rust function whose return value becomes the response. In Axum, <code>Json(value)</code> serializes the value as JSON and sets the content type.</p><p>An <code>async fn</code> runs when its future is driven by the runtime. For this first route, focus on the signature and the value it returns. The scaffold wires the runtime and the socket.</p>",
            walkthrough: "Read the example line by line. Follow the input, identify the rule being tested, then predict the result.",
            reading: "https://docs.rs/axum/latest/axum/response/index.html",
            questions: &[
                Question {
                    code: "async fn list() -> Json<Vec<String>> {\n    Json(Vec::new())\n}",
                    prompt: "What JSON body does this handler return?",
                    options: ["An empty array, [].", "An empty object, {}.", "The string null."],
                    correct: 0,
                    explanation: "Vec serializes as an array. An empty vector contains no elements.",
                },
                Question {
                    code: "Router::new().route(\"/tasks\", get(list))",
                    prompt: "Which request reaches list?",
                    options: ["POST /tasks", "GET /tasks", "GET /"],
                    correct: 1,
                    explanation: "The route requires the configured method and path.",
                },
                Question {
                    code: "Json(vec![\"read\", \"write\"])",
                    prompt: "What is represented in the JSON response?",
                    options: ["One object with two named fields.", "A Rust Vec printed as debug text.", "An array containing read and write."],
                    correct: 2,
                    explanation: "The Json wrapper serializes the vector into a JSON array.",
                },
                Question {
                    code: "async fn status() -> Json<bool> { Json(true) }",
                    prompt: "What JSON value is sent?",
                    options: ["The boolean true.", "The quoted string true.", "An empty response."],
                    correct: 0,
                    explanation: "The serialized value is a Boolean, so it has no surrounding quotes.",
                },
            ],
        },
        "create" => Material {
            explanation: "<p>The POST handler receives a typed JSON body. Validate the title before creating a task. <code>trim()</code> lets you check whether a title has any non-whitespace content. A valid creation returns <strong>201 Created</strong>. An empty title returns <strong>400 Bad Request</strong>.</p><p>Keep validation in a separate function that returns a <code>Result</code>. The handler can map that result to HTTP behavior, and tests can exercise validation without starting a server.</p>",
            walkthrough: "Read the example line by line. Follow the input, identify the rule being tested, then predict the result.",
            reading: "https://docs.rs/axum/latest/axum/struct.Json.html",
            questions: &[
                Question {
                    code: "if input.title.trim().is_empty() {\n    return Err(StatusCode::BAD_REQUEST);\n}",
                    prompt: "What happens for a title containing only spaces?",
                    options: ["The handler returns 400 before creating a task.", "The spaces are stored as a task.", "The handler returns 201 and an empty title."],
                    correct: 0,
                    explanation: "Trimming whitespace yields an empty string; the handler returns early with 400.",
                },
                Question {
                    code: "Ok((StatusCode::CREATED, Json(task)))",
                    prompt: "What status does the success branch return?",
                    options: ["200 OK.", "201 Created.", "400 Bad Request."],
                    correct: 1,
                    explanation: "The response tuple explicitly sets 201 and includes a JSON body.",
                },
                Question {
                    code: "struct NewTask { title: String }",
                    prompt: "What JSON value should title contain?",
                    options: ["A JSON array.", "A missing value.", "A JSON string."],
                    correct: 2,
                    explanation: "The Rust field is a required String, so the JSON value must be a string.",
                },
                Question {
                    code: "validate_title(&input.title)?;\ncreate_task(input.title);",
                    prompt: "When does create_task run?",
                    options: ["Only when validation succeeds.", "Before validation is checked.", "Even when validation returns Err."],
                    correct: 0,
                    explanation: "The ? returns early on a validation error. Creation runs only after success.",
                },
            ],
        },
        "list" => Material {
            explanation: "<p>Both handlers need access to the same task vector. Put it in application state. <code>Arc</code> lets handlers share ownership of that state, and <code>Mutex</code> lets one handler at a time access the vector while it is being changed.</p><p>Use a short lock while adding a task or copying a snapshot for a response. In-memory state lasts for the current server process. Test the sequence: start with an empty list, create a valid task, list it, and confirm that invalid input adds nothing.</p>",
            walkthrough: "Read the example line by line. Follow the input, identify the rule being tested, then predict the result.",
            reading: "https://docs.rs/axum/latest/axum/extract/struct.State.html",
            questions: &[
                Question {
                    code: "GET /tasks -> []\nPOST /tasks {\"title\":\"read\"} -> 201\nGET /tasks -> ?",
                    prompt: "What should the final request see? Why?",
                    options: ["A list containing read, because both routes use the same state.", "An empty list, because each route gets a separate vector.", "A 400, because GET needs a title."],
                    correct: 0,
                    explanation: "The successful POST changes the shared vector and the following GET reads it.",
                },
                Question {
                    code: "let snapshot = tasks.lock().unwrap().clone();\nJson(snapshot)",
                    prompt: "What is sent to the client?",
                    options: ["The lock itself.", "A snapshot of the tasks as a JSON array.", "A reference into server memory."],
                    correct: 1,
                    explanation: "Cloning captures the list while the lock is held; Json serializes the captured values.",
                },
                Question {
                    code: "POST /tasks {\"title\":\" \"} -> 400",
                    prompt: "What should happen to the existing list?",
                    options: ["It should gain a blank task.", "It should be emptied.", "It should stay unchanged."],
                    correct: 2,
                    explanation: "Validation happens before mutation, so an invalid request does not change the list.",
                },
                Question {
                    code: "POST /tasks {\"title\":\"read\"} -> 201\n<restart server>\nGET /tasks -> ?",
                    prompt: "What does GET return after restarting this in-memory server?",
                    options: ["An empty list.", "The same list with read.", "The previous HTTP status."],
                    correct: 0,
                    explanation: "The task vector is recreated when the process starts. No database is used in the learner project.",
                },
            ],
        },
        _ => return None,
    })
}
