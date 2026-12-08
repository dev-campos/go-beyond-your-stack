use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};
use tiny_http::{Response, Server};

struct App {
    child: Child,
    directory: PathBuf,
    base: String,
    client: ureq::Agent,
}

impl App {
    fn start(tutor: Option<&Tutor>) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let directory = std::env::temp_dir().join(format!(
            "rust-roadmap-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_roadmap-web"))
            .current_dir(&directory)
            .env("ROADMAP_PORT", "0")
            .env("ROADMAP_DB", directory.join("test.sqlite3"))
            .env("LLM_API_KEY", tutor.map_or("", |_| "test-key"))
            .env("LLM_MODEL", "test-model")
            .env("LLM_CHAT_URL", tutor.map_or("", |mock| mock.url.as_str()))
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut startup = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut startup)
            .unwrap();
        let base = startup
            .split_once("http://")
            .map(|(_, addr)| format!("http://{}", addr.trim()))
            .expect("app printed its listening address");
        Self {
            child,
            directory,
            base,
            client: ureq::AgentBuilder::new()
                .redirects(0)
                .timeout(Duration::from_secs(5))
                .build(),
        }
    }

    fn get(&self, path: &str) -> String {
        let response = self
            .client
            .get(&format!("{}{path}", self.base))
            .call()
            .unwrap();
        assert_eq!(response.status(), 200);
        response.into_string().unwrap()
    }

    fn post(&self, path: &str, form: &[(&str, &str)]) -> ureq::Response {
        self.post_accept(path, form, "text/html")
    }

    fn post_accept(&self, path: &str, form: &[(&str, &str)], accept: &str) -> ureq::Response {
        let encoded: String = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(form)
            .finish();
        match self
            .client
            .post(&format!("{}{path}", self.base))
            .set("Accept", accept)
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&encoded)
        {
            Ok(response) | Err(ureq::Error::Status(_, response)) => response,
            Err(error) => panic!("{error}"),
        }
    }

    fn redirect(&self, path: &str, form: &[(&str, &str)]) -> String {
        let response = self.post(path, form);
        assert_eq!(response.status(), 303);
        response.header("Location").unwrap().to_owned()
    }

    fn profile(&self) -> String {
        self.redirect("/profiles", &[("name", "Test learner"), ("goal", "api")])
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.directory);
    }
}

