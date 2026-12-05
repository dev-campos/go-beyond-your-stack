use super::Result;
use rusqlite::{params, Connection, OptionalExtension};

pub const BUDGETS: [(u16, &str); 4] = [
    (15, "15 min"),
    (30, "30 min"),
    (60, "1 hour"),
    (120, "2 hours"),
];

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS session_budgets (
        profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
        minutes INTEGER NOT NULL CHECK(minutes IN (15, 30, 60, 120))
    );",
    )?;
    Ok(())
}

pub fn current(db: &Connection, id: i64) -> Result<u16> {
    Ok(db
        .query_row(
            "SELECT minutes FROM session_budgets WHERE profile_id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(15))
}

pub fn save(db: &Connection, id: i64, minutes: u16) -> Result<()> {
    if BUDGETS.iter().any(|(preset, _)| *preset == minutes) {
        db.execute(
            "INSERT INTO session_budgets VALUES (?1,?2) ON CONFLICT(profile_id)
            DO UPDATE SET minutes=excluded.minutes",
            params![id, minutes],
        )?;
    }
    Ok(())
}

pub fn controls(id: i64, chosen: u16) -> String {
    let mut html = format!(
        "<form class='budget-control' method='post' action='/profiles/{id}/session-budget'>
        <fieldset><legend>How much time do you have?</legend><div class='budget-options'>"
    );
    for (minutes, label) in BUDGETS {
        let selected = if minutes == chosen {
            " aria-pressed='true'"
        } else {
            " aria-pressed='false'"
        };
        html.push_str(&format!("<button class='mode-toggle' name='minutes' value='{minutes}'{selected}>{label}</button>"));
    }
    html.push_str("</div></fieldset></form>");
    html
}

pub struct Candidate<'a> {
    pub slug: &'a str,
    pub skill: u32,
    pub title: &'a str,
    pub minutes: u16,
    pub prerequisites: Vec<u32>,
}

pub fn plan(
    id: i64,
    budget: u16,
    first: Option<&str>,
    candidates: &[Candidate<'_>],
    available: impl Fn(u32) -> bool,
) -> String {
    let mut html = format!(
        "<section id='session-plan' class='panel'><h2>Plan this session</h2>{}",
        controls(id, budget)
    );
    let mut remaining = budget;
    let mut selected = Vec::new();
    let mut entries = String::new();
    if let Some(lesson) =
        first.and_then(|slug| candidates.iter().find(|candidate| candidate.slug == slug))
    {
        if lesson.minutes > budget {
            entries.push_str(&format!("<li><a href='/profiles/{id}/lessons/{}'>{}</a> · {budget} min practice. Work through the example and answer what fits. You can resume here next time.</li>",
                lesson.slug, lesson.title));
            remaining = 0;
        } else {
            selected.push(lesson.skill);
            remaining -= lesson.minutes;
            entries.push_str(&format!(
                "<li><a href='/profiles/{id}/lessons/{}'>{}</a> · about {} min</li>",
                lesson.slug, lesson.title, lesson.minutes
            ));
        }
    }
    while let Some(lesson) = candidates.iter().find(|lesson| {
        lesson.minutes <= remaining
            && !selected.contains(&lesson.skill)
            && lesson
                .prerequisites
                .iter()
                .all(|skill| available(*skill) || selected.contains(skill))
    }) {
        selected.push(lesson.skill);
        remaining -= lesson.minutes;
        entries.push_str(&format!(
            "<li><a href='/profiles/{id}/lessons/{}'>{}</a> · about {} min</li>",
            lesson.slug, lesson.title, lesson.minutes
        ));
    }
    if budget >= 60 && remaining >= 25 {
        if available(10009) || selected.contains(&10009) {
            entries.push_str("<li>Optional project block · about 25 min. Run the standalone to-do API and check both a valid and invalid request.</li>");
        } else {
            entries.push_str("<li>Optional coding block · about 25 min. In the standalone learner project, edit the starter program, define a task, or practice the concept you just studied.</li>");
        }
    }
    if entries.is_empty() {
        html.push_str(&format!("<p>No new lessons are queued. Review a completed lesson or <a href='/profiles/{id}/optional'>choose optional practice</a>.</p>"));
    } else {
        html.push_str(&format!("<ol class='session-steps'>{entries}</ol>"));
    }
    html.push_str("</section>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_fits_budget_and_schedules_only_ready_follow_ups() {
        let candidates = [
            Candidate {
                slug: "setup",
                skill: 1,
                title: "Setup",
                minutes: 10,
                prerequisites: vec![],
            },
            Candidate {
                slug: "blocked",
                skill: 2,
                title: "Blocked",
                minutes: 10,
                prerequisites: vec![9],
            },
            Candidate {
                slug: "bindings",
                skill: 3,
                title: "Bindings",
                minutes: 15,
                prerequisites: vec![1],
            },
            Candidate {
                slug: "ownership",
                skill: 4,
                title: "Ownership",
                minutes: 20,
                prerequisites: vec![3],
            },
        ];
        let short = plan(1, 15, Some("setup"), &candidates, |_| false);
        assert!(short.contains("/lessons/setup"));
        assert!(!short.contains("/lessons/bindings"));
        let medium = plan(1, 30, Some("setup"), &candidates, |_| false);
        assert!(medium.contains("/lessons/bindings"));
        assert!(!medium.contains("/lessons/blocked"));
        assert!(!medium.contains("/lessons/ownership"));
        let resume = plan(1, 15, Some("ownership"), &candidates, |_| false);
        assert!(resume.contains("15 min practice"));
        assert!(!resume.contains("/lessons/setup"));
    }
}
