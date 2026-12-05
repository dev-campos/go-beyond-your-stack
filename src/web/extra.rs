use super::course::{Lesson, Material, Question};
use super::{escape, field, page, profile, provider, redirect, tutor_button, tutor_online, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tiny_http::ResponseBox;

#[derive(Deserialize, Serialize)]
struct Packet {
    title: String,
    objective: String,
    explanation: String,
    setup: String,
    exercise: String,
    questions: [Check; 4],
}

#[derive(Deserialize, Serialize)]
struct Check {
    code: String,
    prompt: String,
    options: [String; 3],
    correct: usize,
    explanation: String,
}

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS optional_packets (
        id INTEGER PRIMARY KEY, profile_id INTEGER NOT NULL REFERENCES profiles(id),
        packet TEXT NOT NULL, saved INTEGER NOT NULL DEFAULT 0
    );",
    )?;
    Ok(())
}

fn validated(packet: &Packet) -> bool {
    let text = |value: &str, limit| !value.trim().is_empty() && value.chars().count() <= limit;
    text(&packet.title, 100)
        && text(&packet.objective, 280)
        && text(&packet.explanation, 2600)
        && text(&packet.setup, 1800)
        && text(&packet.exercise, 1200)
        && packet.questions.iter().enumerate().all(|(index, q)| {
            q.correct < 3
                && text(&q.code, 1000)
                && text(&q.prompt, 400)
                && text(&q.explanation, 800)
                && q.options.iter().all(|option| text(option, 280))
                && q.options[0] != q.options[1]
                && q.options[0] != q.options[2]
                && q.options[1] != q.options[2]
                && packet.questions[..index]
                    .iter()
                    .all(|previous| previous.prompt != q.prompt || previous.code != q.code)
        })
}

