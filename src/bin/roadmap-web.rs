#[path = "../web/course.rs"]
mod course;
#[path = "../web/extra.rs"]
mod extra;
#[path = "../web/follow_up.rs"]
mod follow_up;
#[path = "../web/profile.rs"]
mod profile;
#[path = "../provider.rs"]
mod provider;
#[path = "../web/resources.rs"]
mod resources;

use course::{material, Lesson, Material, Question, LESSONS};
use rusqlite::{params, Connection, OptionalExtension};
use rust_roadmap::{graph, PracticeRubric};
use serde::Deserialize;
use serde_json::json;
use std::{env, error::Error, io::Read};
use tiny_http::{Header, Method, Request, Response, ResponseBox, Server};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let database = env::var("ROADMAP_DB").unwrap_or_else(|_| ".roadmap.sqlite3".into());
    let port = env::var("ROADMAP_PORT").unwrap_or_else(|_| "3000".into());
    let db = Connection::open(database)?;
    db.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS profiles (
             id INTEGER PRIMARY KEY, name TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS last_profile (
             slot INTEGER PRIMARY KEY CHECK(slot = 1),
             profile_id INTEGER NOT NULL REFERENCES profiles(id)
         );
         CREATE TABLE IF NOT EXISTS attempts (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             question INTEGER NOT NULL,
             answer INTEGER NOT NULL,
             passed INTEGER NOT NULL,
             attempted_on TEXT NOT NULL DEFAULT (date('now', 'localtime')),
             graded_on TEXT NOT NULL DEFAULT (date('now', 'localtime')),
             PRIMARY KEY (profile_id, attempted_on, question)
         );
         CREATE TABLE IF NOT EXISTS lesson_attempts (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             lesson TEXT NOT NULL,
             question INTEGER NOT NULL,
             selected INTEGER,
             written TEXT,
             feedback TEXT,
             passed INTEGER NOT NULL,
             round TEXT NOT NULL,
             graded_on TEXT NOT NULL DEFAULT (date('now', 'localtime')),
             PRIMARY KEY (profile_id, lesson, round, question)
         );
         CREATE TABLE IF NOT EXISTS tutor_fallbacks (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             lesson TEXT NOT NULL,
             question INTEGER NOT NULL,
             round TEXT NOT NULL,
             written TEXT NOT NULL,
             PRIMARY KEY (profile_id, lesson, round, question)
         );
         CREATE TABLE IF NOT EXISTS tutor_preferences (
             profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
             offline INTEGER NOT NULL CHECK (offline IN (0, 1))
         );
         CREATE TABLE IF NOT EXISTS lesson_restarts (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             lesson TEXT NOT NULL,
             round TEXT NOT NULL,
             PRIMARY KEY (profile_id, lesson)
         );
         CREATE TABLE IF NOT EXISTS lesson_visits (
             profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
             lesson TEXT NOT NULL
         );
         INSERT OR IGNORE INTO lesson_attempts
             (profile_id, lesson, question, selected, passed, round, graded_on)
             SELECT profile_id, 'ownership', question, answer, passed, attempted_on, graded_on
             FROM attempts;",
    )?;
    profile::init(&db)?;
    extra::init(&db)?;
    follow_up::init(&db)?;
    let server = Server::http(format!("127.0.0.1:{port}"))?;
    println!("Rust Roadmap is running at http://{}", server.server_addr());
    for mut request in server.incoming_requests() {
        let response = match route(&db, &mut request) {
            Ok(response) => response,
            Err(error) if error.is::<FormTooLarge>() => page(
                413,
                "Form too large",
                "<h1>This form is too large</h1><p>Go back and shorten your answer or profile text.</p>".into(),
            ),
            Err(error) => {
                eprintln!("Request failed: {error}");
                page(
                    500,
                    "Something went wrong",
                    "<h1>Could not load this page</h1><a href='/'>Try again</a>".into(),
                )
            }
        };
        if let Err(error) = request.respond(response) {
            eprintln!("Could not send response: {error}");
        }
    }
    Ok(())
}