struct Tutor {
    url: String,
    requests: Arc<Mutex<Vec<Value>>>,
    server: Arc<Server>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Tutor {
    fn start() -> Self {
        Self::with_status(200)
    }

    fn with_status(status: u16) -> Self {
        let server = Arc::new(Server::http("127.0.0.1:0").unwrap());
        let url = format!("http://{}", server.server_addr());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::clone(&requests);
        let listener = Arc::clone(&server);
        let worker = thread::spawn(move || {
            while let Ok(mut request) = listener.recv() {
                let body: Value = serde_json::from_reader(request.as_reader()).unwrap();
                let context: Value =
                    serde_json::from_str(body["messages"][1]["content"].as_str().unwrap()).unwrap();
                if status >= 400 {
                    captured.lock().unwrap().push(context);
                    request.respond(Response::empty(status)).unwrap();
                    continue;
                }
                let reply = match context["response_format"].as_str() {
                    Some("lesson packet") => json!({
                        "title": "Iterators", "objective": "Read the item in the iterator",
                        "estimated_minutes": 40,
                        "explanation": "Try `collect()`.\n\n```rust\nlet items: Vec<u32> = values.collect();\n```\n\n<script>unsafe</script>",
                        "setup": "Create a Cargo project.\n\n```sh\ncargo run\n```",
                        "exercise": "Print the first item.",
                        "questions": (1..=4).map(|n| json!({
                            "code": format!("let value = {n};"), "prompt": "What is value?",
                            "options": [n.to_string(), "none".to_owned(), "false".to_owned()],
                            "correct": 0, "explanation": "The assignment gives value its contents."
                        })).collect::<Vec<_>>()
                    })
                    .to_string(),
                    Some(_) => {
                        json!({"passed":context["learner_answer"] == "A correct answer","feedback":"Look at the printed line."}).to_string()
                    }
                    None => "Compare your answer with the example.".into(),
                };
                captured.lock().unwrap().push(context);
                let response = json!({"choices":[{"message":{"content":reply}}]});
                request
                    .respond(Response::from_string(response.to_string()))
                    .unwrap();
            }
        });
        Self {
            url,
            requests,
            server,
            worker: Some(worker),
        }
    }
}

impl Drop for Tutor {
    fn drop(&mut self) {
        self.server.unblock();
        if let Some(worker) = self.worker.take() {
            worker.join().unwrap();
        }
    }
}

fn round(page: &str) -> &str {
    page.split_once("name='round' value='")
        .unwrap()
        .1
        .split('\'')
        .next()
        .unwrap()
}

#[test]
fn learning_navigation_marks_exactly_one_current_section() {
    let app = App::start(None);
    let profile = app.profile();
    for (page, active) in [
        ("", ""),
        ("/gaps", "/gaps"),
        ("/optional", "/optional"),
        ("/reference", "/reference"),
        ("/lessons/setup", ""),
        ("/lessons/iterators", "/optional"),
    ] {
        let html = app.get(&format!("{profile}{page}"));
        assert_eq!(html.matches("aria-current='location'").count(), 1);
        assert!(html.contains(&format!("href='{profile}{active}' aria-current='location'")));
    }
}

#[test]
fn api_completion_requires_resolving_the_remaining_transferable_gaps() {
    let app = App::start(None);
    let profile = app.profile();
    let id: i64 = profile.rsplit('/').next().unwrap().parse().unwrap();
    let db = rusqlite::Connection::open(app.directory.join("test.sqlite3")).unwrap();
    for lesson in [
        "setup",
        "bindings",
        "ownership",
        "borrowing",
        "errors",
        "handler",
        "create",
        "list",
    ] {
        db.execute(
            "INSERT INTO lesson_attempts (profile_id,lesson,question,selected,passed,round)
             VALUES (?1,?2,0,0,1,date('now','localtime'))",
            rusqlite::params![id, lesson],
        )
        .unwrap();
    }
    assert!(!app.get(&profile).contains("Path complete"));
    assert!(app
        .get(&profile)
        .contains("Review your remaining skill gaps"));
    for skill in ["221", "377", "256"] {
        app.redirect(
            &format!("{profile}/gaps/edit"),
            &[("skill", skill), ("edit", "remove")],
        );
    }
    assert!(app.get(&profile).contains("Path complete"));
}

#[test]
fn goal_changes_update_required_skills_and_keep_ratings_for_added_skills() {
    let app = App::start(None);
    let profile = app.profile();
    let gaps = format!("{profile}/gaps");
    let edit = format!("{gaps}/edit");
    let page = app.get(&gaps);
    assert!(page.contains("name='level-10005'"));
    assert!(!page.contains("name='level-10010'"));
    app.redirect(&edit, &[("skill", "10010"), ("edit", "add")]);
    app.redirect(
        &gaps,
        &[("goal", "cli"), ("level-10005", "1"), ("level-10010", "2")],
    );
    let cli = app.get(&gaps);
    assert!(cli.contains("name='level-10004'"));
    assert!(!cli.contains("name='level-10005'"));
    assert!(cli.contains("name='level-10010'><option value='0'>New to it</option><option value='1'>Some experience</option><option value='2' selected>"));
    app.redirect(&edit, &[("skill", "10010"), ("edit", "remove")]);
    assert!(!app.get(&gaps).contains("name='level-10010'"));
    app.redirect(&edit, &[("skill", "10010"), ("edit", "add")]);
    app.redirect(&gaps, &[("goal", "api")]);
    let api = app.get(&gaps);
    assert!(api.contains(
        "name='level-10005'><option value='0'>New to it</option><option value='1' selected>"
    ));
    assert!(api.contains("name='level-10010'><option value='0'>New to it</option><option value='1'>Some experience</option><option value='2' selected>"));
}

#[test]
fn profile_rates_http_request_handling_while_the_lesson_keeps_its_title() {
    let app = App::start(None);
    let profile = app.profile();
    let gaps = app.get(&format!("{profile}/gaps"));
    assert!(gaps.contains("<label for='level-10005'>HTTP request handling in Rust</label>"));
    assert!(!gaps.contains("Your first HTTP handler"));
    let lesson = app.get(&format!("{profile}/lessons/handler"));
    assert!(lesson.contains("<h1>Your first HTTP handler</h1>"));
    assert!(lesson.contains("<strong>Skill</strong> HTTP request handling in Rust"));
}

#[test]
fn provider_outage_preserves_the_written_answer_and_allows_offline_completion() {
    let tutor = Tutor::with_status(503);
    let app = App::start(Some(&tutor));
    let lesson = format!("{}/lessons/setup", app.profile());
    let online = app.get(&lesson);
    assert!(online.contains("Tutor online"));
    let written = "Ready is printed by println in main.";
    let result = app.redirect(
        &lesson,
        &[
            ("question", "0"),
            ("round", round(&online)),
            ("written", written),
        ],
    );
    let fallback = app.get(result.split('#').next().unwrap());
    assert!(fallback.contains("Offline fallback"));
    assert!(fallback.contains(written));
    assert!(fallback.contains("Choose one answer"));
    assert!(!fallback.contains("Lesson complete"));

    let graded = app.redirect(
        &lesson,
        &[
            ("question", "0"),
            ("round", round(&fallback)),
            ("answer", "0"),
        ],
    );
    let completed = app.get(graded.split('#').next().unwrap());
    assert!(completed.contains("Lesson complete"));
    assert!(completed.contains(&format!(
        "<strong>Earlier written answer</strong> {written}"
    )));
    let requests = tutor.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0]["learner_answer"], written);
}