pub fn index(db: &Connection, id: i64, topic: &str, feedback: &str) -> Result<ResponseBox> {
    let mut cargo = String::new();
    for slug in ["cargo-targets", "cargo-workspaces"] {
        if let Some((lesson, _)) = super::course::prepared(slug) {
            let status = if super::lesson_completed(db, id, slug)? {
                "Completed"
            } else {
                "Ready to try"
            };
            cargo.push_str(&format!(
                "<a class='card' href='/profiles/{id}/lessons/{slug}'><div class='card-meta'>
                 <span>{status}</span><span>{} min</span></div><h3>{}</h3><p>{}</p></a>",
                lesson.minutes, lesson.title, lesson.outcome
            ));
        }
    }
    let mut content = format!(
        "{}<section class='intro narrow'><h1>Optional practice</h1>
        <p>Explore a topic alongside the Rust to-do API path.</p></section>
        <section class='group narrow'><h2>Go deeper with Cargo</h2><div class='cards'>{cargo}</div></section>
        <section class='panel narrow'><h2>Prepared lessons</h2>
        <p>Add an offline lesson on iterators, enums, modules, Git, or Postman.</p>
        <a href='/profiles/{id}/gaps#skill-gaps'>Browse prepared skills</a></section>
        <section class='panel narrow'><h2>Generate a lesson</h2>",
        profile::goal(id)
    );
    if !feedback.is_empty() {
        content.push_str(&format!("<p class='notice'>{}</p>", escape(feedback)));
    }
    if tutor_online(db, id)? {
        content.push_str(&format!("<form method='post' data-tutor-request>
            <label for='topic'>Rust topic</label><input id='topic' name='topic' value='{}' maxlength='100' required>
            {}</form>", escape(topic), tutor_button("Generate lesson", "")));
    } else {
        content.push_str("<p>Switch the tutor online from any lesson to generate a packet.</p>");
    }
    content.push_str("</section>");
    Ok(page(200, "Optional practice", content))
}

pub fn generate(db: &Connection, id: i64, form: &[(String, String)]) -> Result<ResponseBox> {
    let topic = field(form, "topic").trim();
    if topic.is_empty() || topic.chars().count() > 100 || !tutor_online(db, id)? {
        return index(
            db,
            id,
            topic,
            "Enter a Rust topic while the tutor is online.",
        );
    }
    let goal = "Learn Rust through a to-do API";
    let packet = provider::reply(
        include_str!("../../tutor/generate.md"),
        json!({
            "response_format": "lesson packet", "topic": topic, "learner_goal": goal,
            "home_stack": profile::home_stack(db, id)?
        }),
    )
    .and_then(|reply| serde_json::from_str::<Packet>(&reply).ok())
    .filter(validated);
    let Some(packet) = packet else {
        return index(
            db,
            id,
            topic,
            "The tutor could not prepare this lesson. Retry the topic or choose a prepared skill.",
        );
    };
    db.execute(
        "INSERT INTO optional_packets(profile_id,packet) VALUES (?1,?2)",
        params![id, serde_json::to_string(&packet)?],
    )?;
    Ok(redirect(&format!(
        "/profiles/{id}/optional/{}",
        db.last_insert_rowid()
    )))
}

fn get(db: &Connection, id: i64, packet_id: i64, saved: bool) -> Result<Option<Packet>> {
    let packet: Option<String> = db
        .query_row(
            "SELECT packet FROM optional_packets WHERE id=?1 AND profile_id=?2 AND saved=?3",
            params![packet_id, id, saved],
            |row| row.get(0),
        )
        .optional()?;
    Ok(packet
        .map(|data| serde_json::from_str(&data))
        .transpose()?
        .filter(validated))
}

pub fn preview(db: &Connection, id: i64, packet_id: i64) -> Result<ResponseBox> {
    let Some(packet) = get(db, id, packet_id, false)? else {
        return Ok(super::not_found());
    };
    Ok(page(200, "Preview optional lesson", format!(
        "<a href='/profiles/{id}/optional'>← Optional practice</a><section class='intro narrow'>
        <h1>{}</h1><p>{}</p></section><section class='panel narrow'>{}
        <p>Includes four offline practice questions.</p><form method='post'><button>Save lesson</button></form></section>",
        escape(&packet.title), escape(&packet.objective), packet_html(&packet))))
}

pub fn save(db: &Connection, id: i64, packet_id: i64) -> Result<ResponseBox> {
    if get(db, id, packet_id, false)?.is_none() {
        return Ok(super::not_found());
    }
    db.execute(
        "UPDATE optional_packets SET saved=1 WHERE id=?1 AND profile_id=?2",
        params![packet_id, id],
    )?;
    Ok(redirect(&format!(
        "/profiles/{id}/lessons/custom-{packet_id}"
    )))
}

fn packet_html(packet: &Packet) -> String {
    let setup = if !packet.setup.contains('\n') && packet.setup.matches("\\n").count() > 1 {
        packet.setup.replace("\\n", "\n")
    } else {
        packet.setup.clone()
    };
    format!("<p class='packet-text'>{}</p><h3>Try it locally</h3><pre>{}</pre><p class='packet-text'>{}</p>",
        escape(&packet.explanation), escape(&setup), escape(&packet.exercise))
}

pub fn with_lesson(
    db: &Connection,
    id: i64,
    slug: &str,
    run: impl FnOnce(&Lesson<'_>, Material<'_>) -> Result<ResponseBox>,
) -> Result<ResponseBox> {
    let Some(packet_id) = slug
        .strip_prefix("custom-")
        .and_then(|value| value.parse::<i64>().ok())
    else {
        return Ok(super::not_found());
    };
    if slug != format!("custom-{packet_id}") {
        return Ok(super::not_found());
    }
    let Some(packet) = get(db, id, packet_id, true)? else {
        return Ok(super::not_found());
    };
    let lesson = Lesson {
        slug,
        title: &packet.title,
        outcome: &packet.objective,
        minutes: 20,
        group: "Optional practice",
    };
    let explanation = packet_html(&packet);
    let questions = packet.questions.each_ref().map(|question| Question {
        code: &question.code,
        prompt: &question.prompt,
        options: question.options.each_ref().map(String::as_str),
        correct: question.correct,
        explanation: &question.explanation,
    });
    run(&lesson, Material {
        explanation: &explanation, questions: &questions,
        reading: "https://doc.rust-lang.org/book/",
        walkthrough: "Revisit the explanation and trace the example one line at a time before trying again.",
    })
}

pub fn cards(db: &Connection, id: i64) -> Result<String> {
    let mut statement = db.prepare(
        "SELECT id,packet FROM optional_packets WHERE profile_id=?1 AND saved=1 ORDER BY id DESC",
    )?;
    let rows = statement.query_map([id], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut cards = String::new();
    for row in rows {
        let (packet_id, data) = row?;
        let packet: Packet = serde_json::from_str(&data)?;
        let slug = format!("custom-{packet_id}");
        let status = if super::lesson_completed(db, id, &slug)? {
            "Completed"
        } else if super::attempts(db, id, &slug)?.is_empty() {
            "20 min"
        } else {
            "In progress"
        };
        cards.push_str(&format!("<a class='card' href='/profiles/{id}/lessons/{slug}'><p class='card-meta'>{status}</p><h3>{}</h3><p>{}</p></a>",
            escape(&packet.title), escape(&packet.objective)));
    }
    Ok(cards)
}
