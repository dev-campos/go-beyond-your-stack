use super::{Lesson, Level, Material, Question};

pub const TRACKS: &[(&str, &[&str])] = &[
    ("Cargo", &["setup", "cargo-targets", "cargo-workspaces"]),
    (
        "Bindings, functions, and structs",
        &["bindings", "task-methods", "task-invariants"],
    ),
    (
        "Ownership",
        &["ownership", "ownership-boundaries", "ownership-errors"],
    ),
    (
        "Borrowing",
        &["borrowing", "slice-borrows", "borrowed-views"],
    ),
    (
        "Error handling",
        &["errors", "error-context", "error-boundaries"],
    ),
    (
        "HTTP handlers",
        &["handler", "request-extractors", "http-response-contracts"],
    ),
    (
        "Creating tasks",
        &["create", "task-validation", "idempotent-create"],
    ),
    (
        "Listing tasks",
        &["list", "task-filters", "task-pagination"],
    ),
    (
        "Other prepared skills",
        &["iterators", "patterns", "modules", "git", "postman"],
    ),
];

pub const SKILLS: &[(u32, &str)] = &[
    (10015, "task-methods"),
    (10016, "task-invariants"),
    (10017, "ownership-boundaries"),
    (10018, "ownership-errors"),
    (10019, "slice-borrows"),
    (10020, "borrowed-views"),
    (10021, "error-context"),
    (10022, "error-boundaries"),
    (10023, "request-extractors"),
    (10024, "http-response-contracts"),
    (10025, "task-validation"),
    (10026, "idempotent-create"),
    (10027, "task-filters"),
    (10028, "task-pagination"),
];