fn route(db: &Connection, request: &mut Request) -> Result<ResponseBox> {
    let request_header = |name| {
        request
            .headers()
            .iter()
            .find(|header| header.field.equiv(name))
            .map(|header| header.value.as_str())
    };
    let host = request_header("Host").unwrap_or_default();
    let host_name = host.split_once(':').map_or(host, |(name, _)| name);
    let cross_origin = request.method() == &Method::Post
        && (request_header("Sec-Fetch-Site") == Some("cross-site")
            || request_header("Origin").is_some_and(|origin| origin != format!("http://{host}")));
    if !matches!(host_name, "127.0.0.1" | "localhost") || cross_origin {
        return Ok(page(
            403,
            "Local request required",
            "<h1>Open Rust Roadmap from localhost</h1>".into(),
        ));
    }
    let (path, query) = request.url().split_once('?').unwrap_or((request.url(), ""));
    let path = path.to_owned();
    let question = url::form_urlencoded::parse(query.as_bytes()).find_map(|(key, value)| {
        (key == "question")
            .then(|| value.parse::<usize>().ok())
            .flatten()
    });
    let recheck_unavailable = url::form_urlencoded::parse(query.as_bytes())
        .any(|(key, value)| key == "recheck" && value == "unavailable");
    let parts: Vec<_> = path.split('/').collect();
    match (request.method(), parts.as_slice()) {
        (Method::Get, ["", "style.css"]) => {
            Ok(Response::from_string(include_str!("../web/style.css"))
                .with_header(header("Content-Type", "text/css; charset=utf-8"))
                .boxed())
        }
        (Method::Get, ["", "practice.js"]) => {
            Ok(Response::from_string(include_str!("../web/practice.js"))
                .with_header(header("Content-Type", "text/javascript; charset=utf-8"))
                .boxed())
        }
        (Method::Get, ["", "theme.js"]) => {
            Ok(Response::from_string(include_str!("../web/theme.js"))
                .with_header(header("Content-Type", "text/javascript; charset=utf-8"))
                .boxed())
        }
        (Method::Get, ["", ""]) => {
            let last: Option<i64> = db
                .query_row(
                    "SELECT profile_id FROM last_profile WHERE slot = 1",
                    [],
                    |row| row.get(0),
                )
                .optional()?;
            Ok(match last {
                Some(id) => redirect(&format!("/profiles/{id}")),
                None => profiles(db, "")?,
            })
        }
        (Method::Get, ["", "profiles"]) => profiles(db, ""),
        (Method::Post, ["", "profiles"]) => {
            let form = read_form(request)?;
            let name = form
                .iter()
                .find(|(key, _)| key == "name")
                .map(|(_, value)| value.trim())
                .unwrap_or_default();
            if name.is_empty() || name.chars().count() > 60 {
                return profiles(
                    db,
                    "<p class='notice'>Enter a name between 1 and 60 characters.</p>",
                );
            }
            let requested = field(&form, "goal");
            let goal = match (graph::Goal::parse(requested), requested.is_empty()) {
                (Some(goal), _) => goal,
                (None, true) => graph::Goal::default(),
                (None, false) => {
                    return profiles(db, "<p class='notice'>Choose a learning goal.</p>")
                }
            };
            let tx = db.unchecked_transaction()?;
            tx.execute("INSERT INTO profiles(name) VALUES (?1)", [name])?;
            let id = tx.last_insert_rowid();
            profile::save_goal(&tx, id, goal)?;
            tx.commit()?;
            Ok(redirect(&format!("/profiles/{id}")))
        }
        (method, ["", "profiles", profile, rest @ ..]) => {
            let method = method.clone();
            let Some((id, name)) = find_profile(db, profile)? else {
                return Ok(not_found());
            };
            match (method, rest) {
                (Method::Get, []) => {
                    db.execute(
                        "INSERT INTO last_profile VALUES (1, ?1)
                                ON CONFLICT(slot) DO UPDATE SET profile_id = excluded.profile_id",
                        [id],
                    )?;
                    roadmap(db, id, &name)
                }
                (Method::Get, ["gaps"]) => profile::gaps(db, id),
                (Method::Get, ["reference"]) => resources::index(id),
                (Method::Post, ["gaps"]) => profile::save(db, id, &read_form(request)?),
                (Method::Post, ["gaps", "edit"]) => profile::edit(db, id, &read_form(request)?),
                (Method::Get, ["optional"]) => extra::index(db, id, "", course::Level::Basic, ""),
                (Method::Post, ["optional"]) => extra::generate(db, id, &read_form(request)?),
                (method @ (Method::Get | Method::Post), ["optional", packet]) => {
                    let Ok(packet) = packet.parse() else {
                        return Ok(not_found());
                    };
                    if method == Method::Get {
                        extra::preview(db, id, packet)
                    } else {
                        extra::save(db, id, packet)
                    }
                }
                (method @ (Method::Get | Method::Post), ["placement", skill]) => {
                    let Ok(skill) = skill.parse() else {
                        return Ok(not_found());
                    };
                    let form = if method == Method::Post {
                        Some(read_form(request)?)
                    } else {
                        None
                    };
                    profile::placement(db, id, skill, form.as_deref())
                }
                (Method::Get, ["lessons", lesson]) => {
                    with_lesson(db, id, lesson, |lesson, material| {
                        db.execute(
                            "INSERT INTO lesson_visits VALUES (?1,?2)
                            ON CONFLICT(profile_id) DO UPDATE SET lesson=excluded.lesson",
                            params![id, lesson.slug],
                        )?;
                        practice(db, id, lesson, &material, question, recheck_unavailable)
                    })
                }
                (Method::Post, ["lessons", slug]) => with_lesson(db, id, slug, |_, material| {
                    submit_answer(db, id, slug, &material, request)
                }),
                (Method::Post, ["lessons", slug, "tutor-mode"]) => {
                    with_lesson(db, id, slug, |_, _| {
                        let form = read_form(request)?;
                        if provider::configured() {
                            let offline = match field(&form, "mode") {
                                "offline" => Some(true),
                                "online" => Some(false),
                                _ => None,
                            };
                            if let Some(offline) = offline {
                                db.execute(
                                    "INSERT INTO tutor_preferences VALUES (?1, ?2)
                                 ON CONFLICT(profile_id) DO UPDATE SET offline = excluded.offline",
                                    params![id, offline],
                                )?;
                            }
                        }
                        let question = number(&form, "question").unwrap_or(0);
                        Ok(redirect(&format!(
                            "/profiles/{id}/lessons/{slug}?question={question}#practice"
                        )))
                    })
                }
                (Method::Post, ["lessons", slug, "restart"]) => {
                    with_lesson(db, id, slug, |_, _| {
                        let form = read_form(request)?;
                        let previous = attempts(db, id, slug)?;
                        if let Some(passed) = previous.iter().find(|attempt| attempt.passed) {
                            if field(&form, "round") == passed.round {
                                db.execute(
                                "INSERT INTO lesson_restarts VALUES (?1, ?2, max(date('now', 'localtime'), ?3) || '~')
                                 ON CONFLICT(profile_id, lesson) DO UPDATE SET round = excluded.round",
                                params![id, slug, passed.round],
                            )?;
                            }
                        }
                        Ok(redirect(&format!("/profiles/{id}/lessons/{slug}#practice")))
                    })
                }
                (Method::Post, ["lessons", slug, "recheck"]) => {
                    with_lesson(db, id, slug, |_, material| {
                        recheck_answer(db, id, slug, &material, request)
                    })
                }
                (Method::Post, ["lessons", slug, "ask"]) => {
                    with_lesson(db, id, slug, |lesson, material| {
                        follow_up::ask(db, id, lesson, &material, &read_form(request)?)
                    })
                }
                _ => Ok(not_found()),
            }
        }
        _ => Ok(not_found()),
    }
}

