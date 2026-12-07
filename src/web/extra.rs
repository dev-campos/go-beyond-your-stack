use super::course::{depth, Lesson, Level, Material, Question};
use super::{escape, field, page, profile, provider, redirect, tutor_button, tutor_online, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tiny_http::ResponseBox;

#[derive(Deserialize, Serialize)]
struct Packet {
    #[serde(default)]
    level: Level,
    #[serde(default = "default_minutes")]
    estimated_minutes: u16,
    title: String,
    objective: String,
    explanation: String,
    setup: String,
    exercise: String,
    questions: [Check; 4],
}

fn default_minutes() -> u16 {
    20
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
    packet.estimated_minutes > 0
        && text(&packet.title, 100)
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

fn prepared_cards(db: &Connection, id: i64, slugs: &[&str]) -> Result<String> {
    let mut cards = String::new();
    for &slug in slugs {
        let prepared = super::course::prepared(slug);
        if let Some(lesson) = prepared.as_ref().map(|(lesson, _)| lesson).or_else(|| {
            super::course::LESSONS
                .iter()
                .find(|lesson| lesson.slug == slug)
        }) {
            let status = if super::lesson_completed(db, id, slug)? {
                "Completed"
            } else if super::attempts(db, id, slug)?.is_empty() {
                "Ready to try"
            } else {
                "In progress"
            };
            cards.push_str(&format!(
                "<a class='card' href='/profiles/{id}/lessons/{slug}'><div class='card-meta'>
                 <span>{status}</span><span>{} · {} min</span></div><h3>{}</h3><p>{}</p></a>",
                lesson.level.label(),
                lesson.minutes,
                lesson.title,
                lesson.outcome
            ));
        }
    }
    Ok(cards)
}

pub fn index(
    db: &Connection,
    id: i64,
    topic: &str,
    level: Level,
    feedback: &str,
) -> Result<ResponseBox> {
    let mut content = format!(
        "{}<section class='intro narrow'><h1>Optional practice</h1>
        <p>Explore a topic alongside your current Rust goal.</p></section>
        <section class='panel narrow'><h2>Generate a lesson</h2>",
        profile::goal(id)
    );
    if !feedback.is_empty() {
        content.push_str(&format!("<p class='notice'>{}</p>", escape(feedback)));
    }
    if tutor_online(db, id)? {
        let mut levels = String::new();
        for choice in Level::ALL {
            let selected = if choice == level { " selected" } else { "" };
            levels.push_str(&format!(
                "<option value='{}'{selected}>{}</option>",
                choice.value(),
                choice.label()
            ));
        }
        content.push_str(&format!("<form method='post' data-tutor-request>
            <label for='topic'>Rust topic</label><input id='topic' name='topic' value='{}' maxlength='100' required>
            <label for='level'>Level</label><select id='level' name='level'>{levels}</select>
            {}</form>", escape(topic), tutor_button("Generate lesson", "")));
    } else {
        content.push_str("<p>Switch the tutor online from any lesson to generate a packet.</p>");
    }
    content.push_str(&format!("</section><section class='group'><h2>Lessons by subject</h2>
        <p>Add a skill to your roadmap from <a href='/profiles/{id}/gaps#optional-skills'>Profile and gaps</a>.</p>"));
    for (subject, slugs) in depth::TRACKS {
        let cards = prepared_cards(db, id, slugs)?;
        let anchor = slugs[0];
        content.push_str(&format!("<section class='group' id='subject-{anchor}'><h3>{subject}</h3><div class='cards'>{cards}</div></section>"));
    }
    content.push_str("</section>");
    Ok(page(200, "Optional practice", content))
}

pub fn generate(db: &Connection, id: i64, form: &[(String, String)]) -> Result<ResponseBox> {
    let topic = field(form, "topic").trim();
    let requested_level = field(form, "level");
    let level = Level::ALL
        .into_iter()
        .find(|level| level.value() == requested_level);
    if level.is_none() && !requested_level.is_empty() {
        return index(
            db,
            id,
            topic,
            Level::Basic,
            "Choose Basic, Advanced, or Expert.",
        );
    }
    let level = level.unwrap_or_default();
    if topic.is_empty() || topic.chars().count() > 100 || !tutor_online(db, id)? {
        return index(
            db,
            id,
            topic,
            level,
            "Enter a Rust topic while the tutor is online.",
        );
    }
    let goal = profile::learning_goal(db, id)?.title();
    let packet = provider::reply(
        include_str!("../../tutor/generate.md"),
        json!({
            "response_format": "lesson packet", "topic": topic, "level": level, "learner_goal": goal,
            "home_stack": profile::HOME_STACK
        }),
    )
    .and_then(|reply| {
        let json = reply.strip_prefix("```json").and_then(|body| body.strip_suffix("```")).unwrap_or(&reply);
        let mut data = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(json).ok()?;
        data.get("estimated_minutes")?;
        data.insert("level".into(), json!(level));
        serde_json::from_value::<Packet>(data.into()).ok()
    })
    .filter(validated);
    let Some(packet) = packet else {
        return index(
            db,
            id,
            topic,
            level,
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
        <p class='eyebrow'>{} · about {} min</p><h1>{}</h1><p>{}</p></section><section class='panel narrow'>{}
        <p>Includes four offline practice questions.</p><form method='post'><button>Save lesson</button></form></section>",
        packet.level.label(), packet.estimated_minutes, escape(&packet.title), escape(&packet.objective), packet_html(&packet))))
}

pub fn save(db: &Connection, id: i64, packet_id: i64) -> Result<ResponseBox> {
    if get(db, id, packet_id, false)?.is_some() {
        db.execute(
            "UPDATE optional_packets SET saved=1 WHERE id=?1 AND profile_id=?2",
            params![packet_id, id],
        )?;
    } else if get(db, id, packet_id, true)?.is_none() {
        return Ok(super::not_found());
    }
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
        level: packet.level,
        minutes: packet.estimated_minutes,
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
            "Ready to try"
        } else {
            "In progress"
        };
        cards.push_str(&format!(
            "<a class='card' href='/profiles/{id}/lessons/{slug}'><div class='card-meta'>
            <span>{status}</span><span>{} · {} min</span></div><h3>{}</h3><p>{}</p></a>",
            packet.level.label(),
            packet.estimated_minutes,
            escape(&packet.title),
            escape(&packet.objective)
        ));
    }
    Ok(cards)
}