#[test]
fn first_question_offline_fallback_resumes_on_a_later_day() {
    let app = App::start(None);
    let profile = app.profile();
    let id: i64 = profile.rsplit('/').next().unwrap().parse().unwrap();
    let lesson = format!("{profile}/lessons/setup");
    let db = rusqlite::Connection::open(app.directory.join("test.sqlite3")).unwrap();
    let yesterday: String = db
        .query_row("SELECT date('now','localtime','-1 day')", [], |row| {
            row.get(0)
        })
        .unwrap();
    db.execute(
        "INSERT INTO tutor_fallbacks VALUES (?1,'setup',0,?2,'My answer before the outage')",
        rusqlite::params![id, yesterday],
    )
    .unwrap();
    let page = app.get(&lesson);
    assert!(page.contains("My answer before the outage"));
    assert_eq!(round(&page), yesterday);
    let result = app.redirect(
        &lesson,
        &[("question", "0"), ("round", &yesterday), ("answer", "0")],
    );
    assert!(app
        .get(result.split('#').next().unwrap())
        .contains("Lesson complete"));
}

#[test]
fn valid_unicode_placement_submits_and_oversized_profile_save_keeps_existing_experience() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let profile = app.profile();
    let gaps = format!("{profile}/gaps");
    app.redirect(
        &gaps,
        &[("experience", "Existing experience"), ("level-377", "2")],
    );
    let answer = "学".repeat(300);
    let page = app
        .post(
            &format!("{profile}/placement/377"),
            &[
                ("mode", "written"),
                ("answer-0", &answer),
                ("answer-1", &answer),
                ("answer-2", &answer),
            ],
        )
        .into_string()
        .unwrap();
    assert!(page.contains("Look at the printed line."));
    assert!(page.contains(&answer));
    app.redirect(
        &format!("{profile}/lessons/setup/tutor-mode"),
        &[("mode", "offline")],
    );
    let offline = app
        .post(
            &format!("{profile}/placement/377"),
            &[
                ("mode", "written"),
                ("answer-0", &answer),
                ("answer-1", &answer),
                ("answer-2", &answer),
            ],
        )
        .into_string()
        .unwrap();
    assert!(offline.contains(&answer));
    assert!(offline.contains("type='radio'"));
    assert_eq!(tutor.requests.lock().unwrap().len(), 1);
    let response = app.post(&gaps, &[("experience", &"x".repeat(17000))]);
    assert_eq!(response.status(), 413);
    assert!(app.get(&gaps).contains("Existing experience"));
}

#[test]
fn switching_offline_keeps_a_written_answer_submitted_from_an_older_tab() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let profile = app.profile();
    let lesson = format!("{profile}/lessons/setup");
    let earlier = app.get(&lesson);
    app.redirect(&format!("{lesson}/tutor-mode"), &[("mode", "offline")]);
    let at_question = app.redirect(
        &lesson,
        &[
            ("question", "0"),
            ("round", round(&earlier)),
            ("written", "Ready comes from println."),
        ],
    );
    let fallback = app.get(at_question.split('#').next().unwrap());
    assert!(fallback.contains("Ready comes from println."));
    assert!(fallback.contains("Choose one answer"));
    assert!(tutor.requests.lock().unwrap().is_empty());
}