fn with_lesson(
    db: &Connection,
    id: i64,
    slug: &str,
    run: impl FnOnce(&Lesson<'_>, Material<'_>) -> Result<ResponseBox>,
) -> Result<ResponseBox> {
    if let Some((lesson, material)) = LESSONS
        .iter()
        .find(|lesson| lesson.slug == slug)
        .zip(material(slug))
    {
        run(lesson, material)
    } else if let Some((lesson, material)) = course::prepared(slug) {
        run(&lesson, material)
    } else {
        extra::with_lesson(db, id, slug, run)
    }
}

fn find_profile(db: &Connection, profile: &str) -> Result<Option<(i64, String)>> {
    let Ok(id) = profile.parse::<i64>() else {
        return Ok(None);
    };
    Ok(db
        .query_row("SELECT id, name FROM profiles WHERE id = ?1", [id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?)
}

fn profiles(db: &Connection, feedback: &str) -> Result<ResponseBox> {
    let mut query = db.prepare("SELECT id, name FROM profiles ORDER BY id")?;
    let rows = query.query_map([], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut links = String::new();
    for row in rows {
        let (id, name) = row?;
        links.push_str(&format!(
            "<li><a href='/profiles/{id}'>{}</a></li>",
            escape(&name)
        ));
    }
    let existing = if links.is_empty() {
        String::new()
    } else {
        format!("<h2>Local profiles</h2><ul class='profiles'>{links}</ul>")
    };
    Ok(page(
        200,
        "Choose a profile",
        format!(
            "<div class='welcome'><section class='intro'><p class='eyebrow'>{} → Rust</p>
         <h1>Learn Rust one session at a time.</h1>
         <p>Choose a goal, see which skills you need, and pick up where you left off.</p></section>
         <section class='panel narrow'>{existing}<h2>Start a profile</h2>{feedback}
         <form method='post' action='/profiles'><label for='name'>Display name</label>
         <input id='name' name='name' maxlength='60' required autocomplete='nickname'>
         {}<button>Open roadmap</button></form></section></div>",
            profile::HOME_STACK,
            profile::goal_field(graph::Goal::default())
        ),
    ))
}

struct Attempt {
    selected: Option<u8>,
    written: Option<String>,
    feedback: Option<String>,
    passed: bool,
    round: String,
}

impl Attempt {
    fn read(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            selected: row.get(0)?,
            written: row.get(1)?,
            feedback: row.get(2)?,
            passed: row.get(3)?,
            round: row.get(4)?,
        })
    }

    fn answer_text<'a>(&'a self, question: &'a Question<'_>) -> &'a str {
        self.selected
            .and_then(|selected| question.options.get(usize::from(selected)).copied())
            .or(self.written.as_deref())
            .unwrap_or_default()
    }
}

fn last_question(attempts: &[Attempt], total: usize) -> usize {
    let count = attempts.len();
    if count >= total || attempts.iter().any(|attempt| attempt.passed) {
        count.saturating_sub(1).min(total.saturating_sub(1))
    } else {
        count
    }
}

fn attempts(db: &Connection, id: i64, lesson: &str) -> Result<Vec<Attempt>> {
    let mut query = db.prepare(
        "WITH last_round AS (
             SELECT round, COUNT(*) AS questions, MAX(passed) AS passed, MAX(graded_on) AS last_grade
             FROM lesson_attempts WHERE profile_id = ?1 AND lesson = ?2
               AND round >= COALESCE((SELECT round FROM lesson_restarts
                                      WHERE profile_id = ?1 AND lesson = ?2), '')
             GROUP BY round
             ORDER BY round DESC LIMIT 1
         )
         SELECT selected, written, feedback, lesson_attempts.passed, round
         FROM lesson_attempts JOIN last_round USING (round)
         WHERE profile_id = ?1 AND lesson = ?2
           AND (last_round.passed = 1 OR questions < 4 OR last_grade = date('now', 'localtime'))
         ORDER BY question",
    )?;
    let rows = query.query_map(params![id, lesson], Attempt::read)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn attempt_in_round(
    db: &Connection,
    id: i64,
    lesson: &str,
    round: &str,
    question: usize,
) -> Result<Option<Attempt>> {
    Ok(db
        .query_row(
            "SELECT selected, written, feedback, passed, round FROM lesson_attempts
         WHERE profile_id=?1 AND lesson=?2 AND round=?3 AND question=?4",
            params![id, lesson, round, question as u8],
            Attempt::read,
        )
        .optional()?)
}

