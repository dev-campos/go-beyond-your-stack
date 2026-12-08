use super::{escape, field, page, provider, redirect, tutor_button, tutor_online, Verdict};
use super::{
    graph::{optional_skills, optional_slug, Goal, Graph, TRANSFERABLE},
    Result,
};
use rusqlite::{params, Connection, OptionalExtension};
use rust_roadmap::PracticeRubric;
use serde_json::json;
use std::collections::BTreeMap;
use tiny_http::ResponseBox;

pub const HOME_STACK: &str = "TypeScript / Node.js";

#[derive(Default)]
pub struct SkillState {
    pub level: u8,
    pub edit: i8,
    pub placed: bool,
    pub carry: bool,
}

pub fn init(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS learner_details (
             profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
             stack TEXT NOT NULL, experience TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS learner_goals (
             profile_id INTEGER PRIMARY KEY REFERENCES profiles(id),
             target TEXT NOT NULL
         );
         CREATE TABLE IF NOT EXISTS learner_skills (
             profile_id INTEGER NOT NULL REFERENCES profiles(id),
             skill INTEGER NOT NULL,
             level INTEGER NOT NULL DEFAULT 0,
             edit INTEGER NOT NULL DEFAULT 0,
             placed INTEGER NOT NULL DEFAULT 0,
             carry INTEGER NOT NULL DEFAULT 0,
             PRIMARY KEY(profile_id, skill)
         );",
    )?;
    Ok(())
}

