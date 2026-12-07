use super::course::{Lesson, Material};
use super::{
    attempt_in_round, attempts, escape, field, number, profile, provider, redirect, tutor_button,
    tutor_online, Result,
};
use rusqlite::{params, Connection};
use serde_json::json;
use tiny_http::ResponseBox;

struct Exchange {
    question: String,
    reply: Option<String>,
}

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS tutor_exchanges (
            id INTEGER PRIMARY KEY,
            profile_id INTEGER NOT NULL REFERENCES profiles(id),
            lesson TEXT NOT NULL,
            question TEXT NOT NULL,
            reply TEXT
        );",
    )?;
    Ok(())
}

fn history(db: &Connection, id: i64, slug: &str, limit: u32) -> Result<Vec<Exchange>> {
    let mut query = db.prepare(
        "SELECT question,reply FROM tutor_exchanges WHERE profile_id=?1 AND lesson=?2
         ORDER BY id DESC LIMIT ?3",
    )?;
    let entries = query.query_map(params![id, slug, limit], |row| {
        Ok(Exchange {
            question: row.get(0)?,
            reply: row.get(1)?,
        })
    })?;
    let mut exchanges = entries.collect::<rusqlite::Result<Vec<_>>>()?;
    exchanges.reverse();
    Ok(exchanges)
}

pub fn ask(
    db: &Connection,
    id: i64,
    lesson: &Lesson<'_>,
    material: &Material<'_>,
    form: &[(String, String)],
) -> Result<ResponseBox> {
    let slug = lesson.slug;
    let step = number(form, "question")
        .filter(|step| *step < material.questions.len())
        .unwrap_or(0);
    let path = format!("/profiles/{id}/lessons/{slug}?question={step}#tutor-follow-up");
    let question = field(form, "message").trim();
    if !tutor_online(db, id)? || question.is_empty() || question.chars().count() > 600 {
        return Ok(redirect(&path));
    }
    let opened_round = field(form, "round");
    let answer = if opened_round.is_empty() {
        attempts(db, id, slug)?.into_iter().nth(step)
    } else {
        attempt_in_round(db, id, slug, opened_round, step)?
    };
    let recent: Vec<_> = history(db, id, slug, 4)?
        .into_iter()
        .filter_map(|entry| {
            entry
                .reply
                .map(|reply| json!({"question": entry.question, "reply": reply}))
        })
        .collect();
    db.execute(
        "INSERT INTO tutor_exchanges(profile_id,lesson,question) VALUES (?1,?2,?3)",
        params![id, slug, question],
    )?;
    let exchange = db.last_insert_rowid();
    let exercise = &material.questions[step];
    let attempt = answer.as_ref().map(|attempt| {
        json!({
            "answer": attempt.answer_text(exercise),
            "passed": attempt.passed,
            "feedback": attempt.feedback.as_deref().unwrap_or(exercise.explanation)
        })
    });
    let reply = provider::reply(
        include_str!("../../tutor/follow-up.md"),
        json!({
            "lesson": lesson.title,
            "learning_objective": lesson.outcome,
            "home_stack": profile::HOME_STACK,
            "learner_goal": profile::learning_goal(db, id)?.title(),
            "lesson_minutes": lesson.minutes,
            "level": lesson.level,
            "exercise": {"code": exercise.code, "prompt": exercise.prompt, "attempt": attempt},
            "recent_exchanges": recent,
            "question": question
        }),
    )
    .filter(|reply| reply.chars().count() <= 6000);
    if let Some(reply) = reply {
        db.execute(
            "UPDATE tutor_exchanges SET reply=?1 WHERE id=?2",
            params![reply, exchange],
        )?;
    }
    Ok(redirect(&path))
}

pub fn panel(db: &Connection, id: i64, slug: &str, step: usize, round: &str) -> Result<String> {
    let mut content = String::from(
        "<section id='tutor-follow-up' class='panel narrow anchor-panel'><h2>Ask the tutor</h2>",
    );
    for entry in history(db, id, slug, 12)? {
        content.push_str(&format!(
            "<p><strong>You asked</strong> {}</p>",
            escape(&entry.question)
        ));
        if let Some(reply) = entry.reply {
            content.push_str(&format!("<p class='packet-text'>{}</p>", escape(&reply)));
        } else {
            content.push_str(
                "<p class='notice'>The tutor did not return a reply. Your question is saved.</p>",
            );
        }
    }
    if tutor_online(db, id)? {
        content.push_str(&format!("<form method='post' action='/profiles/{id}/lessons/{slug}/ask' data-tutor-request>
            <input type='hidden' name='question' value='{step}'><input type='hidden' name='round' value='{}'>
            <label for='message'>Ask for an example, plan your time, or paste a compiler error.</label>
            <p>Your message, recent replies, and this question's answer go to your tutor provider.</p>
            <textarea id='message' name='message' rows='3' required maxlength='600'></textarea>{}</form>",
            escape(round), tutor_button("Ask tutor", "")));
    } else {
        content.push_str("<p>Switch the tutor online to ask another question. Saved replies are available offline.</p>");
    }
    content.push_str("</section>");
    Ok(content)
}