fn round(db: &Connection, id: i64, lesson: &str, previous: &[Attempt]) -> Result<String> {
    match previous.first() {
        Some(attempt) => Ok(attempt.round.clone()),
        None => Ok(db.query_row(
            "WITH checkpoint AS (
                SELECT COALESCE((SELECT round FROM lesson_restarts
                                 WHERE profile_id = ?1 AND lesson = ?2), '') AS restart_round,
                       COALESCE((SELECT max(round) FROM lesson_attempts
                                 WHERE profile_id = ?1 AND lesson = ?2), '') AS last_attempt
             )
             SELECT COALESCE(
                 (SELECT max(round) FROM tutor_fallbacks
                  WHERE profile_id = ?1 AND lesson = ?2 AND question = 0
                    AND round >= checkpoint.restart_round AND round > checkpoint.last_attempt),
                 max(date('now', 'localtime'), checkpoint.restart_round)
             ) FROM checkpoint",
            params![id, lesson],
            |row| row.get(0),
        )?),
    }
}

fn lesson_completed(db: &Connection, id: i64, slug: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM lesson_attempts
         WHERE profile_id = ?1 AND lesson = ?2 AND passed = 1)",
        params![id, slug],
        |row| row.get(0),
    )?)
}

fn fallback(
    db: &Connection,
    id: i64,
    slug: &str,
    round: &str,
    index: usize,
) -> Result<Option<String>> {
    Ok(db.query_row(
        "SELECT written FROM tutor_fallbacks WHERE profile_id = ?1 AND lesson = ?2 AND round = ?3 AND question = ?4",
        params![id, slug, round, index as u8], |row| row.get(0),
    ).optional()?)
}

fn tutor_online(db: &Connection, profile: i64) -> Result<bool> {
    let offline: Option<bool> = db
        .query_row(
            "SELECT offline FROM tutor_preferences WHERE profile_id = ?1",
            [profile],
            |row| row.get(0),
        )
        .optional()?;
    Ok(provider::configured() && !offline.unwrap_or(false))
}

#[derive(Deserialize)]
struct Verdict {
    passed: bool,
    feedback: String,
}

fn grade_answer(question: &Question, written: &str) -> Option<Verdict> {
    provider::reply(
        &PracticeRubric::Browser.instructions(),
        json!({
            "response_format": "graded answer",
            "code": question.code,
            "question": question.prompt,
            "expected_answer": question.options[question.correct],
            "explanation": question.explanation,
            "learner_answer": written,
            "home_stack": profile::HOME_STACK
        }),
    )
    .and_then(|reply| serde_json::from_str::<Verdict>(&reply).ok())
    .filter(|verdict| !verdict.feedback.trim().is_empty())
}

fn recheck_answer(
    db: &Connection,
    id: i64,
    slug: &str,
    material: &Material,
    request: &mut Request,
) -> Result<ResponseBox> {
    let form = read_form(request)?;
    let index = number(&form, "question").unwrap_or(0);
    let path = format!("/profiles/{id}/lessons/{slug}?question={index}");
    let previous = attempts(db, id, slug)?;
    if let Some((answer, question)) = previous.get(index).zip(material.questions.get(index)) {
        if tutor_online(db, id)?
            && !answer.passed
            && answer.selected.is_none()
            && field(&form, "round") == answer.round
        {
            if let Some(written) = &answer.written {
                let Some(verdict) = grade_answer(question, written) else {
                    return Ok(redirect(&format!("{path}&recheck=unavailable#practice")));
                };
                db.execute(
                    "UPDATE lesson_attempts SET passed = ?1, feedback = ?2
                            WHERE profile_id = ?3 AND lesson = ?4 AND round = ?5 AND question = ?6",
                    params![
                        verdict.passed,
                        verdict.feedback,
                        id,
                        slug,
                        answer.round,
                        index as u8
                    ],
                )?;
            }
        }
    }
    Ok(redirect(&format!("{path}#practice")))
}