#[test]
fn follow_up_uses_the_viewed_answer_and_offers_help_after_a_failed_live_round() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let lesson = format!("{}/lessons/setup", app.profile());
    for step in 0..4 {
        let page = app.get(&lesson);
        app.redirect(
            &lesson,
            &[
                ("question", &step.to_string()),
                ("round", round(&page)),
                ("written", &format!("My guess {step}")),
            ],
        );
    }
    let page = app.get(&lesson);
    assert!(page.contains("Work through this with the tutor"));
    app.redirect(
        &format!("{lesson}/ask"),
        &[("question", "1"), ("message", "Why was my answer wrong?")],
    );
    let requests = tutor.requests.lock().unwrap();
    assert_eq!(
        requests.last().unwrap()["exercise"]["attempt"]["answer"],
        "My guess 1"
    );
    assert_eq!(
        requests.last().unwrap()["exercise"]["attempt"]["passed"],
        false
    );
    assert_eq!(
        requests.last().unwrap()["exercise"]["attempt"]["feedback"],
        "Look at the printed line."
    );
    assert!(!requests
        .last()
        .unwrap()
        .to_string()
        .contains("Test learner"));
}

#[test]
fn follow_up_from_an_older_tab_coaches_the_original_round_after_restart() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let lesson = format!("{}/lessons/setup", app.profile());
    let initial = app.get(&lesson);
    let original_round = round(&initial);
    for (index, written) in ["First guess", "Second guess", "A correct answer"]
        .into_iter()
        .enumerate()
    {
        app.redirect(
            &lesson,
            &[
                ("question", &index.to_string()),
                ("round", original_round),
                ("written", written),
            ],
        );
    }
    app.redirect(&format!("{lesson}/restart"), &[("round", original_round)]);
    app.redirect(
        &format!("{lesson}/ask"),
        &[
            ("question", "1"),
            ("round", original_round),
            ("message", "Why was this wrong?"),
        ],
    );
    let requests = tutor.requests.lock().unwrap();
    assert_eq!(
        requests.last().unwrap()["exercise"]["attempt"]["answer"],
        "Second guess"
    );
    assert_eq!(
        requests.last().unwrap()["exercise"]["attempt"]["passed"],
        false
    );
}

#[test]
fn saving_a_packet_twice_returns_the_same_lesson_only_to_its_owner() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let owner = app.profile();
    let other = app.profile();
    let draft = app.redirect(&format!("{owner}/optional"), &[("topic", "iterators")]);
    let lesson = app.redirect(&draft, &[]);
    assert_eq!(app.redirect(&draft, &[]), lesson);
    assert_eq!(app.post(&draft.replace(&owner, &other), &[]).status(), 404);
}

#[test]
fn generated_lesson_retry_opens_a_formatted_preview_and_save_lists_it() {
    let tutor = Tutor::start();
    let app = App::start(Some(&tutor));
    let owner = app.profile();
    let optional = format!("{owner}/optional");
    let rejected = app.post_accept(&optional, &[("topic", "iterators"), ("level", "wrong")], "application/json");
    assert_eq!(rejected.status(), 422);
    let rejected: Value = rejected.into_json().unwrap();
    assert!(rejected["error"].is_string());

    let generated = app.post_accept(&optional, &[("topic", "iterators"), ("level", "advanced")], "application/json");
    assert_eq!(generated.status(), 201);
    let generated: Value = generated.into_json().unwrap();
    let draft = generated["location"].as_str().unwrap();
    assert!(!app.get(&optional).contains("id='generated-lessons'"));
    let preview = app.get(draft);
    assert!(preview.contains("Save lesson"));
    let lesson = app.redirect(draft, &[]);
    let saved = app.get(&lesson);
    for page in [preview, saved] {
        assert!(page.contains("<code>collect()</code>"));
        assert!(page.contains("<pre><code>let items: Vec&lt;u32&gt; = values.collect();</code></pre>"));
        assert!(page.contains("<pre><code>cargo run</code></pre>"));
        assert!(page.contains("&lt;script&gt;unsafe&lt;/script&gt;"));
        assert!(!page.contains("<script>unsafe</script>"));
        assert!(!page.contains("```"));
    }
    for url in [&owner, &optional] {
        let page = app.get(url);
        let section = page.split_once("id='generated-lessons'").unwrap().1;
        assert!(section.split("</section>").next().unwrap().contains(&lesson));
    }
}