pub fn prepared(slug: &str) -> Option<(Lesson<'static>, Material<'static>)> {
    Some(match slug {
        "task-methods" => (
            Lesson { slug: "task-methods", group: "Optional practice", title: "Task constructors and methods", outcome: "Construct a task with a default status.", level: Level::Advanced, minutes: 25 },
            Material {
                explanation: "<p>An associated function such as Task::new has no receiver. A method such as task.label() uses the value before the dot as its receiver. Constructors often set default fields.</p><pre><code>struct Task { title: String, done: bool }\nimpl Task {\n    fn new(title: String) -&gt; Self { Self { title, done: false } }\n    fn label(&amp;self) -&gt; &amp;str { &amp;self.title }\n}</code></pre><h3>Try it</h3><p>Add a status method and call it on a newly constructed task. Add a second constructor only if it creates a meaningful different initial state.</p><p><strong>Check your result</strong> The new task starts pending and exposes its status through a method.</p>",
                walkthrough: "Construct a task with a default status. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch05-03-method-syntax.html",
                questions: &[
                    Question { code: "Task::new(title)", prompt: "How is the constructor called?", options: ["Through the type", "On an existing task", "On the title value"], correct: 0, explanation: "new has no self parameter." },
                    Question { code: "task.label()", prompt: "Which value supplies self?", options: ["The Task type", "task", "A new Task"], correct: 1, explanation: "The value before the dot is the receiver." },
                    Question { code: "Self { title, done: false }", prompt: "What status does a new task have?", options: ["Complete", "Unspecified", "Pending"], correct: 2, explanation: "The constructor initializes done to false." },
                    Question { code: "fn label(&self) -> &str", prompt: "What does calling label do to task ownership?", options: ["Leaves ownership with the caller", "Moves the task", "Clones the task"], correct: 0, explanation: "The receiver is borrowed." },
                ],
            },
        ),
        "task-invariants" => (
            Lesson { slug: "task-invariants", group: "Optional practice", title: "Enforce task invariants", outcome: "Expose an API that preserves a valid task title.", level: Level::Expert, minutes: 45 },
            Material {
                explanation: "<p>An invariant is a property every value must satisfy. A private field keeps external callers from constructing arbitrary values. Validate before construction or replacement. Read access can expose a slice without permitting mutation.</p><pre><code>pub struct Title(String);\nimpl Title {\n    pub fn new(text: String) -&gt; Option&lt;Self&gt; {\n        if text.trim().is_empty() { None } else { Some(Self(text)) }\n    }\n    pub fn as_str(&amp;self) -&gt; &amp;str { &amp;self.0 }\n}</code></pre><h3>Try it</h3><p>Design a checked rename method. Try an ordinary title and a blank title. Decide what should happen to the previous title after the failed rename.</p><p><strong>Check your result</strong> Only a valid replacement changes the stored title, and callers cannot bypass validation directly.</p>",
                walkthrough: "Expose an API that preserves a valid task title. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch05-01-defining-structs.html",
                questions: &[
                    Question { code: "pub struct Title(String);", prompt: "Why keep the field private?", options: ["External callers use the checked constructor.", "Title cannot own a string.", "The compiler trims the field."], correct: 0, explanation: "Visibility lets the module control construction." },
                    Question { code: "Title::new(\"   \".into())", prompt: "What is returned?", options: ["A blank Title", "None", "A trimmed String"], correct: 1, explanation: "The blank case fails validation." },
                    Question { code: "fn as_str(&self) -> &str", prompt: "What can the caller do?", options: ["Replace the title", "Take the String", "Read the title"], correct: 2, explanation: "The result is a shared reference." },
                    Question { code: "fn replace(&mut self, candidate: String) -> bool", prompt: "When should the field be assigned?", options: ["After validation", "Before validation", "Only if the field is public"], correct: 0, explanation: "A failed update should preserve the previous valid title." },
                ],
            },
        ),
        "ownership-boundaries" => (
            Lesson { slug: "ownership-boundaries", group: "Optional practice", title: "Design ownership boundaries", outcome: "Choose where a value is owned at each call.", level: Level::Advanced, minutes: 35 },
            Material {
                explanation: "<p>Use &amp;str when an API only reads text. An API that stores text after returning needs a value it can hold. Moving a String into a collection changes its owner. Cloning makes a separate owned copy when both sides need one.</p><pre><code>fn log(title: &amp;str) { println!(\"{title}\"); }\nfn enqueue(queue: &amp;mut Vec&lt;String&gt;, title: String) { queue.push(title); }</code></pre><h3>Try it</h3><p>Trace a title through a log call, then into a queue. Try to use the original after enqueueing, read the diagnostic, and make a deliberate choice about which owner needs the value.</p><p><strong>Check your result</strong> You can explain who holds the String at each step and where a clone would copy data.</p>",
                walkthrough: "Choose where a value is owned at each call. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
                questions: &[
                    Question { code: "log(&title)", prompt: "Who owns title after the call?", options: ["The caller", "The logger", "The terminal"], correct: 0, explanation: "Logging only borrows the text." },
                    Question { code: "enqueue(&mut queue, title)", prompt: "Who holds the value after the call?", options: ["The original binding", "The queue", "Both bindings"], correct: 1, explanation: "The function passes ownership into the queue." },
                    Question { code: "fn log(title: &str)", prompt: "What can callers lend?", options: ["Only owned Strings by move", "Only vectors", "Owned string contents or a string slice"], correct: 2, explanation: "The function accepts a borrowed text slice." },
                    Question { code: "queue.push(title.clone())", prompt: "Does the caller keep its title?", options: ["Yes, the queue receives a copy.", "No, both values move.", "Yes, because no value enters the queue."], correct: 0, explanation: "Clone builds a separate owned String." },
                ],
            },
        ),
        "ownership-errors" => (
            Lesson { slug: "ownership-errors", group: "Optional practice", title: "Recover ownership after rejection", outcome: "Return an owned input when a fallible move fails.", level: Level::Expert, minutes: 40 },
            Material {
                explanation: "<p>An API that consumes a value can return it inside its error. On success the value moves into the destination. On failure the caller can match the result and recover its original input. This makes a retry possible without cloning first.</p><pre><code>fn enqueue(queue: &amp;mut Vec&lt;String&gt;, title: String) -&gt; Result&lt;(), String&gt; {\n    if title.trim().is_empty() { return Err(title); }\n    queue.push(title);\n    Ok(())\n}</code></pre><h3>Try it</h3><p>Extend the error to carry both the original title and a reason. Trace a valid title and a rejected title. Show how a caller keeps the rejected input for a retry.</p><p><strong>Check your result</strong> Exactly one of the queue and error owns the input after a call.</p>",
                walkthrough: "Return an owned input when a fallible move fails. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
                questions: &[
                    Question { code: "Err(title)", prompt: "Where does title go?", options: ["Into the error", "Into the queue", "Back into the old binding automatically"], correct: 0, explanation: "Err owns its payload." },
                    Question { code: "queue.push(title); Ok(())", prompt: "Who owns the accepted title?", options: ["The success value", "The queue", "The original caller"], correct: 1, explanation: "push moves the String into the vector." },
                    Question { code: "Err(original) => retry(original)", prompt: "Where does original come from?", options: ["A shared global title", "A new clone", "The error payload"], correct: 2, explanation: "Matching Err binds the owned payload." },
                    Question { code: "Result<(), (String, &'static str)>", prompt: "What can the error return?", options: ["The input and a reason", "Only a borrowed title", "The successful queue"], correct: 0, explanation: "The tuple can store two values." },
                ],
            },
        ),
        "slice-borrows" => (
            Lesson { slug: "slice-borrows", group: "Optional practice", title: "Borrow disjoint slices", outcome: "Mutate separate regions of a collection simultaneously.", level: Level::Advanced, minutes: 25 },
            Material {
                explanation: "<p>Rust rejects mutable references whose regions may overlap. Use split_at_mut to borrow two regions at once. The split index starts the right slice, and indexing starts at zero within each slice.</p><pre><code>let mut counts = [0, 0, 0, 0];\nlet (left, right) = counts.split_at_mut(2);\nleft[0] = 3;\nright[0] = 4;</code></pre><h3>Try it</h3><p>Change the split point to one and update the first and last elements through different slices. Predict the final array and compare it with the result.</p><p><strong>Check your result</strong> The two borrows are simultaneous and each assignment affects the intended original index.</p>",
                walkthrough: "Mutate separate regions of a collection simultaneously. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/std/primitive.slice.html#method.split_at_mut",
                questions: &[
                    Question { code: "counts.split_at_mut(2)", prompt: "Which indexes are in the left slice?", options: ["0 and 1", "1 and 2", "2 and 3"], correct: 0, explanation: "The split point itself belongs to the right." },
                    Question { code: "let (_, right) = counts.split_at_mut(2); right[0] = 4;", prompt: "Which absolute index changes?", options: ["0", "2", "3"], correct: 1, explanation: "Right starts at absolute index 2." },
                    Question { code: "let left = &mut counts[..2]; let right = &mut counts[2..];", prompt: "How can you express both borrows to the compiler?", options: ["Clone an unrelated array.", "Give both bindings the same index.", "Use split_at_mut(2)."], correct: 2, explanation: "The method returns two provably disjoint references." },
                    Question { code: "counts.split_at_mut(0)", prompt: "Which half contains every element?", options: ["Right", "Left", "Neither"], correct: 0, explanation: "The left region before index zero is empty." },
                ],
            },
        ),
        "borrowed-views" => (
            Lesson { slug: "borrowed-views", group: "Optional practice", title: "Tie a returned borrow to its source", outcome: "Read and describe relationships between input and output lifetimes.", level: Level::Expert, minutes: 45 },
            Material {
                explanation: "<p>A lifetime annotation relates borrows. It can identify which of two input references supplies a returned view. It does not extend the life of local data. If a function may return either input, both borrows must be valid for any use of the returned view.</p><pre><code>fn short_title&lt;'a&gt;(title: &amp;'a str, prefix: &amp;str) -&gt; &amp;'a str {\n    title.strip_prefix(prefix).unwrap_or(title)\n}</code></pre><h3>Try it</h3><p>Sketch a helper that could return either of two text references. Then try using the returned view after the shorter-lived source leaves scope. Read the compiler message and explain how to shorten the use or return owned text.</p><p><strong>Check your result</strong> The signature reflects which sources the result can borrow.</p>",
                walkthrough: "Read and describe relationships between input and output lifetimes. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html",
                questions: &[
                    Question { code: "fn short_title<'a>(title: &'a str, prefix: &str) -> &'a str", prompt: "Which input is the result tied to?", options: ["title", "prefix", "Neither"], correct: 0, explanation: "The signature shares 'a with title." },
                    Question { code: "fn choose<'a>(a: &'a str, b: &'a str) -> &'a str", prompt: "What limits the returned borrow?", options: ["Only the longer input lifetime.", "The overlap of the two inputs' valid lifetimes.", "Neither lifetime."], correct: 1, explanation: "Either input can supply the result." },
                    Question { code: "fn bad() -> &str { let s = String::from(\"task\"); &s }", prompt: "Why can't this return a view of s?", options: ["The local data is static.", "The reference owns the String.", "The local String is dropped at return."], correct: 2, explanation: "The borrow cannot outlive s." },
                    Question { code: "fn view(value: &str) -> &str", prompt: "Why is an explicit lifetime name unnecessary?", options: ["There is a single input lifetime.", "Every str is static.", "Rust copies the input."], correct: 0, explanation: "Lifetime elision ties the result to the single borrowed input." },
                ],
            },
        ),
        "error-context" => (
            Lesson { slug: "error-context", group: "Optional practice", title: "Preserve validation error context", outcome: "Propagate parse failures and distinguish them from domain failures.", level: Level::Advanced, minutes: 30 },
            Material {
                explanation: "<p>Use map_err to add context to a low-level error. The question-mark operator propagates Err and unwraps Ok. A value that parses as a number can still fail a rule such as requiring a positive task ID.</p><pre><code>fn parse_id(text: &amp;str) -&gt; Result&lt;u32, String&gt; {\n    let id = text.parse::&lt;u32&gt;().map_err(|err| format!(\"invalid task id: {err}\"))?;\n    if id == 0 { return Err(\"id must be positive\".into()); }\n    Ok(id)\n}</code></pre><h3>Try it</h3><p>Test a positive number, zero, and a nonnumeric string. Add context that names the input field and preserves the original parse diagnostic.</p><p><strong>Check your result</strong> The caller can tell parsing failure from a violation of the positive-ID rule.</p>",
                walkthrough: "Propagate parse failures and distinguish them from domain failures. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html",
                questions: &[
                    Question { code: "parse_id(\"cat\")", prompt: "What happens first?", options: ["Parsing fails with task ID context.", "The zero check runs.", "It returns Ok(0)."], correct: 0, explanation: "Question mark returns the mapped parse error early." },
                    Question { code: "parse_id(\"0\")", prompt: "Which error is returned?", options: ["The parser rejected zero.", "The ID must be positive.", "No error."], correct: 1, explanation: "Zero parses, then violates the application rule." },
                    Question { code: "parse_id(\"42\")", prompt: "What comes back?", options: ["Err with a parse error", "The original &str", "Ok(42)"], correct: 2, explanation: "Both checks pass." },
                    Question { code: "let id = parse_id(text)?;", prompt: "What happens on Err?", options: ["The surrounding function returns early.", "The code substitutes zero.", "id receives a Result."], correct: 0, explanation: "Question mark propagates the error." },
                ],
            },
        ),
        "error-boundaries" => (
            Lesson { slug: "error-boundaries", group: "Optional practice", title: "Design typed error boundaries", outcome: "Map domain and infrastructure failures to stable public responses.", level: Level::Expert, minutes: 45 },
            Material {
                explanation: "<p>Use error variants when callers must react differently to distinct failures. Map those variants at the HTTP boundary. A stable public response explains what a client can do while leaving connection details inside the application.</p><pre><code>enum CreateError { InvalidTitle, StoreUnavailable }\nfn status(error: CreateError) -&gt; u16 {\n    match error { CreateError::InvalidTitle =&gt; 400, CreateError::StoreUnavailable =&gt; 503 }\n}</code></pre><h3>Try it</h3><p>Add a conflict variant. Decide what HTTP status and message it gets, then trace where the original infrastructure diagnostic can be retained internally.</p><p><strong>Check your result</strong> The match handles each variant and the public response exposes only useful client information.</p>",
                walkthrough: "Map domain and infrastructure failures to stable public responses. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html",
                questions: &[
                    Question { code: "CreateError::InvalidTitle", prompt: "What status does the mapping select?", options: ["400", "503", "201"], correct: 0, explanation: "Invalid input gets the declared client error." },
                    Question { code: "CreateError::StoreUnavailable", prompt: "What should the client see?", options: ["The database connection string.", "A stable 503 response.", "A successful task."], correct: 1, explanation: "The response reports availability without revealing private details." },
                    Question { code: "enum CreateError { InvalidTitle, StoreUnavailable, Conflict }", prompt: "What happens to an exhaustive match missing Conflict?", options: ["Conflict is automatically ignored.", "The match returns 200 for Conflict.", "It needs a new branch."], correct: 2, explanation: "The compiler checks that each variant is handled." },
                    Question { code: "fn create() -> Result<Task, CreateError>", prompt: "Where should CreateError become an HTTP status?", options: ["In the HTTP layer", "In the Task data type", "Inside the storage adapter"], correct: 0, explanation: "The domain function returns typed errors and the HTTP boundary translates them." },
                ],
            },
        ),
        "request-extractors" => (
            Lesson { slug: "request-extractors", group: "Optional practice", title: "Choose Axum request extractors", outcome: "Place route, query, and body values in the right extractors.", level: Level::Advanced, minutes: 30 },
            Material {
                explanation: "<p>Path and Query read request parts. Json reads and deserializes the body, so it follows extractors that only need request parts. Each extractor gives a handler a typed input aimed at one source.</p><pre><code>async fn update(Path(id): Path&lt;u64&gt;, Query(opts): Query&lt;Options&gt;, Json(body): Json&lt;Changes&gt;) {\n    // use id, opts, and body\n}</code></pre><h3>Try it</h3><p>Sketch a task update endpoint that takes an ID in the path, a dry-run flag in the query, and a title in the JSON body. Write one example request and match each input to the signature.</p><p><strong>Check your result</strong> Each source uses the corresponding typed extractor and the body extractor goes last.</p>",
                walkthrough: "Place route, query, and body values in the right extractors. Trace the example and explain the result in your own words.",
                reading: "https://docs.rs/axum/0.8.9/axum/struct.Json.html#extractor-example",
                questions: &[
                    Question { code: "/tasks/42?dry_run=true", prompt: "Where does 42 come from?", options: ["Path", "Json", "A response header"], correct: 0, explanation: "It is embedded in the route." },
                    Question { code: "/tasks/42?dry_run=true", prompt: "Which extractor reads dry_run?", options: ["Path", "Query", "Json"], correct: 1, explanation: "The query string begins after the question mark." },
                    Question { code: "Path(id), Json(body), Query(opts)", prompt: "What ordering change is needed?", options: ["Move Json first.", "Remove Path.", "Move Json last."], correct: 2, explanation: "Json consumes the body." },
                    Question { code: "Content-Type: application/json", prompt: "Which extractor can deserialize a typed body?", options: ["Json", "Path", "Query"], correct: 0, explanation: "Json reads the request body." },
                ],
            },
        ),
        "http-response-contracts" => (
            Lesson { slug: "http-response-contracts", group: "Optional practice", title: "Keep HTTP response contracts consistent", outcome: "Give a handler a common response type while preserving status and body.", level: Level::Expert, minutes: 45 },
            Material {
                explanation: "<p>A handler can return different statuses and JSON shapes through the same Response type. A match whose branches start with different Rust types can convert each outcome with IntoResponse. Assert status and body from the client's perspective.</p><pre><code>match result {\n    Ok(task) =&gt; (StatusCode::OK, Json(task)).into_response(),\n    Err(err) =&gt; (StatusCode::NOT_FOUND, Json(err)).into_response(),\n}</code></pre><h3>Try it</h3><p>Write down expected status and JSON for one successful read and one missing task. Then design a test that catches an error body changed from an object to a string.</p><p><strong>Check your result</strong> Both branches produce one handler response type and keep their distinct public shapes.</p>",
                walkthrough: "Give a handler a common response type while preserving status and body. Trace the example and explain the result in your own words.",
                reading: "https://docs.rs/axum/0.8.9/axum/response/trait.IntoResponse.html",
                questions: &[
                    Question { code: "Ok(task) => (StatusCode::OK, Json(task)).into_response()", prompt: "What should the success test assert?", options: ["200 and the expected task JSON", "Only that the code compiles", "404 with an error body"], correct: 0, explanation: "Status and serialized content are both observable." },
                    Question { code: "Err(err) => (StatusCode::NOT_FOUND, Json(err)).into_response()", prompt: "What does the missing branch send?", options: ["200 with null", "404 with JSON", "A panic"], correct: 1, explanation: "The code explicitly builds the missing-resource response." },
                    Question { code: "Json<Task> and Json<ErrorBody>", prompt: "Why convert both branches to Response?", options: ["To force the same JSON schema.", "To convert every status to 200.", "To give both branches a common type."], correct: 2, explanation: "Different payloads can both be represented as a Response." },
                    Question { code: "GET /tasks/unknown", prompt: "What catches a breaking change to the error shape?", options: ["A test of status and public error body.", "A compiler check alone.", "A test that only sends a valid ID."], correct: 0, explanation: "A contract test compares observable failure behavior." },
                ],
            },
        ),
        "task-validation" => (
            Lesson { slug: "task-validation", group: "Optional practice", title: "Separate validation from persistence", outcome: "Validate and normalize a title before writing it.", level: Level::Advanced, minutes: 30 },
            Material {
                explanation: "<p>Validate the input a client controls before calling the store. Keep the validator independent so it can be exercised without HTTP or a database. A rejected title should produce a client error and no write.</p><pre><code>let title = input.title.trim();\nif title.is_empty() { return Err(CreateError::InvalidTitle); }\nstore.insert(title).await?</code></pre><h3>Try it</h3><p>Trace blank, padded, and ordinary titles. For each input, note the normalized value, response, and whether storage receives a write.</p><p><strong>Check your result</strong> Invalid input causes zero writes and valid input is normalized before the write.</p>",
                walkthrough: "Validate and normalize a title before writing it. Trace the example and explain the result in your own words.",
                reading: "https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html",
                questions: &[
                    Question { code: "input.title = \"   \"", prompt: "Should storage receive an insert?", options: ["No, the trimmed title is empty.", "Yes, then delete it.", "Yes, because spaces are characters."], correct: 0, explanation: "Validation returns before the call." },
                    Question { code: "input.title = \" Read \"; let title = input.title.trim();", prompt: "What gets stored?", options: ["The original padded text", "Read without padding", "An empty title"], correct: 1, explanation: "The store receives the normalized value." },
                    Question { code: "validate_title(input) -> Result<Title, InvalidTitle>", prompt: "How can this be tested without HTTP?", options: ["Insert rows directly.", "Start the endpoint anyway.", "Call the validator with example strings."], correct: 2, explanation: "The validator can be called with only its input." },
                    Question { code: "POST with an invalid title", prompt: "What verifies rejection before any write?", options: ["A client error and an unchanged store.", "A success response and a new task.", "A write followed by a server error."], correct: 0, explanation: "State and response both matter." },
                ],
            },
        ),
        "idempotent-create" => (
            Lesson { slug: "idempotent-create", group: "Optional practice", title: "Make task creation safe to retry", outcome: "Define a retry contract with an idempotency key and atomic storage.", level: Level::Expert, minutes: 55 },
            Material {
                explanation: "<p>A client may retry after a successful request whose response got lost. Associate a request key with its validated input and result. Commit the key and the task together so concurrent retries cannot create duplicates. Replay an identical request and reject a conflicting reuse.</p><pre><code>POST /tasks\nIdempotency-Key: client-42\n{\"title\":\"Read\"}</code></pre><h3>Try it</h3><p>Draw two identical requests arriving concurrently. Mark the point where a uniqueness constraint and transaction resolve the race. Repeat for a conflicting request that reuses the key.</p><p><strong>Check your result</strong> Exactly one task is created and only the identical retry replays its result.</p>",
                walkthrough: "Define a retry contract with an idempotency key and atomic storage. Trace the example and explain the result in your own words.",
                reading: "https://datatracker.ietf.org/doc/html/draft-ietf-httpapi-idempotency-key-header",
                questions: &[
                    Question { code: "key=client-42, title=Read; existing result=task 10", prompt: "What should an identical retry get?", options: ["The result for task 10", "A second task", "Task 10 with a new ID"], correct: 0, explanation: "Replaying the stored result avoids a duplicate write." },
                    Question { code: "existing key=client-42, title=Read; retry title=Write", prompt: "What should happen?", options: ["Overwrite the original silently.", "Reject the conflicting reuse.", "Add another task under the same key."], correct: 1, explanation: "A key refers to the original operation." },
                    Question { code: "check key -> insert task -> record key", prompt: "Why coordinate these storage steps?", options: ["It avoids having to validate input.", "It changes the task type.", "Concurrent retries might both create a task."], correct: 2, explanation: "A race exists between the check and the record." },
                    Question { code: "First request committed; response lost", prompt: "How should the test simulate a retry?", options: ["Repeat the same request and check its ID and task count.", "Delete the old task before retrying.", "Repeat with a different key."], correct: 0, explanation: "The identical retry should return the original ID with no new row." },
                ],
            },
        ),
        "task-filters" => (
            Lesson { slug: "task-filters", group: "Optional practice", title: "Filter task lists predictably", outcome: "Distinguish an absent filter from explicit false and use stable order.", level: Level::Advanced, minutes: 25 },
            Material {
                explanation: "<p>An optional Boolean filter has three cases: absent, true, and false. An absent value leaves both statuses eligible. A valid filter may match nothing. Sort by a stable field such as task ID so repeated reads are predictable.</p><pre><code>GET /tasks?done=false\nStored: 1 = done, 2 = pending, 3 = pending</code></pre><h3>Try it</h3><p>Use three mixed-status tasks to trace unfiltered, completed-only, and pending-only requests. Include an empty result and compare ordering across all four responses.</p><p><strong>Check your result</strong> The absent and explicit-false cases differ, and selected items remain in stable order.</p>",
                walkthrough: "Distinguish an absent filter from explicit false and use stable order. Trace the example and explain the result in your own words.",
                reading: "https://docs.rs/axum/0.8.9/axum/extract/struct.Query.html",
                questions: &[
                    Question { code: "GET /tasks?done=false", prompt: "Which tasks match?", options: ["Pending tasks", "Completed tasks", "Every task"], correct: 0, explanation: "An explicit false selects pending tasks." },
                    Question { code: "GET /tasks", prompt: "What does an absent filter mean?", options: ["Only completed tasks are eligible.", "Both statuses are eligible.", "The request must fail."], correct: 1, explanation: "The absence of a filter places no restriction on done." },
                    Question { code: "Sort ids ascending after filtering: [7, 2, 4]", prompt: "Which order is returned?", options: ["7, 4, 2", "A random order", "2, 4, 7"], correct: 2, explanation: "Ascending IDs give a predictable sequence." },
                    Question { code: "GET /tasks?done=true; all tasks pending", prompt: "What should a successful response contain?", options: ["An empty list", "The unfiltered list", "A missing-resource error"], correct: 0, explanation: "A valid list query can have no matches." },
                ],
            },
        ),
        "task-pagination" => (
            Lesson { slug: "task-pagination", group: "Optional practice", title: "Paginate task lists with a stable cursor", outcome: "Preserve ordering across pages using a cursor and a validated limit.", level: Level::Expert, minutes: 50 },
            Material {
                explanation: "<p>A cursor marks a boundary in a defined order. With unique ascending task IDs, pick IDs strictly greater than after_id and take up to the validated limit. When more rows exist, return the last ID in the page as the next cursor.</p><pre><code>IDs: [3, 5, 8, 13]\nGET /tasks?after_id=5&amp;limit=2</code></pre><h3>Try it</h3><p>Trace a two-page read. Remove an earlier item after the first page and compare cursor behavior with an offset. Then sketch how to handle tasks sharing a timestamp.</p><p><strong>Check your result</strong> The cursor continues from a stable key without repeating an earlier item.</p>",
                walkthrough: "Preserve ordering across pages using a cursor and a validated limit. Trace the example and explain the result in your own words.",
                reading: "https://docs.rs/axum/0.8.9/axum/extract/struct.Query.html",
                questions: &[
                    Question { code: "[3, 5, 8, 13]; after_id=5; limit=2", prompt: "Which IDs are returned?", options: ["8 and 13", "5 and 8", "3 and 5"], correct: 0, explanation: "The exclusive cursor skips 5 and every smaller ID." },
                    Question { code: "Page [3, 5]; more rows exist", prompt: "What is the next cursor?", options: ["3", "5", "2"], correct: 1, explanation: "The boundary is the last returned ID." },
                    Question { code: "Multiple tasks share one timestamp", prompt: "How do you make timestamp ordering deterministic?", options: ["Use a random order.", "Ignore rows with duplicate times.", "Add a unique tie-breaker to the ordering and cursor."], correct: 2, explanation: "A stable sort key distinguishes rows sharing one timestamp." },
                    Question { code: "GET /tasks?limit=0", prompt: "What if the contract requires a positive limit?", options: ["Reject it before the query.", "Return every task.", "Divide by zero."], correct: 0, explanation: "Validate the limit before asking storage for rows." },
                ],
            },
        ),
        _ => return None,
    })
}