fn submit_answer(
    db: &Connection,
    id: i64,
    slug: &str,
    material: &Material,
    request: &mut Request,
) -> Result<ResponseBox> {
    let path = format!("/profiles/{id}/lessons/{slug}");
    let form = read_form(request)?;
    let previous = attempts(db, id, slug)?;
    let index = previous.len();
    let round = round(db, id, slug, &previous)?;
    let Some(question) = material.questions.get(index) else {
        return Ok(redirect(&path));
    };
    if previous.iter().any(|attempt| attempt.passed)
        || number(&form, "question") != Some(index)
        || field(&form, "round") != round
    {
        return Ok(redirect(&path));
    }

    let written = field(&form, "written").trim();
    let saved_fallback = fallback(db, id, slug, &round, index)?;
    let online = tutor_online(db, id)? && saved_fallback.is_none();
    let (selected, written, reply, passed) = if let Some(answer @ 0..=2) = number(&form, "answer") {
        if online {
            return Ok(redirect(&format!("{path}?question={index}#practice")));
        }
        (
            Some(answer as u8),
            saved_fallback,
            None,
            answer == question.correct,
        )
    } else if !written.is_empty() && written.chars().count() <= 600 {
        let verdict = online.then(|| grade_answer(question, written)).flatten();
        let Some(verdict) = verdict else {
            db.execute(
                "INSERT OR IGNORE INTO tutor_fallbacks VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, slug, index as u8, round, written],
            )?;
            return Ok(redirect(&format!("{path}?question={index}#practice")));
        };
        (
            None,
            Some(written.to_owned()),
            Some(verdict.feedback),
            verdict.passed,
        )
    } else {
        return Ok(redirect(&path));
    };
    db.execute(
        "INSERT INTO lesson_attempts
                (profile_id, lesson, question, selected, written, feedback, passed, round)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            slug,
            index as u8,
            selected,
            written,
            reply,
            passed,
            round
        ],
    )?;
    Ok(redirect(&format!("{path}?question={index}#practice")))
}