pub fn skills(db: &Connection, id: i64) -> Result<BTreeMap<u32, SkillState>> {
    let mut query = db.prepare(
        "SELECT skill, level, edit, placed, carry FROM learner_skills WHERE profile_id=?1",
    )?;
    let rows = query.query_map([id], |row| {
        Ok((
            row.get(0)?,
            SkillState {
                level: row.get(1)?,
                edit: row.get(2)?,
                placed: row.get(3)?,
                carry: row.get(4)?,
            },
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn learning_goal(db: &Connection, id: i64) -> Result<Goal> {
    let value: Option<String> = db
        .query_row(
            "SELECT target FROM learner_goals WHERE profile_id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(value.as_deref().and_then(Goal::parse).unwrap_or_default())
}

pub fn save_goal(db: &Connection, id: i64, goal: Goal) -> Result<()> {
    db.execute(
        "INSERT INTO learner_goals(profile_id,target) VALUES (?1,?2)
         ON CONFLICT(profile_id) DO UPDATE SET target=excluded.target",
        params![id, goal.value()],
    )?;
    Ok(())
}

pub fn goal_field(selected: Goal) -> String {
    let mut select =
        String::from("<label for='goal'>Learning goal</label><select id='goal' name='goal'>");
    for goal in Goal::ALL {
        let selected = if goal.value() == selected.value() {
            " selected"
        } else {
            ""
        };
        select.push_str(&format!(
            "<option value='{}'{selected}>{}</option>",
            goal.value(),
            goal.title()
        ));
    }
    select.push_str("</select>");
    select
}

fn added_skills(states: &BTreeMap<u32, SkillState>) -> impl Iterator<Item = u32> + '_ {
    optional_skills().filter(|skill| states.get(skill).is_some_and(|state| state.edit == 1))
}

pub fn save(db: &Connection, id: i64, form: &[(String, String)]) -> Result<ResponseBox> {
    let experience: String = field(form, "experience").trim().chars().take(280).collect();
    let tx = db.unchecked_transaction()?;
    if let Some(goal) = Goal::parse(field(form, "goal")) {
        save_goal(&tx, id, goal)?;
    }
    tx.execute(
        "INSERT INTO learner_details(profile_id,stack,experience) VALUES (?1,?2,?3)
         ON CONFLICT(profile_id) DO UPDATE SET experience=excluded.experience",
        params![id, HOME_STACK, experience],
    )?;
    let states = skills(&tx, id)?;
    for skill in TRANSFERABLE
        .into_iter()
        .chain(super::graph::CURRICULUM.map(|(skill, _)| skill))
        .chain(added_skills(&states))
    {
        if let Ok(level @ 0..=2) = field(form, &format!("level-{skill}")).parse::<u8>() {
            tx.execute(
                "INSERT INTO learner_skills(profile_id,skill,level) VALUES (?1,?2,?3)
                        ON CONFLICT(profile_id,skill) DO UPDATE SET level=excluded.level,
                          carry=CASE WHEN excluded.level=2 THEN carry ELSE 0 END,
                          placed=CASE WHEN excluded.level=2 THEN placed ELSE 0 END",
                params![id, skill, level],
            )?;
        }
    }
    tx.commit()?;
    Ok(redirect(&format!("/profiles/{id}/gaps")))
}

pub fn edit(db: &Connection, id: i64, form: &[(String, String)]) -> Result<ResponseBox> {
    let graph = Graph::load()?;
    if let Ok(skill) = field(form, "skill").parse::<u32>() {
        let required = graph.required(learning_goal(db, id)?).contains(&skill);
        let optional = optional_slug(skill).is_some();
        let edit = match (field(form, "edit"), required, optional) {
            ("remove", true, _) => Some(-1i8),
            ("restore", true, _) | ("remove", _, true) => Some(0),
            ("add", _, true) => Some(1),
            _ => None,
        };
        if let Some(edit) = edit {
            db.execute(
                "INSERT INTO learner_skills(profile_id,skill,edit) VALUES (?1,?2,?3)
                        ON CONFLICT(profile_id,skill) DO UPDATE SET edit=excluded.edit",
                params![id, skill, edit],
            )?;
        }
    }
    Ok(redirect(&format!("/profiles/{id}/gaps#skill-gaps")))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Roadmap,
    Profile,
    Practice,
    Reference,
}

impl Nav {
    pub fn render(self, id: i64) -> String {
        let mut html = String::from("<div class='profile-navigation'><nav class='profile' aria-label='Learning navigation'>");
        for (section, suffix, label) in [
            (Self::Roadmap, "", "Roadmap"),
            (Self::Profile, "/gaps", "Profile and gaps"),
            (Self::Practice, "/optional", "Optional practice"),
            (Self::Reference, "/reference", "Rust reference"),
        ] {
            let current = if section == self {
                " aria-current='location'"
            } else {
                ""
            };
            html.push_str(&format!(
                "<a href='/profiles/{id}{suffix}'{current}>{label}</a>"
            ));
        }
        html.push_str("</nav><a class='profile-switch' href='/profiles'>Switch profile</a></div>");
        html
    }
}

fn proficiency_fields(
    graph: &Graph,
    states: &BTreeMap<u32, SkillState>,
    skills: impl Iterator<Item = u32>,
) -> String {
    let mut levels = String::new();
    for skill in skills {
        let level = states.get(&skill).map_or(0, |state| state.level);
        levels.push_str(&format!(
            "<div><label for='level-{skill}'>{}</label><select id='level-{skill}' name='level-{skill}'>",
            graph.name(skill)
        ));
        for (value, label) in ["New to it", "Some experience", "Can do it independently"]
            .iter()
            .enumerate()
        {
            let selected = if value == usize::from(level) {
                " selected"
            } else {
                ""
            };
            levels.push_str(&format!(
                "<option value='{value}'{selected}>{label}</option>"
            ));
        }
        levels.push_str("</select></div>");
    }
    levels
}

pub fn gaps(db: &Connection, id: i64) -> Result<ResponseBox> {
    let graph = Graph::load()?;
    let selected = learning_goal(db, id)?;
    let states = skills(db, id)?;
    let required = graph.required(selected);
    let experience: String = db
        .query_row(
            "SELECT experience FROM learner_details WHERE profile_id=?1",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or_default();
    let required_levels = proficiency_fields(
        &graph,
        &states,
        TRANSFERABLE
            .into_iter()
            .chain(super::graph::CURRICULUM.map(|(skill, _)| skill))
            .filter(|skill| required.contains(skill)),
    );
    let added_levels = proficiency_fields(&graph, &states, added_skills(&states));
    let additions = if added_levels.is_empty() {
        String::new()
    } else {
        format!("<fieldset><legend>Added skills</legend><div class='skill-levels'>{added_levels}</div></fieldset>")
    };
    let mut gaps = String::new();
    let mut added = String::new();
    let mut optional_skills_list = String::new();
    for skill in required.iter().copied().chain(optional_skills()) {
        let state = states.get(&skill);
        let completed =
            match super::graph::lesson_slug(skill).or_else(|| super::graph::optional_slug(skill)) {
                Some(slug) => super::lesson_completed(db, id, slug)?,
                None => false,
            };
        let optional = optional_slug(skill).is_some();
        let edit = state.map_or(0, |state| state.edit);
        let (status, action, action_label) =
            match (optional, edit, completed, state.is_some_and(|s| s.carry)) {
                (true, 1, true, _) => ("Completed", "remove", "Remove"),
                (true, 1, false, _) => ("Added", "remove", "Remove"),
                (true, _, _, _) => ("Optional", "add", "Add skill"),
                (false, -1, _, _) => ("Skipped", "restore", "Restore skill"),
                (_, _, true, _) => ("Completed", "remove", "Remove from path"),
                (_, _, _, true) => ("Already known", "remove", "Remove from path"),
                _ => ("Gap", "remove", "Remove from path"),
            };
        let reason = if optional {
            "Additional practice.".to_owned()
        } else if selected.targets().contains(&skill) {
            "Milestone for your selected goal.".to_owned()
        } else {
            let dependents = required
                .iter()
                .filter(|id| graph.prerequisites(**id).contains(&skill))
                .map(|id| graph.name(*id))
                .collect::<Vec<_>>();
            format!("Helps prepare for {}.", escape(&dependents.join(", ")))
        };
        let placement = if state.is_some_and(|s| s.level == 2) && TRANSFERABLE.contains(&skill) {
            format!(" <a href='/profiles/{id}/placement/{skill}'>Check what I know</a>")
        } else {
            String::new()
        };
        let rows = match (optional, edit) {
            (true, 1) => &mut added,
            (true, _) => &mut optional_skills_list,
            _ => &mut gaps,
        };
        rows.push_str(&format!("<li class='gap-row'><div><strong>{}</strong> <span class='tag'>{status}</span>
            <p>{reason}{placement}</p></div><form method='post' action='/profiles/{id}/gaps/edit'>
            <input type='hidden' name='skill' value='{skill}'><input type='hidden' name='edit' value='{action}'>
            <button class='mode-toggle'>{action_label}</button></form></li>", graph.name(skill)));
    }
    let added_list = if added.is_empty() {
        String::new()
    } else {
        format!("<section class='gap-section'><h3>Added skills</h3><ul class='gap-list'>{added}</ul></section>")
    };
    Ok(page(200, "Profile and gaps", format!("{}<section class='intro'><h1>Profile and gaps</h1>
        <p>{}</p></section>
        <div class='paired-grid'><section class='panel'><h2>Your learning profile</h2><form method='post' data-refresh-goal>
        {}
        <p class='form-note'>Changing your goal saves your profile and refreshes its skills.</p>
        <p><strong>Starting stack</strong> {HOME_STACK}</p>
        <label for='experience'>Experience</label><textarea id='experience' name='experience' maxlength='280'>{}</textarea>
        <fieldset><legend>Skill proficiency</legend>
        <p>Rate your experience with each skill. The roadmap tracks lesson completion separately.</p>
        <div class='skill-levels'>{required_levels}</div></fieldset>
        {additions}
        <button>Save profile</button></form></section>
        <section class='panel anchor-panel' id='skill-gaps'><h2>Skills on your path</h2>
          <p class='form-note'><a href='#optional-skills'>Jump to optional skills</a></p>
          <section class='gap-section'><h3>Goal skills</h3><ul class='gap-list'>{gaps}</ul></section>
          {added_list}
        </section>
        <details class='panel full-row optional-catalog anchor-panel' id='optional-skills'><summary>Browse optional skills</summary><ul class='gap-list'>{optional_skills_list}</ul></details>
        </div>",
        Nav::Profile.render(id), selected.description(), goal_field(selected), escape(&experience))))
}

const WEB_CHECKS: [[(&str, [&str; 3]); 3]; 3] = [
    [
        (
            "Which part sends a request to an API?",
            ["The client", "The response body", "The status code"],
        ),
        (
            "What does an API contract describe?",
            [
                "The requests and responses callers can rely on",
                "The exact server hardware",
                "The client screen layout",
            ],
        ),
        (
            "What should a caller inspect to tell success from a request error?",
            [
                "The response status",
                "The request body length",
                "The server’s implementation language",
            ],
        ),
    ],
    [
        ("Which method reads a task list?", ["GET", "POST", "DELETE"]),
        (
            "Which status means a task was successfully created?",
            ["201", "404", "500"],
        ),
        (
            "Which status fits a POST with a blank required title?",
            ["400", "201", "204"],
        ),
    ],
    [
        (
            "Which is a valid JSON object?",
            [r#"{"title":"read"}"#, "{title:'read'}", "title=read"],
        ),
        (
            "What JSON value represents an empty task list?",
            ["[]", "{}", "null"],
        ),
        (
            "What type is the value of done in {\"done\":false}?",
            ["Boolean", "String", "Number"],
        ),
    ],
];

pub fn placement(
    db: &Connection,
    id: i64,
    skill: u32,
    form: Option<&[(String, String)]>,
) -> Result<ResponseBox> {
    let Some(index) = TRANSFERABLE.iter().position(|entry| *entry == skill) else {
        return Ok(super::not_found());
    };
    let states = skills(db, id)?;
    let Some(state) = states.get(&skill).filter(|state| state.level == 2) else {
        return Ok(redirect(&format!("/profiles/{id}/gaps")));
    };
    let graph = Graph::load()?;
    let online = tutor_online(db, id)?;
    let mut feedback = String::new();
    let mut saved_answers = Vec::new();
    let mut passed = state.placed;
    let mut use_online = online;
    if let Some(form) = form {
        if field(form, "confirm") == "yes" && state.placed {
            db.execute(
                "UPDATE learner_skills SET carry=1 WHERE profile_id=?1 AND skill=?2",
                params![id, skill],
            )?;
            return Ok(redirect(&format!("/profiles/{id}")));
        }
        if field(form, "mode") == "written" {
            let answers: Vec<_> = (0..3)
                .map(|n| field(form, &format!("answer-{n}")).trim())
                .collect();
            if answers
                .iter()
                .all(|answer| !answer.is_empty() && answer.chars().count() <= 300)
            {
                saved_answers = answers.clone();
                let verdict = online.then(|| provider::reply(&PracticeRubric::Placement.instructions(), json!({
                    "response_format": "placement verdict", "skill": graph.name(skill),
                    "home_stack": HOME_STACK,
                    "questions": WEB_CHECKS[index].iter().zip(answers).map(|((prompt, options), answer)| json!({
                        "question": prompt, "expected": options[0], "answer": answer,
                    })).collect::<Vec<_>>()
                }))).flatten().and_then(|text| serde_json::from_str::<Verdict>(&text).ok());
                if let Some(outcome) = verdict {
                    passed = outcome.passed;
                    feedback = outcome.feedback;
                } else {
                    use_online = false;
                    feedback = "The tutor could not grade this check. Continue with the prepared questions below.".into();
                }
            }
        } else if field(form, "mode") == "choices" {
            passed = (0..3).all(|n| field(form, &format!("answer-{n}")) == "0");
            feedback = if passed {
                "You demonstrated the basics across all three questions.".into()
            } else {
                "Review this skill before carrying it over. You can try the check again.".into()
            };
        }
        if passed {
            db.execute(
                "UPDATE learner_skills SET placed=1 WHERE profile_id=?1 AND skill=?2",
                params![id, skill],
            )?;
        }
    }
    let mut content = format!("{}<section class='intro'><h1>Check what I know</h1><p>{}</p></section><section class='panel narrow'>", Nav::Profile.render(id), graph.name(skill));
    if !feedback.is_empty() {
        content.push_str(&format!("<p class='notice'>{}</p>", escape(&feedback)));
    }
    if state.carry {
        content.push_str("<p>This skill is already marked as known on your roadmap.</p>");
    } else if passed {
        content.push_str("<p>You can carry this skill over to your roadmap.</p><form method='post'><button name='confirm' value='yes'>Confirm carryover</button></form>");
    } else {
        let (mode, busy) = if use_online {
            ("written", " data-tutor-request")
        } else {
            ("choices", "")
        };
        content.push_str(&format!(
            "<form method='post'{busy}><input type='hidden' name='mode' value='{mode}'>"
        ));
        for (n, (prompt, options)) in WEB_CHECKS[index].iter().enumerate() {
            content.push_str(&format!("<fieldset><legend>{}</legend>", escape(prompt)));
            if use_online {
                content.push_str(&format!("<textarea name='answer-{n}' aria-label='Answer {}' maxlength='300' required>{}</textarea>", n+1, escape(saved_answers.get(n).copied().unwrap_or_default())));
            } else {
                if let Some(answer) = saved_answers.get(n) {
                    content.push_str(&format!("<p>Your written answer: {}</p>", escape(answer)));
                }
                for position in 0..3 {
                    let choice = (position + n + 1) % 3;
                    content.push_str(&format!("<label class='choice'><input type='radio' name='answer-{n}' value='{choice}' required>{}</label>", escape(options[choice])));
                }
            }
            content.push_str("</fieldset>");
        }
        if use_online {
            content.push_str(&tutor_button("Check my answers", ""));
        } else {
            content.push_str("<button>Check my answers</button>");
        }
        content.push_str("</form>");
    }
    content.push_str("</section>");
    Ok(page(200, "Check what I know", content))
}