fn roadmap(db: &Connection, id: i64, name: &str) -> Result<ResponseBox> {
    let graph = graph::Graph::load()?;
    let goal = profile::learning_goal(db, id)?;
    let required = graph.required(goal);
    let states = profile::skills(db, id)?;
    let mut progress = Vec::new();
    for lesson in &LESSONS {
        progress.push((
            lesson.slug,
            attempts(db, id, lesson.slug)?,
            lesson_completed(db, id, lesson.slug)?,
        ));
    }
    let available = |skill| -> bool {
        if let Some(slug) = graph::lesson_slug(skill) {
            progress
                .iter()
                .any(|(entry, _, done)| *entry == slug && *done)
        } else {
            states.get(&skill).is_some_and(|state| state.carry)
        }
    };
    let visible = |slug| {
        graph::lesson_skill(slug).is_some_and(|skill| {
            required.contains(&skill) && states.get(&skill).is_none_or(|state| state.edit != -1)
        })
    };
    let missing_transfer = graph::TRANSFERABLE.into_iter().any(|skill| {
        required.contains(&skill)
            && states.get(&skill).is_none_or(|state| state.edit != -1)
            && !available(skill)
    });
    let last: Option<String> = db
        .query_row(
            "SELECT lesson FROM lesson_visits WHERE profile_id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    let resumable = progress.iter().find(|(slug, answers, completed)| {
        visible(slug)
            && !completed
            && !answers.is_empty()
            && answers.len() < 4
            && last.as_deref() == Some(*slug)
    });
    let recommendation = resumable
        .or_else(|| {
            progress.iter().find(|(slug, answers, done)| {
                visible(slug)
                    && !done
                    && answers.len() < 4
                    && graph::lesson_skill(slug)
                        .is_some_and(|skill| graph.prerequisites(skill).into_iter().all(available))
            })
        })
        .or_else(|| {
            progress
                .iter()
                .find(|(slug, answers, completed)| visible(slug) && !completed && answers.len() < 4)
        });
    let lead = if let Some((slug, answers, _)) = recommendation {
        let lesson = LESSONS
            .iter()
            .find(|lesson| lesson.slug == *slug)
            .expect("known lesson");
        let action = if answers.is_empty() {
            "Start next lesson"
        } else {
            "Resume lesson"
        };
        format!("<section class='resume'><div><p class='eyebrow'>Recommended · {} · about {} min</p>
                 <h2>{}</h2><p>{}</p></div><a class='button' href='/profiles/{id}/lessons/{slug}'>{action} →</a></section>",
                lesson.level.label(), lesson.minutes, lesson.title, lesson.outcome)
    } else if progress
        .iter()
        .any(|(slug, _, done)| visible(slug) && !done)
    {
        "<section class='resume'><div><h2>Come back to finish your path</h2><p>You can review your earlier answers below.</p></div></section>".into()
    } else if missing_transfer {
        format!("<section class='resume'><div><h2>Review your remaining skill gaps</h2><p>Check or skip the transferable skills still on your path.</p></div>
                 <a class='button' href='/profiles/{id}/gaps#skill-gaps'>Review gaps</a></section>")
    } else if progress.iter().any(|(slug, _, _)| visible(slug)) {
        "<section class='resume'><div><h2>Path complete</h2><p>Revisit your answers or choose a new goal in your profile.</p></div></section>".into()
    } else {
        "<section class='resume'><div><h2>No lessons on this path</h2><p>Restore a skill in your profile to keep learning.</p></div></section>".into()
    };
    let mut cards = String::new();
    for group in ["Rust fundamentals", "Build the CLI", "Build the API"] {
        let lessons = LESSONS
            .iter()
            .filter(|lesson| lesson.group == group && visible(lesson.slug));
        if lessons.clone().next().is_none() {
            continue;
        }
        cards.push_str(&format!(
            "<section class='group'><h2>{group}</h2><div class='cards'>"
        ));
        for lesson in lessons {
            let (state, status) = match progress.iter().find(|(slug, _, _)| *slug == lesson.slug) {
                Some((_, _, true)) => ("Completed", "complete"),
                Some((_, answers, _)) if answers.is_empty() => ("Ready to try", ""),
                Some(_) => ("In progress", "current"),
                None => continue,
            };
            cards.push_str(&format!(
                "<a class='card {}' href='/profiles/{id}/lessons/{}'><div class='card-meta'>
                 <span class='status {status}'>{state}</span><span>{} · {} min</span></div><h3>{}</h3><p>{}</p></a>",
                if recommendation.is_some_and(|(slug, _, _)| *slug == lesson.slug) {
                    "active"
                } else {
                    ""
                },
                lesson.slug,
                lesson.level.label(),
                lesson.minutes,
                lesson.title,
                lesson.outcome
            ));
        }
        cards.push_str("</div></section>");
    }
    let mut additions = String::new();
    for skill in graph::TRANSFERABLE
        .into_iter()
        .chain(graph::optional_skills())
    {
        let state = states.get(&skill);
        let optional_lesson = graph::optional_slug(skill);
        let optional = optional_lesson.is_some();
        if state.is_some_and(|state| state.edit == -1)
            || (optional && !state.is_some_and(|state| state.edit == 1))
            || (!optional && !required.contains(&skill))
        {
            continue;
        }
        let status = if let Some(slug) = optional_lesson {
            if lesson_completed(db, id, slug)? {
                "Completed"
            } else {
                "Added skill"
            }
        } else if state.is_some_and(|s| s.carry) {
            "✓ Already known"
        } else {
            "Transferable gap"
        };
        let link = if let Some(slug) = optional_lesson {
            format!("/profiles/{id}/lessons/{slug}")
        } else if state.is_some_and(|s| s.level == 2) {
            format!("/profiles/{id}/placement/{skill}")
        } else {
            format!("/profiles/{id}/gaps")
        };
        let details = optional_lesson.and_then(course::prepared);
        let estimate = details.as_ref().map_or_else(String::new, |(lesson, _)| {
            format!(
                "<span>{} · {} min</span>",
                lesson.level.label(),
                lesson.minutes
            )
        });
        additions.push_str(&format!(
            "<a class='card' href='{link}'><div class='card-meta'><span class='status {}'>{status}</span>{estimate}</div><h3>{}</h3></a>",
            if matches!(status, "Completed" | "✓ Already known") { "complete" } else { "optional" },
            graph.name(skill)
        ));
    }
    additions.push_str(&extra::cards(db, id)?);
    if !additions.is_empty() {
        cards.push_str(&format!("<section class='group'><h2>Transferable and optional skills</h2><div class='cards'>{additions}</div></section>"));
    }
    let (completed_count, lesson_count) = progress
        .iter()
        .filter(|(slug, _, _)| visible(slug))
        .fold((0, 0), |(completed, total), (_, _, done)| {
            (completed + usize::from(*done), total + 1)
        });
    let path_progress = if lesson_count == 0 {
        String::new()
    } else {
        format!("<div class='path-progress'><span>Lesson progress</span>
                 <strong>{completed_count} of {lesson_count} complete</strong>
                 <progress aria-label='Lesson progress' max='{lesson_count}' value='{completed_count}'></progress></div>")
    };
    Ok(page(200, "Your roadmap", format!(
        "<nav class='profile' aria-label='Roadmap'><span>{}</span><a href='/profiles/{id}/gaps'>Profile and gaps</a><a href='/profiles/{id}/reference'>Rust reference</a><a href='/profiles/{id}/optional'>Optional practice</a><a href='/profiles'>Switch profile</a></nav>
         <section class='roadmap-hero'><div><p class='eyebrow'>{} → Rust</p><h1>{}</h1>
         <p>{}</p></div>{path_progress}</section>
         {lead}{cards}",
        escape(name), profile::HOME_STACK, goal.title(), goal.description()
    )))
}

fn practice(
    db: &Connection,
    id: i64,
    lesson: &Lesson,
    material: &Material,
    requested: Option<usize>,
    recheck_unavailable: bool,
) -> Result<ResponseBox> {
    let mut content = format!(
        "<a class='back' href='/profiles/{id}'>← Back to roadmap</a>
         <section class='intro narrow'><p class='eyebrow'>{} · {} · about {} min</p><h1>{}</h1><p>{}</p></section>",
        lesson.group, lesson.level.label(), lesson.minutes, escape(lesson.title), escape(lesson.outcome)
    );
    let previous = attempts(db, id, lesson.slug)?;
    let completed = previous.iter().any(|attempt| attempt.passed);
    let last_step = last_question(&previous, material.questions.len());
    let step = requested.unwrap_or(last_step).min(last_step);
    let practice_label = if completed {
        "Review practice"
    } else if previous.is_empty() {
        "Start practice"
    } else {
        "Resume practice"
    };
    content.push_str(&format!("<nav class='lesson-links narrow' aria-label='Lesson sections'>
        <a class='button' href='#practice'>{practice_label}</a>
        <a href='#tutor-follow-up'>Ask the tutor</a><a href='#lesson-reference'>References</a></nav>"));
    content.push_str("<div class='lesson-layout'><div class='lesson-reading'>");
    let graph = graph::Graph::load()?;
    let states = profile::skills(db, id)?;
    let mut prerequisites = Vec::new();
    if let Some(skill) = graph::lesson_skill(lesson.slug) {
        let skill_name = graph.name(skill);
        if skill_name != lesson.title {
            content.push_str(&format!(
                "<p class='narrow'><strong>Skill</strong> {}</p>",
                escape(skill_name)
            ));
        }
        for dependency in graph.prerequisites(skill) {
            let name = graph.name(dependency);
            if let Some(slug) =
                graph::lesson_slug(dependency).or_else(|| graph::optional_slug(dependency))
            {
                if !lesson_completed(db, id, slug)? {
                    prerequisites.push(format!(
                        "<a href='/profiles/{id}/lessons/{slug}'>{name}</a>"
                    ));
                }
            } else if !states.get(&dependency).is_some_and(|state| state.carry) {
                prerequisites.push(format!("<a href='/profiles/{id}/gaps'>{name}</a>"));
            }
        }
    }
    if !prerequisites.is_empty() {
        content.push_str(&format!(
            "<p class='notice narrow'>Suggested prerequisite: {}. You can continue here.</p>",
            prerequisites.join(" · ")
        ));
    }
    content.push_str(&format!(
        "<section class='panel narrow'><h2>How it works</h2>{}</section>",
        material.explanation
    ));
    if let Some(url) = resources::playground(lesson.slug) {
        content.push_str(&format!(
            "<div class='lesson-actions narrow'><a class='button secondary' href='{}' target='_blank' rel='noopener noreferrer'>Try in Rust Playground ↗</a>
             <p>Opens the prepared example in a new tab. Your progress stays here.</p></div>", escape(&url)
        ));
    }
    let path = format!("/profiles/{id}/lessons/{}", lesson.slug);
    let question = &material.questions[step];
    let answered = previous.get(step);
    let online = tutor_online(db, id)?;
    let round = round(db, id, lesson.slug, &previous)?;
    let saved_fallback = if answered.is_none() {
        fallback(db, id, lesson.slug, &round, step)?
    } else {
        None
    };
    let status = match (online, saved_fallback.is_some()) {
        (true, true) => "Offline fallback",
        (true, false) => "Tutor online",
        (false, _) => "Tutor offline",
    };
    content.push_str(&format!("</div><section id='practice' class='panel narrow anchor-panel'>
        <div class='practice-bar'><p class='eyebrow'>Practice · {} of {}</p><div class='tutor-mode'><span class='status current'>{status}</span>", step + 1, material.questions.len()));
    if provider::configured() {
        let (mode, action) = if online {
            ("offline", "Go offline")
        } else {
            ("online", "Go online")
        };
        content.push_str(&format!(
            "<form method='post' action='{path}/tutor-mode'><input type='hidden' name='question' value='{step}'>
             <input type='hidden' name='mode' value='{mode}'><button class='mode-toggle'>{action}</button></form>"
        ));
    }
    content.push_str("</div></div>");
    content.push_str(&format!(
        "<h2>Question {}</h2><pre><code>{}</code></pre><p class='prompt'>{}</p>",
        step + 1,
        escape(question.code),
        escape(question.prompt)
    ));
    if let Some(answer) = answered {
        let (class, result) = if answer.passed {
            ("correct", "Correct")
        } else {
            ("incorrect", "Incorrect")
        };
        content
            .push_str(&format!(
            "<div class='feedback {class}'><h3>{result}</h3><p><strong>Your answer</strong> {}</p>",
            escape(answer.answer_text(question))));
        if let Some(feedback) = &answer.feedback {
            content.push_str(&format!(
                "<div class='tutor-feedback'><h4>Tutor feedback</h4><p>{}</p></div>
                 <details class='answer-reference'><summary>Expected answer and explanation</summary>
                 <p>{}</p><p>{}</p></details>",
                escape(feedback), escape(question.options[question.correct]), escape(question.explanation)));
        } else {
            content.push_str(&format!(
                "<p><strong>Expected answer</strong> {}</p><p>{}</p>",
                escape(question.options[question.correct]),
                escape(question.explanation)
            ));
        }
        if answer.selected.is_some() {
            if let Some(written) = &answer.written {
                content.push_str(&format!(
                    "<p><strong>Earlier written answer</strong> {}</p>",
                    escape(written)
                ));
            }
        }
        content.push_str("</div>");
        if recheck_unavailable {
            content.push_str("<p class='notice'>The tutor could not recheck this answer. The saved grade is still shown.</p>");
        }
        if online && !answer.passed && answer.selected.is_none() {
            content.push_str(&format!("<form method='post' action='{path}/recheck' data-tutor-request>
                <input type='hidden' name='question' value='{step}'><input type='hidden' name='round' value='{round}'>
                {}</form>", tutor_button("Ask tutor to recheck", "mode-toggle")));
        }
        if answer.passed {
            content.push_str(
                "<p><strong>Lesson complete.</strong> You can review your submitted answers.</p>",
            );
        } else if step + 1 == material.questions.len() {
            if online && answer.feedback.is_some() {
                content.push_str("<p><a href='#tutor-follow-up'>Work through this with the tutor</a>, or return tomorrow for a fresh set of attempts.</p>");
            } else {
                content.push_str(&format!("<p><strong>Try again tomorrow.</strong> Read the <a href='{}'>lesson reference</a> before returning.</p>", material.reading));
            }
        }
    } else {
        if step == 3 {
            content.push_str(&format!("<p class='notice'>{}</p>", material.walkthrough));
        }
        let live_check = online && saved_fallback.is_none();
        let tutor_request = if live_check {
            " data-tutor-request"
        } else {
            ""
        };
        content.push_str(&format!("<form method='post' action='{path}'{tutor_request}><input type='hidden' name='question' value='{step}'>
            <input type='hidden' name='round' value='{round}'>"));
        if live_check {
            content.push_str("<label for='written'>Your answer · Tutor check</label>
                <textarea id='written' name='written' rows='4' maxlength='600' required></textarea>");
        } else {
            if let Some(written) = saved_fallback {
                content.push_str(&format!("<div class='notice'><p>The tutor could not grade your answer. It is saved. Choose an answer below to continue offline.</p><p>{}</p></div>", escape(&written)));
            }
            content.push_str("<fieldset><legend>Choose one answer · Offline check</legend>");
            for (number, option) in question.options.iter().enumerate() {
                content.push_str(&format!("<label class='choice'><input type='radio' name='answer' value='{number}' required>{}</label>", escape(option)));
            }
            content.push_str("</fieldset>");
        }
        if live_check {
            content.push_str(&tutor_button("Check answer", ""));
        } else {
            content.push_str("<button>Check answer</button>");
        }
        content.push_str("</form>");
    }
    content.push_str("<nav class='question-nav' aria-label='Question navigation'>");
    if let Some(back) = step.checked_sub(1) {
        content.push_str(&format!(
            "<a href='{path}?question={back}#practice'>← Previous question</a>"
        ));
    }
    if step < last_step {
        content.push_str(&format!(
            "<a class='button' href='{path}?question={}#practice'>Next question →</a>",
            step + 1
        ));
    }
    if completed {
        content.push_str(&format!(
            "<a class='button' href='/profiles/{id}'>Continue to roadmap →</a>
             <form method='post' action='{path}/restart'><input type='hidden' name='round' value='{round}'>
             <button class='mode-toggle'>Restart questions</button></form>"
        ));
    }
    content.push_str("</nav>");
    content.push_str("</section></div><div class='lesson-support'>");
    content.push_str(&follow_up::panel(db, id, lesson.slug, step, &round)?);
    if let Some((subject, slugs)) = course::depth::TRACKS
        .iter()
        .find(|(_, slugs)| slugs.contains(&lesson.slug) && slugs.len() == 3)
    {
        content.push_str(&format!("<p class='narrow'><a href='/profiles/{id}/optional#subject-{}'>Explore more lessons on {subject}</a></p>", slugs[0]));
    }
    content.push_str(&resources::panel(id, lesson.slug, material.reading));
    content.push_str("</div>");
    Ok(page(200, lesson.title, content))
}

fn tutor_button(label: &str, class: &str) -> String {
    format!("<button type='submit' class='tutor-submit {class}'><span class='tutor-spinner' aria-hidden='true'></span>
         <span data-tutor-label>{label}</span></button><span class='sr-only' role='status' data-tutor-status></span>")
}

#[derive(Debug)]
struct FormTooLarge;

impl std::fmt::Display for FormTooLarge {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("form exceeds the request size limit")
    }
}

impl Error for FormTooLarge {}

fn read_form(request: &mut Request) -> Result<Vec<(String, String)>> {
    const MAX_FORM_BYTES: usize = 16 * 1024;
    let mut body = Vec::new();
    request
        .as_reader()
        .take((MAX_FORM_BYTES + 1) as u64)
        .read_to_end(&mut body)?;
    if body.len() > MAX_FORM_BYTES {
        return Err(FormTooLarge.into());
    }
    Ok(url::form_urlencoded::parse(&body).into_owned().collect())
}

fn number(form: &[(String, String)], field: &str) -> Option<usize> {
    self::field(form, field).parse().ok()
}

fn field<'a>(form: &'a [(String, String)], name: &str) -> &'a str {
    form.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
        .unwrap_or_default()
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name, value).expect("valid response header")
}

fn redirect(path: &str) -> ResponseBox {
    Response::empty(303)
        .with_header(header("Location", path))
        .boxed()
}

fn not_found() -> ResponseBox {
    page(
        404,
        "Page unavailable",
        "<h1>Page unavailable</h1><a href='/'>Back to roadmap</a>".into(),
    )
}

fn page(status: u16, title: &str, content: String) -> ResponseBox {
    Response::from_string(format!(
        "<!doctype html><html lang='en'><head><meta charset='utf-8'>
         <meta name='viewport' content='width=device-width, initial-scale=1'>
         <title>{} · Rust Roadmap</title><script src='/theme.js'></script>
         <link rel='stylesheet' href='/style.css'><script src='/practice.js' defer></script></head><body>
         <header><div class='shell app-header'><a class='brand' href='/'><span class='brand-mark' aria-hidden='true'>R</span>Rust Roadmap</a>
         <label class='theme-field' data-theme-field hidden>Theme<select><option value='system'>System</option><option value='light'>Light</option><option value='dark'>Dark</option></select></label></div></header>
         <main class='shell'>{content}</main></body></html>",
        escape(title)
    ))
    .with_status_code(status)
    .with_header(header("Content-Type", "text/html; charset=utf-8"))
    .with_header(header("Cache-Control", "no-store"))
    .boxed()
}
